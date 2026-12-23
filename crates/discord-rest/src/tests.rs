//! 手元に立てた偽の HTTP サーバーで、送信まわり ([`Rest::send`]) を確かめる。

use std::net::SocketAddr;
use std::time::Duration;

use reqwest::StatusCode;
use serde_json::{Value, json};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};
use tokio::task::JoinHandle;
use tokio::time::{Instant, timeout};

use crate::route::route;
use crate::*;

const WAIT: Duration = Duration::from_secs(5);
const TOKEN: &str = "secret-bot-token";
/// テストでの再試行の待ち時間。本番の値だと遅いので短くする。
const BACKOFF: Duration = Duration::from_millis(1);

/// 偽サーバーが返す 1 件の応答。
struct Reply {
    status: &'static str,
    headers: Vec<(&'static str, String)>,
    body: String,
}

fn reply(status: &'static str, body: impl Into<String>) -> Reply {
    Reply {
        status,
        headers: Vec::new(),
        body: body.into(),
    }
}

impl Reply {
    fn header(mut self, name: &'static str, value: impl Into<String>) -> Self {
        self.headers.push((name, value.into()));
        self
    }
}

/// 決めた応答を順に 1 件ずつ返す偽サーバー。返し終わったら閉じる (以降の接続は拒否される)。
struct Server {
    base: String,
    task: JoinHandle<Vec<(String, Vec<u8>)>>,
}

impl Server {
    async fn start(replies: Vec<Reply>) -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        Self::on(listener, replies)
    }

    fn on(listener: TcpListener, replies: Vec<Reply>) -> Self {
        let base = format!("http://{}", listener.local_addr().unwrap());
        let task = tokio::spawn(async move {
            let mut requests = Vec::new();
            for reply in replies {
                let (mut tcp, _) = listener.accept().await.unwrap();
                requests.push(read_request(&mut tcp).await);
                write_reply(&mut tcp, reply).await;
            }
            requests
        });
        Self { base, task }
    }

    /// 届いたリクエスト (先頭行とヘッダ。小文字にしたもの) を、届いた順に返す。
    async fn requests(self) -> Vec<String> {
        self.requests_with_bodies()
            .await
            .into_iter()
            .map(|(head, _)| head)
            .collect()
    }

    /// 届いたリクエストの、先頭行とヘッダ (小文字にしたもの) と本文。
    async fn requests_with_bodies(self) -> Vec<(String, Vec<u8>)> {
        timeout(WAIT, self.task).await.unwrap().unwrap()
    }
}

async fn read_request(tcp: &mut TcpStream) -> (String, Vec<u8>) {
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

async fn write_reply(tcp: &mut TcpStream, reply: Reply) {
    let mut response = format!("HTTP/1.1 {}\r\nConnection: close\r\n", reply.status);
    // 204 には Content-Length を付けない
    if !reply.status.starts_with("204") {
        response += &format!("Content-Length: {}\r\n", reply.body.len());
    }
    for (name, value) in reply.headers {
        response += &format!("{name}: {value}\r\n");
    }
    response += "\r\n";
    response += &reply.body;
    tcp.write_all(response.as_bytes()).await.unwrap();
    tcp.shutdown().await.ok();
}

fn rest(base: &str) -> Rest {
    Rest::with_base(TOKEN, base).unwrap().with_backoff(BACKOFF)
}

/// 何も待ち受けていないアドレス (接続は拒否される)。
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

/// URL にトークンが入るエンドポイント (webhook や interaction の followup など)。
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
    // 届いたかもしれない POST を送り直すと、メッセージが 2 回送られたりする
    let server = Server::start(vec![reply("500 Internal Server Error", "")]).await;

    let err = send(&rest(&server.base), &Post).await.unwrap_err();
    // 再試行していれば、サーバーが閉じたあとなので通信エラーになるはず
    assert_eq!(err.status(), Some(StatusCode::INTERNAL_SERVER_ERROR));
    let requests = server.requests().await;
    assert_eq!(requests.len(), 1);
    assert!(requests[0].starts_with("post /test http/1.1"));
    assert!(requests[0].contains("content-type: application/json"));
}

#[tokio::test]
async fn retries_post_when_connection_is_refused() {
    // 接続できなかったならリクエストは届いていないので、POST でも送り直してよい
    let addr = closed_addr().await;
    let rest = Rest::with_base(TOKEN, format!("http://{addr}"))
        .unwrap()
        .with_backoff(Duration::from_millis(300));

    // 1 回目は拒否され、再試行を待っている間に待ち受けを始める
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
    // 429 は冪等でないメソッドでも、待ってから送り直す (処理されていないため)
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
    // Cloudflare の HTML などは中身を出さない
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
    assert!(requests[0].contains(&format!("authorization: bot {TOKEN}")));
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
    // 接続先のアドレス (IP とポート) は出てよいが、URL は出さない
    let url = server.base.clone();

    let mut errors = vec![
        send(&rest, &ExecuteWebhook).await.unwrap_err(),
        send(&rest, &ExecuteWebhook).await.unwrap_err(),
        send(&rest, &ExecuteWebhook).await.unwrap_err(),
    ];
    server.requests().await;
    // 通信エラー (サーバーは閉じた)
    errors.push(send(&rest, &ExecuteWebhook).await.unwrap_err());
    errors.push(send(&rest, &Get).await.unwrap_err());
    assert!(matches!(errors[1], Error::Decode { .. }), "{:?}", errors[1]);
    assert!(matches!(errors[3], Error::Http { .. }), "{:?}", errors[3]);

    for err in &errors {
        let text = format!("{err} | {err:?} | {:?}", std::error::Error::source(err));
        assert!(text.contains("/webhooks/{webhook_id}/{webhook_token}") || text.contains("/test"));
        for secret in [TOKEN, WEBHOOK_TOKEN, url.as_str(), "/webhooks/1/"] {
            assert!(!text.contains(secret), "{secret} leaked: {text}");
        }
    }
    assert!(!format!("{rest:?}").contains(TOKEN));
}

/// クエリ・監査ログの理由・ユーザーのアクセストークンを付けるリクエスト。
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
    // UTF-8 を URL エンコードして送る (ヘッダは小文字にしてある)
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
    assert!(!head.contains(TOKEN), "{head}");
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

/// ファイルを付けて送る。
struct Upload;

impl Request for Upload {
    type Response = Value;

    fn route(&self) -> Route {
        route!(POST "/test")
    }

    fn body(&self) -> Result<Body, serde_json::Error> {
        let files = [File::new("a.txt", b"hello".to_vec()).with_content_type("text/plain")];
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

/// 画像を受け取る。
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

mod interaction;

mod guild_admin;

mod guild_event;

mod oauth2;

mod docs_only;
