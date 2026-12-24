//! Tests for the built-in server. Sends signed requests over real localhost sockets.

use std::time::Duration;

use oxicord_model::{InteractionMessage, InteractionResponse, WebhookEvent};
use serde_json::{Value, json};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;

use super::{
    Incoming, TimeoutAction, WebhookServer, WebhookServerConfig, WebhookServerEvents,
    WebhookServerHandle,
};
use crate::tests::{
    TIMESTAMP, command_body, deauthorized_body, ping_body, sign, verifier, webhook_body,
};
use crate::verify::{SIGNATURE_HEADER, TIMESTAMP_HEADER};

/// The time limit for waiting for what should arrive.
const WAIT: Duration = Duration::from_secs(5);

/// A received HTTP response.
#[derive(Debug)]
struct Reply {
    status: u16,
    head: String,
    body: Vec<u8>,
}

impl Reply {
    fn json(&self) -> Value {
        serde_json::from_slice(&self.body).unwrap()
    }

    /// A header value (the name is case-insensitive).
    fn header(&self, name: &str) -> Option<&str> {
        self.head.lines().skip(1).find_map(|line| {
            let (n, v) = line.split_once(':')?;
            n.eq_ignore_ascii_case(name).then(|| v.trim())
        })
    }
}

/// Sends one HTTP/1.1 request and reads the response (asking the server to close the connection
/// after).
async fn request(
    handle: &WebhookServerHandle,
    method: &str,
    path: &str,
    headers: &[(&str, &str)],
    body: &[u8],
) -> Reply {
    let mut stream = TcpStream::connect(handle.local_addr()).await.unwrap();
    let mut head = format!(
        "{method} {path} HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\nContent-Type: application/json\r\nContent-Length: {}\r\n",
        body.len()
    );
    for (name, value) in headers {
        head.push_str(&format!("{name}: {value}\r\n"));
    }
    head.push_str("\r\n");
    stream.write_all(head.as_bytes()).await.unwrap();
    stream.write_all(body).await.unwrap();
    let mut raw = Vec::new();
    tokio::time::timeout(WAIT, stream.read_to_end(&mut raw))
        .await
        .expect("response timed out")
        .unwrap();
    let split = raw
        .windows(4)
        .position(|w| w == b"\r\n\r\n")
        .expect("no end of headers");
    let head = String::from_utf8(raw[..split].to_vec()).unwrap();
    let status = head
        .split(' ')
        .nth(1)
        .and_then(|s| s.parse().ok())
        .expect("no status");
    Reply {
        status,
        head,
        body: raw[split + 4..].to_vec(),
    }
}

/// Signs and POSTs.
async fn post_signed(handle: &WebhookServerHandle, path: &str, body: &[u8]) -> Reply {
    let signature = sign(TIMESTAMP, body);
    let headers = [
        (SIGNATURE_HEADER, signature.as_str()),
        (TIMESTAMP_HEADER, TIMESTAMP),
    ];
    request(handle, "POST", path, &headers, body).await
}

async fn start(config: WebhookServerConfig) -> WebhookServer {
    WebhookServer::bind("127.0.0.1:0", config).await.unwrap()
}

fn config() -> WebhookServerConfig {
    WebhookServerConfig::new(verifier())
}

/// Asserts that nothing arrives.
async fn assert_nothing(events: &mut WebhookServerEvents) {
    let next = tokio::time::timeout(Duration::from_millis(100), events.recv()).await;
    assert!(next.is_err(), "unexpected: {next:?}");
}

#[tokio::test]
async fn answers_interaction_ping() {
    let WebhookServer {
        handle, mut events, ..
    } = start(config()).await;
    let reply = post_signed(&handle, "/interactions", &ping_body()).await;
    assert_eq!(reply.status, 200);
    assert_eq!(reply.header("content-type"), Some("application/json"));
    assert_eq!(reply.json(), json!({"type": 1}));
    assert_nothing(&mut events).await;
}

