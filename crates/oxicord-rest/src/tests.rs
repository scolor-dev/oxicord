//! Checks sending ([`Rest::send`]) against a fake local HTTP server.

mod server;

mod docs_only;
mod guild_admin;
mod guild_event;
mod interaction;
#[cfg(feature = "oauth2")]
mod oauth2;

use std::net::SocketAddr;
use std::time::Duration;

use reqwest::StatusCode;
use serde_json::{Value, json};
use tokio::net::TcpListener;
use tokio::time::{Instant, timeout};

use crate::route::route;
use crate::*;
use server::{Server, WAIT, reply};

const BOT_TOKEN: &str = "secret-bot-token";
/// The retry delay in tests. The production value is slow, so it is shortened.
const BACKOFF: Duration = Duration::from_millis(1);

fn rest(base: &str) -> Rest {
    Rest::with_base(BOT_TOKEN, base)
        .unwrap()
        .with_backoff(BACKOFF)
}

/// An address nothing listens on (connections are refused).
async fn closed_addr() -> SocketAddr {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    listener.local_addr().unwrap()
}

struct Get;

impl Request for Get {
    type Response = Value;

    fn route(&self) -> Route {
        route!(GET "/test")
    }
}

struct Post;

impl Request for Post {
    type Response = Value;

    fn route(&self) -> Route {
        route!(POST "/test")
    }

    fn body(&self) -> Result<Body, serde_json::Error> {
        Body::json(&json!({"content": "hi"}))
    }
}

struct Delete;

impl Request for Delete {
    type Response = ();

    fn route(&self) -> Route {
        route!(DELETE "/test")
    }
}

/// An endpoint with a token in the URL (webhooks, interaction followups, etc.).
const WEBHOOK_TOKEN: &str = "secret-webhook-token";

struct ExecuteWebhook;

impl Request for ExecuteWebhook {
    type Response = Value;

    fn route(&self) -> Route {
        route!(
            POST "/webhooks/{webhook_id}/{webhook_token}",
            webhook_id = 1,
            webhook_token = WEBHOOK_TOKEN,
        )
    }

    fn auth(&self) -> Auth<'_> {
        Auth::None
    }
}

async fn send<R: Request>(rest: &Rest, request: &R) -> Result<R::Response, Error> {
    timeout(WAIT, rest.send(request)).await.unwrap()
}

