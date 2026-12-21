//! 分野 message のエンドポイントを、手元に立てた偽の HTTP サーバーに送って確かめる。

use std::time::Duration;

use discord_model::{
    BulkDeleteMessageIds, ChannelId, CreateMessage as CreateMessageBody, EmojiId, MessageId,
    PartialEmoji, SearchResult, UserId,
};
use discord_rest::endpoints::{
    AddMyMessageReaction, BulkDeleteMessages, CreateMessage, DeleteUserMessageReaction,
    ListMessages, ReactionEmoji, ThreadSearch,
};
use discord_rest::{File, Request, Rest};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};
use tokio::task::JoinHandle;
use tokio::time::timeout;

const WAIT: Duration = Duration::from_secs(5);

/// 届いたリクエスト (先頭行とヘッダを小文字にしたもの、本文)。
type Received = (String, Vec<u8>);

/// 決めた応答 (状態と本文) を順に 1 件ずつ返す偽サーバー。
async fn server(replies: Vec<(&'static str, &'static str)>) -> (Rest, JoinHandle<Vec<Received>>) {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let base = format!("http://{}", listener.local_addr().unwrap());
    let task = tokio::spawn(async move {
        let mut received = Vec::new();
        for (status, body) in replies {
            let (mut tcp, _) = listener.accept().await.unwrap();
            received.push(read_request(&mut tcp).await);
            let mut res = format!("HTTP/1.1 {status}\r\nConnection: close\r\n");
            if !status.starts_with("204") {
                res += &format!(
                    "Content-Type: application/json\r\nContent-Length: {}\r\n",
                    body.len()
                );
            }
            res += "\r\n";
            res += body;
            tcp.write_all(res.as_bytes()).await.unwrap();
            tcp.shutdown().await.ok();
        }
        received
    });
    (Rest::with_base("token", base).unwrap(), task)
}

async fn read_request(tcp: &mut TcpStream) -> Received {
    let mut buf = Vec::new();
    let mut chunk = [0u8; 1024];
    let head_end = loop {
        if let Some(i) = buf.windows(4).position(|w| w == b"\r\n\r\n") {
            break i + 4;
        }
        let n = tcp.read(&mut chunk).await.unwrap();
        assert!(n > 0, "connection closed before the request ended");
        buf.extend_from_slice(&chunk[..n]);
    };
    let head = String::from_utf8_lossy(&buf[..head_end]).to_lowercase();
    let length: usize = head
        .lines()
        .find_map(|l| l.strip_prefix("content-length: "))
        .map_or(0, |v| v.trim().parse().unwrap());
    while buf.len() < head_end + length {
        let n = tcp.read(&mut chunk).await.unwrap();
        assert!(n > 0, "connection closed before the body ended");
        buf.extend_from_slice(&chunk[..n]);
    }
    (head, buf[head_end..head_end + length].to_vec())
}

async fn send<R: Request>(rest: &Rest, request: &R) -> R::Response {
    timeout(WAIT, rest.send(request)).await.unwrap().unwrap()
}

async fn received(task: JoinHandle<Vec<Received>>) -> Vec<Received> {
    timeout(WAIT, task).await.unwrap().unwrap()
}

const MESSAGE: &str = r#"{"id":"2","channel_id":"1","author":{"id":"3","username":"rikka","discriminator":"0","global_name":null,"avatar":null},"content":"hi","timestamp":"2026-12-14T04:26:46.451000+00:00","edited_timestamp":null,"type":0}"#;

#[tokio::test]
async fn sends_a_message_with_a_file_as_multipart() {
    let (rest, task) = server(vec![("200 OK", MESSAGE)]).await;
    let body = CreateMessageBody {
        content: Some("hi".into()),
        ..Default::default()
    };
    let file = File::new("a.txt", b"hello".to_vec()).with_content_type("text/plain");
    let message = send(
        &rest,
        &CreateMessage::new(ChannelId::new(1), body).files(vec![file]),
    )
    .await;
    assert_eq!(message.id, MessageId::new(2));

    let (head, body) = received(task).await.remove(0);
    assert!(
        head.starts_with("post /channels/1/messages http/1.1"),
        "{head}"
    );
    let boundary = head
        .lines()
        .find_map(|l| l.strip_prefix("content-type: multipart/form-data; boundary="))
        .expect("multipart content type")
        .trim()
        .to_owned();
    let body = String::from_utf8(body).unwrap();
    let expected = format!(
        "--{boundary}\r\n\
         Content-Disposition: form-data; name=\"payload_json\"\r\n\
         Content-Type: application/json\r\n\r\n\
         {{\"content\":\"hi\"}}\r\n\
         --{boundary}\r\n\
         Content-Disposition: form-data; name=\"files[0]\"; filename=\"a.txt\"\r\n\
         Content-Type: text/plain\r\n\r\n\
         hello\r\n\
         --{boundary}--\r\n"
    );
    assert_eq!(body, expected);
}