#[tokio::test]
async fn passes_interactions_to_the_app_and_returns_its_answer() {
    let WebhookServer {
        handle, mut events, ..
    } = start(config()).await;
    let app = tokio::spawn(async move {
        let Some(Incoming::Interaction(pending)) = events.recv().await else {
            panic!("no interaction");
        };
        assert!(pending.responder.is_open());
        assert_eq!(pending.interaction.token.expose(), "interaction-token");
        let reply = InteractionMessage {
            content: Some("pong".into()),
            ..Default::default()
        };
        pending
            .respond(InteractionResponse::ChannelMessageWithSource(reply))
            .unwrap();
        events
    });
    let reply = post_signed(&handle, "/interactions", &command_body()).await;
    assert_eq!(reply.status, 200);
    assert_eq!(
        reply.json(),
        json!({"type": 4, "data": {"content": "pong"}})
    );
    app.await.unwrap();
}

#[tokio::test]
async fn rejects_bad_signatures_without_telling_the_app() {
    let WebhookServer {
        handle, mut events, ..
    } = start(config()).await;
    let body = command_body();
    let wrong = sign(TIMESTAMP, b"other");
    let headers = [
        (SIGNATURE_HEADER, wrong.as_str()),
        (TIMESTAMP_HEADER, TIMESTAMP),
    ];
    let reply = request(&handle, "POST", "/interactions", &headers, &body).await;
    assert_eq!(reply.status, 401);
    let reply = request(&handle, "POST", "/events", &[], &deauthorized_body()).await;
    assert_eq!(reply.status, 401);
    assert_nothing(&mut events).await;
}

#[tokio::test]
async fn acknowledges_webhook_events_and_passes_them_on() {
    let WebhookServer {
        handle, mut events, ..
    } = start(config()).await;
    let reply = post_signed(&handle, "/events", &deauthorized_body()).await;
    assert_eq!(reply.status, 204);
    assert!(reply.body.is_empty());
    let Some(Incoming::Event(event)) = events.recv().await else {
        panic!("no event");
    };
    assert!(matches!(
        event.decode().unwrap(),
        WebhookEvent::ApplicationDeauthorized(_)
    ));
}

#[tokio::test]
async fn answers_webhook_ping_with_204() {
    let WebhookServer {
        handle, mut events, ..
    } = start(config()).await;
    let body = webhook_body(&json!({"version": 1, "application_id": "200", "type": 0}));
    let reply = post_signed(&handle, "/events", &body).await;
    assert_eq!(reply.status, 204);
    assert_nothing(&mut events).await;
}

#[tokio::test]
async fn times_out_with_500_by_default() {
    let config = config().response_timeout(Duration::from_millis(200));
    let WebhookServer {
        handle, mut events, ..
    } = start(config).await;
    let app = tokio::spawn(async move {
        let Some(Incoming::Interaction(pending)) = events.recv().await else {
            panic!("no interaction");
        };
        // Wait for the timeout without answering
        tokio::time::sleep_until(pending.responder.deadline() + Duration::from_millis(100)).await;
        assert!(!pending.responder.is_open());
        let late = pending
            .respond(InteractionResponse::DeferredUpdateMessage)
            .unwrap_err();
        assert_eq!(*late.response, InteractionResponse::DeferredUpdateMessage);
    });
    let reply = post_signed(&handle, "/interactions", &command_body()).await;
    assert_eq!(reply.status, 500);
    app.await.unwrap();
}

#[tokio::test]
async fn defers_on_timeout_when_configured() {
    let config = config()
        .on_timeout(TimeoutAction::Defer)
        .response_timeout(Duration::from_millis(200));
    let WebhookServer {
        handle, mut events, ..
    } = start(config).await;
    let app = tokio::spawn(async move {
        let pending = events.recv().await;
        tokio::time::sleep(Duration::from_millis(500)).await;
        drop(pending);
    });
    let reply = post_signed(&handle, "/interactions", &command_body()).await;
    assert_eq!(reply.status, 200);
    assert_eq!(reply.json(), json!({"type": 5}));
    app.await.unwrap();
}