#[tokio::test]
async fn retries_server_errors_for_idempotent_methods() {
    let server = Server::start(vec![
        reply("502 Bad Gateway", ""),
        reply("503 Service Unavailable", ""),
        reply("200 OK", r#"{"ok":true}"#),
    ])
    .await;

    let value = send(&rest(&server.base), &Get).await.unwrap();
    assert_eq!(value, json!({"ok": true}));
    let requests = server.requests().await;
    assert_eq!(requests.len(), 3);
    assert!(requests.iter().all(|r| r.starts_with("get /test http/1.1")));
}

#[tokio::test]
async fn gives_up_after_server_error_retries() {
    let server = Server::start(vec![
        reply("500 Internal Server Error", ""),
        reply("500 Internal Server Error", ""),
        reply("500 Internal Server Error", ""),
    ])
    .await;

    let err = send(&rest(&server.base), &Get).await.unwrap_err();
    assert_eq!(err.status(), Some(StatusCode::INTERNAL_SERVER_ERROR));
    assert_eq!(server.requests().await.len(), 3);
}

#[tokio::test]
async fn does_not_retry_post_on_server_error() {
    // Resending a POST that may have arrived could, e.g., send a message twice
    let server = Server::start(vec![reply("500 Internal Server Error", "")]).await;

    let err = send(&rest(&server.base), &Post).await.unwrap_err();
    // Had it retried, the server is already closed, so it would be a transport error
    assert_eq!(err.status(), Some(StatusCode::INTERNAL_SERVER_ERROR));
    let requests = server.requests().await;
    assert_eq!(requests.len(), 1);
    assert!(requests[0].starts_with("post /test http/1.1"));
    assert!(requests[0].contains("content-type: application/json"));
}

#[tokio::test]
async fn retries_post_when_connection_is_refused() {
    // A failed connection means the request never arrived, so even a POST may be resent
    let addr = closed_addr().await;
    let rest = Rest::with_base(BOT_TOKEN, format!("http://{addr}"))
        .unwrap()
        .with_backoff(Duration::from_millis(300));

    // The first attempt is refused, and listening starts while the retry is waiting
    let server = tokio::spawn(async move {
        tokio::time::sleep(Duration::from_millis(100)).await;
        let listener = TcpListener::bind(addr).await.unwrap();
        Server::on(listener, vec![reply("200 OK", r#"{"id":"1"}"#)])
    });

    let value = send(&rest, &Post).await.unwrap();
    assert_eq!(value, json!({"id": "1"}));
    let requests = server.await.unwrap().requests().await;
    assert_eq!(requests.len(), 1);
}

#[tokio::test]
async fn gives_up_when_connection_keeps_being_refused() {
    let addr = closed_addr().await;
    let err = send(&rest(&format!("http://{addr}")), &Post)
        .await
        .unwrap_err();
    assert!(matches!(err, Error::Http { route: "/test", .. }), "{err:?}");
}

#[tokio::test]
async fn waits_and_retries_after_429() {
    let server = Server::start(vec![
        reply(
            "429 Too Many Requests",
            r#"{"message":"You are being rate limited.","retry_after":0.2,"global":false}"#,
        )
        .header("x-ratelimit-scope", "user"),
        reply("200 OK", r#"{"ok":true}"#),
    ])
    .await;

    let start = Instant::now();
    // A 429 is resent after waiting even for non-idempotent methods (it was not processed)
    let value = send(&rest(&server.base), &Post).await.unwrap();
    assert_eq!(value, json!({"ok": true}));
    assert!(start.elapsed() >= Duration::from_millis(200));
    assert_eq!(server.requests().await.len(), 2);
}

#[tokio::test]
async fn gives_up_after_rate_limit_retries() {
    let limited = || {
        reply("429 Too Many Requests", r#"{"retry_after":0.01}"#)
            .header("x-ratelimit-scope", "user")
    };
    let server = Server::start(vec![limited(), limited(), limited(), limited()]).await;

    let err = send(&rest(&server.base), &Get).await.unwrap_err();
    assert!(
        matches!(err, Error::RateLimited { route: "/test", retry_after } if retry_after == Duration::from_millis(10)),
        "{err:?}"
    );
    assert_eq!(server.requests().await.len(), 4);
}

#[tokio::test]
async fn decodes_empty_body_as_unit() {
    let server = Server::start(vec![reply("204 No Content", ""), reply("200 OK", "")]).await;
    let rest = rest(&server.base);

    send(&rest, &Delete).await.unwrap();
    send(&rest, &Delete).await.unwrap();
    assert_eq!(server.requests().await.len(), 2);
}

#[tokio::test]
async fn reports_only_the_length_of_non_json_error_bodies() {
    // Do not show the contents of Cloudflare HTML pages and the like
    let html = "<html><body>secret page</body></html>";
    let server = Server::start(vec![reply("502 Bad Gateway", html)]).await;

    let err = send(&rest(&server.base), &Post).await.unwrap_err();
    let Error::Discord {
        route,
        status,
        code,
        ref message,
        ref errors,
    } = err
    else {
        panic!("{err:?}");
    };
    assert_eq!(route, "/test");
    assert_eq!(status, StatusCode::BAD_GATEWAY);
    assert_eq!(code, None);
    assert_eq!(message, &format!("non-JSON body ({} bytes)", html.len()));
    assert!(errors.is_none());
    assert!(!format!("{err} {err:?}").contains("secret page"));
}

#[tokio::test]
async fn parses_discord_json_errors() {
    let body = json!({
        "code": 50035,
        "message": "Invalid Form Body",
        "errors": {"content": {"_errors": [{"code": "BASE_TYPE_MAX_LENGTH", "message": "too long"}]}}
    });
    let server = Server::start(vec![reply("400 Bad Request", body.to_string())]).await;

    let err = send(&rest(&server.base), &Post).await.unwrap_err();
    assert_eq!(err.code(), Some(50035));
    assert_eq!(err.status(), Some(StatusCode::BAD_REQUEST));
    assert!(!err.is_unauthorized());
    let shown = err.to_string();
    assert!(shown.contains("(code 50035)"), "{shown}");
    assert!(!shown.contains("Some"), "{shown}");
    let Error::Discord {
        message, errors, ..
    } = err
    else {
        panic!("{err:?}");
    };
    assert_eq!(message, "Invalid Form Body");
    assert_eq!(errors, Some(body["errors"].clone()));
}

#[tokio::test]
async fn tells_when_the_token_is_rejected() {
    let body = json!({"message": "401: Unauthorized", "code": 0});
    let server = Server::start(vec![reply("401 Unauthorized", body.to_string())]).await;
    let err = send(&rest(&server.base), &Post).await.unwrap_err();
    assert!(err.is_unauthorized());
}

#[tokio::test]
async fn sends_the_token_only_for_bot_auth() {
    let server = Server::start(vec![reply("200 OK", "{}"), reply("200 OK", "{}")]).await;
    let rest = rest(&server.base);

    send(&rest, &Get).await.unwrap();
    send(&rest, &ExecuteWebhook).await.unwrap();
    let requests = server.requests().await;
    assert!(requests[0].contains(&format!("authorization: bot {BOT_TOKEN}")));
    assert!(!requests[1].contains("authorization"));
    assert!(requests[1].starts_with(&format!("post /webhooks/1/{WEBHOOK_TOKEN} ")));
}

#[tokio::test]
async fn errors_never_contain_the_token_or_url() {
    let server = Server::start(vec![
        reply(
            "404 Not Found",
            r#"{"code":10015,"message":"Unknown Webhook"}"#,
        ),
        reply("200 OK", "not json"),
        reply("500 Internal Server Error", "<html></html>"),
    ])
    .await;
    let rest = rest(&server.base);
    // The address connected to (IP and port) may be shown, but not the URL
    let url = server.base.clone();

    let mut errors = vec![
        send(&rest, &ExecuteWebhook).await.unwrap_err(),
        send(&rest, &ExecuteWebhook).await.unwrap_err(),
        send(&rest, &ExecuteWebhook).await.unwrap_err(),
    ];
    server.requests().await;
    // A transport error (the server has closed)
    errors.push(send(&rest, &ExecuteWebhook).await.unwrap_err());
    errors.push(send(&rest, &Get).await.unwrap_err());
    assert!(matches!(errors[1], Error::Decode { .. }), "{:?}", errors[1]);
    assert!(matches!(errors[3], Error::Http { .. }), "{:?}", errors[3]);

    for err in &errors {
        let text = format!("{err} | {err:?} | {:?}", std::error::Error::source(err));
        assert!(text.contains("/webhooks/{webhook_id}/{webhook_token}") || text.contains("/test"));
        for secret in [BOT_TOKEN, WEBHOOK_TOKEN, url.as_str(), "/webhooks/1/"] {
            assert!(!text.contains(secret), "{secret} leaked: {text}");
        }
    }
    assert!(!format!("{rest:?}").contains(BOT_TOKEN));
}

/// A request with a query, an audit log reason, and a user access token.
struct Search {
    token: BearerToken,
}

impl Request for Search {
    type Response = Value;

    fn route(&self) -> Route {
        route!(GET "/test")
    }

    fn query(&self, query: &mut Query) {
        query.push("with_counts", &Some(true));
        query.push("limit", &None::<u32>);
        query.push("id", &[1, 2]);
        query.push("q", "a b");
    }

    fn auth(&self) -> Auth<'_> {
        Auth::Bearer(&self.token)
    }

    fn audit_log_reason(&self) -> Option<&str> {
        Some("荒らし対策 / spam")
    }
}

const USER_TOKEN: &str = "secret-user-token";

#[tokio::test]
async fn sends_query_audit_log_reason_and_bearer_token() {
    let server = Server::start(vec![reply("200 OK", "{}")]).await;
    let request = Search {
        token: BearerToken::new(USER_TOKEN),
    };
    send(&rest(&server.base), &request).await.unwrap();

    let requests = server.requests().await;
    let head = &requests[0];
    assert!(
        head.starts_with("get /test?with_counts=true&id=1&id=2&q=a%20b http/1.1"),
        "{head}"
    );
    // UTF-8 is sent URL-encoded (the headers are lowercased)
    assert!(
        head.contains(
            "x-audit-log-reason: %e8%8d%92%e3%82%89%e3%81%97%e5%af%be%e7%ad%96%20%2f%20spam\r\n"
        ),
        "{head}"
    );
    assert!(
        head.contains(&format!("authorization: bearer {USER_TOKEN}")),
        "{head}"
    );
    assert!(!head.contains(BOT_TOKEN), "{head}");
}

#[tokio::test]
async fn rejects_tokens_that_cannot_be_sent_in_a_header() {
    let server = Server::start(Vec::new()).await;
    let request = Search {
        token: BearerToken::new("a\nb"),
    };
    let err = send(&rest(&server.base), &request).await.unwrap_err();
    assert!(
        matches!(
            err,
            Error::InvalidHeader {
                name: "authorization",
                ..
            }
        ),
        "{err:?}"
    );
    assert!(!format!("{err} {err:?}").contains("a\nb"));
    assert!(server.requests().await.is_empty());
}

/// Sends with a file.
struct Upload;

impl Request for Upload {
    type Response = Value;

    fn route(&self) -> Route {
        route!(POST "/test")
    }

    fn body(&self) -> Result<Body, serde_json::Error> {
        let files = [File::new("a.txt", b"hello".to_vec()).content_type("text/plain")];
        Body::json_with_files(&json!({"content": "hi"}), &files)
    }
}

#[tokio::test]
async fn sends_files_as_multipart() {
    let server = Server::start(vec![reply("200 OK", "{}")]).await;
    send(&rest(&server.base), &Upload).await.unwrap();

    let (head, body) = server.requests_with_bodies().await.remove(0);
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

/// Receives an image.
struct Image;

impl Request for Image {
    type Response = RawResponse;

    fn route(&self) -> Route {
        route!(GET "/test.png")
    }
}

#[tokio::test]
async fn reads_non_json_responses_as_bytes() {
    let server = Server::start(vec![
        reply("200 OK", "PNG-DATA").header("content-type", "image/png"),
    ])
    .await;
    let image = send(&rest(&server.base), &Image).await.unwrap();
    assert_eq!(image.content_type.as_deref(), Some("image/png"));
    assert_eq!(image.bytes, b"PNG-DATA");
    assert!(!format!("{image:?}").contains("PNG-DATA"));
    server.requests().await;
}

#[tokio::test]
async fn reads_optional_bodies() {
    struct Maybe;

    impl Request for Maybe {
        type Response = Option<Value>;

        fn route(&self) -> Route {
            route!(PUT "/test")
        }
    }

    let server = Server::start(vec![
        reply("201 Created", r#"{"id":"1"}"#),
        reply("204 No Content", ""),
    ])
    .await;
    let rest = rest(&server.base);
    assert_eq!(send(&rest, &Maybe).await.unwrap(), Some(json!({"id": "1"})));
    assert_eq!(send(&rest, &Maybe).await.unwrap(), None);
    server.requests().await;
}
