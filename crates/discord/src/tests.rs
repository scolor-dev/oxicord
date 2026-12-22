//! 手元に立てた偽の REST (HTTP) と偽の Gateway (WebSocket) で、起動の段取りを確かめる。

use std::time::Duration;

use futures_util::{SinkExt, StreamExt};
use serde_json::{Value, json};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;
use tokio::time::timeout;
use tokio_tungstenite::accept_async;
use tokio_tungstenite::tungstenite::Message as WsMessage;

use crate::*;

const WAIT: Duration = Duration::from_secs(5);
const TOKEN: &str = "test-token";

/// 1 件だけ HTTP リクエストに答える。届いたリクエストの先頭行と Authorization を返す。
async fn serve_http_once(listener: TcpListener, status: &str, body: String) -> (String, String) {
    let (mut tcp, _) = timeout(WAIT, listener.accept()).await.unwrap().unwrap();
    let mut buf = Vec::new();
    let mut chunk = [0u8; 1024];
    while !buf.windows(4).any(|w| w == b"\r\n\r\n") {
        let n = tcp.read(&mut chunk).await.unwrap();
        assert!(n > 0, "connection closed before the request ended");
        buf.extend_from_slice(&chunk[..n]);
    }
    let request = String::from_utf8_lossy(&buf).to_string();
    let response = format!(
        "HTTP/1.1 {status}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
        body.len()
    );
    tcp.write_all(response.as_bytes()).await.unwrap();
    let first = request.lines().next().unwrap_or_default().to_owned();
    let auth = request
        .lines()
        .find_map(|l| {
            l.strip_prefix("authorization: ")
                .or_else(|| l.strip_prefix("Authorization: "))
        })
        .unwrap_or_default()
        .to_owned();
    (first, auth)
}

fn gateway_bot(url: &str, remaining: u32) -> String {
    json!({
        "url": url,
        "shards": 1,
        "session_start_limit": {"total": 1000, "remaining": remaining, "reset_after": 3_600_000, "max_concurrency": 1}
    })
    .to_string()
}

async fn http_server() -> (TcpListener, String) {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let base = format!("http://{}", listener.local_addr().unwrap());
    (listener, base)
}

fn builder_with(base: String) -> Builder {
    // 前後の空白と "Bot " 付きで渡しても、REST と Gateway の両方で同じトークンになる
    let mut b =
        builder(format!("  Bot {TOKEN}\n")).intents(Intents::GUILDS | Intents::GUILD_VOICE_STATES);
    b.api_base = Some(base);
    b
}