#[tokio::test]
async fn answers_500_at_once_when_the_responder_is_dropped() {
    let WebhookServer {
        handle, mut events, ..
    } = start(config()).await;
    let app = tokio::spawn(async move {
        let pending = events.recv().await;
        drop(pending);
        events
    });
    let started = std::time::Instant::now();
    let reply = post_signed(&handle, "/interactions", &command_body()).await;
    assert_eq!(reply.status, 500);
    assert!(
        started.elapsed() < Duration::from_secs(2),
        "did not wait for the timeout"
    );
    app.await.unwrap();
}

#[tokio::test]
async fn counts_what_the_app_has_not_received_yet() {
    let WebhookServer {
        handle, mut events, ..
    } = start(config()).await;
    assert_eq!(events.pending(), 0);
    for _ in 0..2 {
        let reply = post_signed(&handle, "/events", &deauthorized_body()).await;
        assert_eq!(reply.status, 204);
    }
    assert_eq!(events.pending(), 2);
    assert!(matches!(events.recv().await, Some(Incoming::Event(_))));
    assert_eq!(events.pending(), 1);
}

#[tokio::test]
async fn answers_503_when_no_one_receives() {
    let WebhookServer { handle, events, .. } = start(config()).await;
    drop(events);
    let reply = post_signed(&handle, "/interactions", &command_body()).await;
    assert_eq!(reply.status, 503);
    let reply = post_signed(&handle, "/events", &deauthorized_body()).await;
    assert_eq!(reply.status, 503);
    // PING is not handed to the app, so it can still be answered
    let reply = post_signed(&handle, "/interactions", &ping_body()).await;
    assert_eq!(reply.status, 200);
}

#[tokio::test]
async fn limits_the_body_size() {
    let config = config().body_limit(64);
    let WebhookServer {
        handle, mut events, ..
    } = start(config).await;
    let reply = post_signed(&handle, "/interactions", &command_body()).await;
    assert_eq!(reply.status, 413);
    assert_nothing(&mut events).await;
}

/// Even if 413 comes back before the body has been fully sent, the response is received (not
/// lost to an RST). Keeps sending a body over the default limit (1 MiB) while reading the response.
#[tokio::test]
async fn delivers_an_early_413_to_a_client_still_sending() {
    let WebhookServer {
        handle, mut events, ..
    } = start(config()).await;
    let body = vec![b' '; 2 * 1024 * 1024];
    let signature = sign(TIMESTAMP, &body);
    let stream = TcpStream::connect(handle.local_addr()).await.unwrap();
    let (mut read, mut write) = stream.into_split();
    let head = format!(
        "POST /interactions HTTP/1.1\r\nHost: localhost\r\nContent-Length: {}\r\n{SIGNATURE_HEADER}: {signature}\r\n{TIMESTAMP_HEADER}: {TIMESTAMP}\r\n\r\n",
        body.len()
    );
    let writer = tokio::spawn(async move {
        write.write_all(head.as_bytes()).await?;
        // May fail once the server stops discarding (the response has already arrived)
        write.write_all(&body).await
    });
    let mut raw = Vec::new();
    tokio::time::timeout(WAIT, read.read_to_end(&mut raw))
        .await
        .expect("response timed out")
        .unwrap();
    let text = String::from_utf8_lossy(&raw);
    assert!(text.starts_with("HTTP/1.1 413"), "{text}");
    let _ = writer.await.unwrap();
    assert_nothing(&mut events).await;
}