#[tokio::test]
async fn sends_a_message_without_files_as_json() {
    let (rest, task) = server(vec![("200 OK", MESSAGE)]).await;
    let body = CreateMessageBody {
        content: Some("hi".into()),
        ..Default::default()
    };
    send(&rest, &CreateMessage::new(ChannelId::new(1), body)).await;

    let (head, body) = received(task).await.remove(0);
    assert!(head.contains("content-type: application/json"), "{head}");
    assert_eq!(body, br#"{"content":"hi"}"#);
}

#[tokio::test]
async fn bulk_deletes_messages_with_a_reason() {
    let (rest, task) = server(vec![("204 No Content", "")]).await;
    let body = BulkDeleteMessageIds {
        messages: vec![MessageId::new(2), MessageId::new(3)],
    };
    send(
        &rest,
        &BulkDeleteMessages::new(ChannelId::new(1), body).reason("spam"),
    )
    .await;

    let (head, body) = received(task).await.remove(0);
    assert!(
        head.starts_with("post /channels/1/messages/bulk-delete http/1.1"),
        "{head}"
    );
    assert!(head.contains("x-audit-log-reason: spam\r\n"), "{head}");
    assert_eq!(body, br#"{"messages":["2","3"]}"#);
}

#[tokio::test]
async fn url_encodes_reaction_emojis() {
    let (rest, task) = server(vec![("204 No Content", ""), ("204 No Content", "")]).await;
    send(
        &rest,
        &AddMyMessageReaction::new(
            ChannelId::new(1),
            MessageId::new(2),
            ReactionEmoji::unicode("👍"),
        ),
    )
    .await;
    send(
        &rest,
        &DeleteUserMessageReaction::new(
            ChannelId::new(1),
            MessageId::new(2),
            ReactionEmoji::custom("rikka", EmojiId::new(123)),
            UserId::new(4),
        ),
    )
    .await;

    let heads: Vec<String> = received(task).await.into_iter().map(|(h, _)| h).collect();
    // 先頭行も小文字にしてある
    assert!(
        heads[0].starts_with("put /channels/1/messages/2/reactions/%f0%9f%91%8d/@me http/1.1"),
        "{}",
        heads[0]
    );
    assert!(
        heads[1].starts_with("delete /channels/1/messages/2/reactions/rikka%3a123/4 http/1.1"),
        "{}",
        heads[1]
    );
}

#[test]
fn reads_reaction_emojis_from_text_and_partial_emojis() {
    assert_eq!(
        ReactionEmoji::from("rikka:123"),
        ReactionEmoji::custom("rikka", EmojiId::new(123))
    );
    assert_eq!(
        ReactionEmoji::from("👍"),
        ReactionEmoji::Unicode("👍".into())
    );
    // `:` があっても ID でなければ Unicode のまま
    assert_eq!(
        ReactionEmoji::from("a:b"),
        ReactionEmoji::Unicode("a:b".into())
    );
    assert_eq!(ReactionEmoji::from("👍").to_string(), "%F0%9F%91%8D");

    let emoji = PartialEmoji {
        id: Some(EmojiId::new(5)),
        name: Some("x".into()),
        animated: true,
    };
    assert_eq!(
        ReactionEmoji::try_from(&emoji),
        Ok(ReactionEmoji::custom("x", EmojiId::new(5)))
    );
    let none = PartialEmoji {
        id: None,
        name: None,
        animated: false,
    };
    assert_eq!(ReactionEmoji::try_from(&none), Err(()));
}

#[tokio::test]
async fn lists_messages_with_paging_queries() {
    let (rest, task) = server(vec![("200 OK", "[]"), ("200 OK", "[]")]).await;
    let messages = send(
        &rest,
        &ListMessages::new(ChannelId::new(1))
            .before(MessageId::new(10))
            .limit(50),
    )
    .await;
    assert_eq!(messages, Some(Vec::new()));
    send(
        &rest,
        &ListMessages::new(ChannelId::new(1))
            .around(MessageId::new(11))
            .after(MessageId::new(12)),
    )
    .await;

    let heads: Vec<String> = received(task).await.into_iter().map(|(h, _)| h).collect();
    assert!(
        heads[0].starts_with("get /channels/1/messages?before=10&limit=50 http/1.1"),
        "{}",
        heads[0]
    );
    assert!(
        heads[1].starts_with("get /channels/1/messages?around=11&after=12 http/1.1"),
        "{}",
        heads[1]
    );
}

#[tokio::test]
async fn reads_search_results_and_index_not_ready() {
    let (rest, task) = server(vec![
        (
            "200 OK",
            r#"{"threads":[],"members":[],"has_more":false,"total_results":0}"#,
        ),
        (
            "202 Accepted",
            r#"{"message":"Index not yet available. Try again later","code":110000,"documents_indexed":0,"retry_after":2}"#,
        ),
    ])
    .await;
    let search = ThreadSearch::new(ChannelId::new(1)).name("rikka".into());
    let done = send(&rest, &search).await;
    assert!(
        matches!(&done, SearchResult::Done(list) if list.total_results == Some(0)),
        "{done:?}"
    );
    let not_ready = send(&rest, &search).await;
    assert!(
        matches!(&not_ready, SearchResult::IndexNotReady(n) if n.retry_after == 2),
        "{not_ready:?}"
    );

    let heads: Vec<String> = received(task).await.into_iter().map(|(h, _)| h).collect();
    assert!(
        heads[0].starts_with("get /channels/1/threads/search?name=rikka http/1.1"),
        "{}",
        heads[0]
    );
}