#[tokio::test]
async fn starts_gateway_at_the_url_from_rest() {
    let ws = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let ws_url = format!("ws://{}", ws.local_addr().unwrap());
    let (http, base) = http_server().await;
    let rest_side = tokio::spawn(serve_http_once(http, "200 OK", gateway_bot(&ws_url, 999)));

    let Bot {
        discord,
        mut events,
        task,
    } = builder_with(base).start().await.unwrap();
    let (first_line, auth) = rest_side.await.unwrap();
    assert_eq!(first_line, "GET /gateway/bot HTTP/1.1");
    assert_eq!(auth, format!("Bot {TOKEN}"));

    // 教わった URL の Gateway に繋ぎ、Identify してくる
    let (tcp, _) = timeout(WAIT, ws.accept()).await.unwrap().unwrap();
    let mut conn = accept_async(tcp).await.unwrap();
    conn.send(WsMessage::text(
        json!({"op":10,"d":{"heartbeat_interval":45000}}).to_string(),
    ))
    .await
    .unwrap();
    let identify: Value = loop {
        let WsMessage::Text(t) = conn.next().await.unwrap().unwrap() else {
            continue;
        };
        let v: Value = serde_json::from_str(&t).unwrap();
        if v["op"] == 2 {
            break v;
        }
    };
    assert_eq!(identify["d"]["token"], TOKEN);
    assert_eq!(identify["d"]["intents"], 1 | (1 << 7));

    conn.send(WsMessage::text(
        json!({"op":0,"t":"READY","s":1,"d":{
            "v":10,"user":{"id":"1","username":"rikka","bot":true},"guilds":[],
            "session_id":"s","resume_gateway_url":ws_url,"application":{"id":"3"}
        }})
        .to_string(),
    ))
    .await
    .unwrap();
    let event = timeout(WAIT, events.recv()).await.unwrap().unwrap();
    assert!(matches!(event, Event::Ready(r) if r.user.username == "rikka"));

    // Dispatch は型にして渡す
    let typing = json!({"channel_id":"7","user_id":"5","timestamp":1_700_000_000});
    for (seq, (name, d)) in [
        ("TYPING_START", typing),
        ("SOMETHING_NEW", json!({"x":1})),
        // 知っているイベント名なのに、中身が型に合わない
        ("TYPING_START", json!({"channel_id":"not a number"})),
    ]
    .into_iter()
    .enumerate()
    {
        conn.send(WsMessage::text(
            json!({"op":0,"t":name,"s":seq + 2,"d":d}).to_string(),
        ))
        .await
        .unwrap();
    }
    let event = timeout(WAIT, events.recv()).await.unwrap().unwrap();
    assert!(
        matches!(&event, Event::Dispatch(DispatchEvent::TypingStart(t)) if t.user_id == model::UserId::new(5)),
        "{event:?}"
    );
    let event = timeout(WAIT, events.recv()).await.unwrap().unwrap();
    assert!(
        matches!(&event, Event::Dispatch(DispatchEvent::Unknown { name, data }) if name == "SOMETHING_NEW" && data["x"] == 1),
        "{event:?}"
    );
    let event = timeout(WAIT, events.recv()).await.unwrap().unwrap();
    let Event::Undecodable(u) = event else {
        panic!("{event:?}");
    };
    assert_eq!(u.dispatch.name, "TYPING_START");
    assert_eq!(u.dispatch.seq, 4);
    assert!(u.dispatch.raw().contains("not a number"));
    assert!(!u.error.is_empty());
    assert_eq!(events.pending(), 0);

    // Discord は Clone して配れて、どれからでも止められる
    discord.clone().shutdown();
    timeout(WAIT, task).await.unwrap().unwrap().unwrap();
}

#[tokio::test]
async fn rejects_invalid_token_before_connecting() {
    let (http, base) = http_server().await;
    let server = tokio::spawn(serve_http_once(
        http,
        "401 Unauthorized",
        json!({"message":"401: Unauthorized","code":0}).to_string(),
    ));
    let err = builder_with(base).start().await.err().unwrap();
    assert!(matches!(err, StartError::InvalidToken), "{err:?}");
    assert!(!err.to_string().contains(TOKEN));
    server.await.unwrap();
}

#[tokio::test]
async fn rejects_token_that_cannot_be_a_header_before_requesting() {
    // 前後の空白は取り除かれるので、間に制御文字を入れる。
    // REST のクライアントを作る段階で止まり、HTTP リクエストは送らない。
    let mut b = builder("test\ntoken");
    b.api_base = Some("http://127.0.0.1:1".to_owned());
    let err = b.start().await.err().unwrap();
    assert!(matches!(err, StartError::InvalidToken), "{err:?}");
}

#[tokio::test]
async fn refuses_to_identify_when_session_limit_is_exhausted() {
    let (http, base) = http_server().await;
    let server = tokio::spawn(serve_http_once(
        http,
        "200 OK",
        gateway_bot("ws://127.0.0.1:1", 0),
    ));
    let err = builder_with(base).start().await.err().unwrap();
    assert!(
        matches!(err, StartError::SessionLimit { resets_in } if resets_in == Duration::from_secs(3600)),
        "{err:?}"
    );
    server.await.unwrap();
}

#[test]
fn debug_hides_token() {
    assert!(!format!("{:?}", builder(TOKEN)).contains(TOKEN));
}