#[tokio::test]
async fn limits_chunked_bodies_too() {
    let config = config().body_limit(64);
    let WebhookServer {
        handle, mut events, ..
    } = start(config).await;
    // A body without Content-Length (the limit is checked while reading)
    let body = command_body();
    let signature = sign(TIMESTAMP, &body);
    let mut stream = TcpStream::connect(handle.local_addr()).await.unwrap();
    let head = format!(
        "POST /interactions HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\nTransfer-Encoding: chunked\r\n{SIGNATURE_HEADER}: {signature}\r\n{TIMESTAMP_HEADER}: {TIMESTAMP}\r\n\r\n{:x}\r\n",
        body.len()
    );
    stream.write_all(head.as_bytes()).await.unwrap();
    stream.write_all(&body).await.unwrap();
    stream.write_all(b"\r\n0\r\n\r\n").await.unwrap();
    let mut raw = Vec::new();
    let _ = tokio::time::timeout(WAIT, stream.read_to_end(&mut raw)).await;
    let text = String::from_utf8_lossy(&raw);
    assert!(text.starts_with("HTTP/1.1 413"), "{text}");
    assert_nothing(&mut events).await;
}

#[tokio::test]
async fn accepts_only_post_on_known_paths() {
    let WebhookServer { handle, .. } = start(config()).await;
    let reply = request(&handle, "GET", "/interactions", &[], b"").await;
    assert_eq!(reply.status, 405);
    assert_eq!(reply.header("allow"), Some("POST"));
    let reply = post_signed(&handle, "/", &ping_body()).await;
    assert_eq!(reply.status, 404);
    let reply = post_signed(&handle, "/interactions/", &ping_body()).await;
    assert_eq!(reply.status, 404);
    // The query is ignored
    let reply = post_signed(&handle, "/interactions?x=1", &ping_body()).await;
    assert_eq!(reply.status, 200);
}

#[tokio::test]
async fn changes_or_turns_off_the_paths() {
    let config = config()
        .interactions_path(Some("discord/interactions"))
        .events_path(None);
    let WebhookServer { handle, .. } = start(config).await;
    let reply = post_signed(&handle, "/discord/interactions", &ping_body()).await;
    assert_eq!(reply.status, 200);
    let reply = post_signed(&handle, "/interactions", &ping_body()).await;
    assert_eq!(reply.status, 404);
    let body = webhook_body(&json!({"version": 1, "application_id": "200", "type": 0}));
    let reply = post_signed(&handle, "/events", &body).await;
    assert_eq!(reply.status, 404);
}

#[tokio::test]
async fn shuts_down() {
    let WebhookServer {
        handle,
        mut events,
        task,
    } = start(config()).await;
    let addr = handle.local_addr();
    handle.shutdown();
    tokio::time::timeout(WAIT, task)
        .await
        .expect("did not stop")
        .unwrap();
    assert!(TcpStream::connect(addr).await.is_err());
    // Once stopped, events ends too
    assert!(events.recv().await.is_none());
}

#[tokio::test]
async fn stops_when_every_handle_is_dropped() {
    let WebhookServer { handle, task, .. } = start(config()).await;
    let copy = handle.clone();
    drop(handle);
    assert!(!task.is_finished());
    drop(copy);
    tokio::time::timeout(WAIT, task)
        .await
        .expect("did not stop")
        .unwrap();
}

#[tokio::test]
async fn waits_for_in_flight_requests_on_shutdown() {
    let WebhookServer {
        handle,
        mut events,
        task,
    } = start(config()).await;
    let request_handle = handle.clone();
    let client = tokio::spawn(async move {
        post_signed(&request_handle, "/interactions", &command_body()).await
    });
    let Some(Incoming::Interaction(pending)) = events.recv().await else {
        panic!("no interaction");
    };
    handle.shutdown();
    tokio::time::sleep(Duration::from_millis(50)).await;
    pending
        .respond(InteractionResponse::DeferredChannelMessageWithSource(None))
        .unwrap();
    let reply = client.await.unwrap();
    assert_eq!(reply.status, 200);
    tokio::time::timeout(WAIT, task)
        .await
        .expect("did not stop")
        .unwrap();
}
