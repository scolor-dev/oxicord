//! Area: message (messages, reactions, search). Checked by sending to a fake HTTP server.

mod common;

use oxicord_model::{
    self as model, BulkDeleteMessageIds, ChannelId, EmojiId, MessageId, PartialEmoji, SearchResult,
    UserId,
};
use oxicord_rest::File;
use oxicord_rest::endpoints::{
    AddMyMessageReaction, BulkDeleteMessages, CreateMessage, DeleteUserMessageReaction,
    ListMessages, ReactionEmoji, ThreadSearch,
};

use common::{Server, reply, rest, send};

const MESSAGE: &str = r#"{"id":"2","channel_id":"1","author":{"id":"3","username":"oxicord","discriminator":"0","global_name":null,"avatar":null},"content":"hi","timestamp":"2026-12-14T04:26:46.451000+00:00","edited_timestamp":null,"type":0}"#;

#[tokio::test]
async fn sends_a_message_with_a_file_as_multipart() {
    let server = Server::start(vec![reply("200 OK", MESSAGE)]).await;
    let rest = rest(&server.base);
    let body = model::CreateMessage {
        content: Some("hi".into()),
        ..Default::default()
    };
    let file = File::new("a.txt", b"hello".to_vec()).content_type("text/plain");
    let message = send(
        &rest,
        &CreateMessage::new(ChannelId::new(1), body).files(vec![file]),
    )
    .await;
    assert_eq!(message.id, MessageId::new(2));

    let (head, body) = server.requests_with_bodies().await.remove(0);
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
    let server = Server::start(vec![reply("200 OK", MESSAGE)]).await;
    let rest = rest(&server.base);
    let body = model::CreateMessage {
        content: Some("hi".into()),
        ..Default::default()
    };
    send(&rest, &CreateMessage::new(ChannelId::new(1), body)).await;

    let (head, body) = server.requests_with_bodies().await.remove(0);
    assert!(head.contains("content-type: application/json"), "{head}");
    assert_eq!(body, br#"{"content":"hi"}"#);
}

#[tokio::test]
async fn bulk_deletes_messages_with_a_reason() {
    let server = Server::start(vec![reply("204 No Content", "")]).await;
    let rest = rest(&server.base);
    let body = BulkDeleteMessageIds {
        messages: vec![MessageId::new(2), MessageId::new(3)],
    };
    send(
        &rest,
        &BulkDeleteMessages::new(ChannelId::new(1), body).reason("spam"),
    )
    .await;

    let (head, body) = server.requests_with_bodies().await.remove(0);
    assert!(
        head.starts_with("post /channels/1/messages/bulk-delete http/1.1"),
        "{head}"
    );
    assert!(head.contains("x-audit-log-reason: spam\r\n"), "{head}");
    assert_eq!(body, br#"{"messages":["2","3"]}"#);
}

#[tokio::test]
async fn url_encodes_reaction_emojis() {
    let server = Server::start(vec![
        reply("204 No Content", ""),
        reply("204 No Content", ""),
    ])
    .await;
    let rest = rest(&server.base);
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
            ReactionEmoji::custom("oxicord", EmojiId::new(123)),
            UserId::new(4),
        ),
    )
    .await;

    let heads = server.requests().await;
    // The request line is lowercased too
    assert!(
        heads[0].starts_with("put /channels/1/messages/2/reactions/%f0%9f%91%8d/@me http/1.1"),
        "{}",
        heads[0]
    );
    assert!(
        heads[1].starts_with("delete /channels/1/messages/2/reactions/oxicord%3a123/4 http/1.1"),
        "{}",
        heads[1]
    );
}

#[test]
fn reads_reaction_emojis_from_text_and_partial_emojis() {
    assert_eq!(
        ReactionEmoji::from("oxicord:123"),
        ReactionEmoji::custom("oxicord", EmojiId::new(123))
    );
    assert_eq!(
        ReactionEmoji::from("👍"),
        ReactionEmoji::Unicode("👍".into())
    );
    // Even with a `:`, it stays Unicode if it is not an ID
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
    let server = Server::start(vec![reply("200 OK", "[]"), reply("200 OK", "[]")]).await;
    let rest = rest(&server.base);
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

    let heads = server.requests().await;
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
    let server = Server::start(vec![
        reply("200 OK", r#"{"threads":[],"members":[],"has_more":false,"total_results":0}"#),
        reply("202 Accepted", r#"{"message":"Index not yet available. Try again later","code":110000,"documents_indexed":0,"retry_after":2}"#),
    ]).await;
    let rest = rest(&server.base);
    let search = ThreadSearch::new(ChannelId::new(1)).name("oxicord");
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

    let heads = server.requests().await;
    assert!(
        heads[0].starts_with("get /channels/1/threads/search?name=oxicord http/1.1"),
        "{}",
        heads[0]
    );
}
