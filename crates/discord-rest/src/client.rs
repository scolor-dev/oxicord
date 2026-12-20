use std::fmt;
use std::sync::Arc;
use std::time::Duration;

use discord_model::Token;
use reqwest::StatusCode;
use reqwest::header::{AUTHORIZATION, CONTENT_TYPE, HeaderMap, HeaderValue};

use crate::ratelimit::RateLimiter;
use crate::{Auth, Body, Error, Request, Route};

const API_BASE: &str = "https://discord.com/api/v10";
const USER_AGENT: &str = concat!(
    "DiscordBot (https://github.com/scolor-dev/rikka, ",
    env!("CARGO_PKG_VERSION"),
    ")"
);
const TIMEOUT: Duration = Duration::from_secs(15);
/// 429 を受けたときに再試行する回数。
const MAX_RATE_LIMIT_RETRIES: u32 = 3;
/// 一時的なエラーで再試行する回数。5xx と通信エラーは冪等なメソッドだけ、
/// 接続できなかったとき (リクエストが届いていない) はどのメソッドでも再試行する。
const MAX_TRANSIENT_RETRIES: u32 = 2;
/// 再試行の待ち時間の初めの値。1 回ごとに倍にする。
const BACKOFF_BASE: Duration = Duration::from_millis(500);

/// Discord REST API のクライアント。
///
/// `Clone` は安く、clone したものどうしでレート制限の状態を共有する。
#[derive(Clone)]
pub struct Rest {
    inner: Arc<Inner>,
}

struct Inner {
    http: reqwest::Client,
    authorization: HeaderValue,
    base: String,
    limiter: RateLimiter,
    backoff_base: Duration,
}

impl fmt::Debug for Rest {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Rest")
            .field("base", &self.inner.base)
            .field("token", &"<redacted>")
            .finish()
    }
}

#[derive(Debug, thiserror::Error)]
pub enum BuildError {
    #[error("token contains characters that cannot be sent in a header")]
    InvalidToken,
    #[error("failed to build http client")]
    Http(#[from] reqwest::Error),
}

impl Rest {
    pub fn new(token: impl Into<Token>) -> Result<Self, BuildError> {
        Self::with_base(token, API_BASE)
    }

    /// 接続先を変えて作る (テスト用)。
    pub fn with_base(token: impl Into<Token>, base: impl Into<String>) -> Result<Self, BuildError> {
        let token = token.into();
        let mut authorization = HeaderValue::from_str(&format!("Bot {}", token.expose()))
            .map_err(|_| BuildError::InvalidToken)?;
        authorization.set_sensitive(true);

        let http = reqwest::Client::builder()
            .user_agent(USER_AGENT)
            .timeout(TIMEOUT)
            .build()?;

        Ok(Self {
            inner: Arc::new(Inner {
                http,
                authorization,
                base: base.into(),
                limiter: RateLimiter::default(),
                backoff_base: BACKOFF_BASE,
            }),
        })
    }

    /// 再試行の待ち時間を変える (テストを速くするため)。
    #[cfg(test)]
    pub(crate) fn with_backoff(mut self, base: Duration) -> Self {
        Arc::get_mut(&mut self.inner)
            .expect("set backoff before cloning")
            .backoff_base = base;
        self
    }

    /// リクエストを 1 件送る。レート制限を守り、429 や一時的なエラーは再試行する。
    pub async fn send<R: Request>(&self, request: &R) -> Result<R::Response, Error> {
        let route = request.route();
        let body = request.body().map_err(|source| Error::Encode {
            route: route.template,
            source,
        })?;
        let bytes = self.execute(&route, request.auth(), &body).await?;
        // 204 などの本文なしは null として読む (Response = () のため)
        let bytes: &[u8] = if bytes.is_empty() { b"null" } else { &bytes };
        serde_json::from_slice(bytes).map_err(|source| Error::Decode {
            route: route.template,
            source,
        })
    }

    /// 送って、成功したときの本文を返す。エンドポイントの型によらない部分
    /// (エンドポイントごとに同じものが作られないよう、generic にしない)。
    async fn execute(&self, route: &Route, auth: Auth, body: &Body) -> Result<Vec<u8>, Error> {
        let template = route.template;
        let mut rate_limit_retries = 0;
        let mut transient_retries = 0;
        loop {
            let permit = self.inner.limiter.acquire(route, auth).await?;
            let result = self.attempt(route, auth, body).await;

            let (outcome, retry_after) = match &result {
                Ok(res) => (
                    classify(Attempt::Status(res.status), route.is_idempotent()),
                    permit.finish(res.status, &res.headers, &res.body),
                ),
                Err(e) => {
                    // レスポンスがないので、レート制限の状態は変えない
                    drop(permit);
                    let attempt = if e.is_connect() {
                        Attempt::ConnectError
                    } else {
                        Attempt::HttpError
                    };
                    (classify(attempt, route.is_idempotent()), None)
                }
            };

            match outcome {
                Outcome::RetryRateLimited if rate_limit_retries < MAX_RATE_LIMIT_RETRIES => {
                    rate_limit_retries += 1;
                    continue; // 待つのは次の acquire
                }
                Outcome::RetryTransient if transient_retries < MAX_TRANSIENT_RETRIES => {
                    transient_retries += 1;
                    match &result {
                        Ok(res) => {
                            tracing::warn!(route = ?route, status = %res.status, "server error, retrying");
                        }
                        Err(e) => {
                            tracing::warn!(
                                route = ?route,
                                error = e as &dyn std::error::Error,
                                "http error, retrying"
                            );
                        }
                    }
                    tokio::time::sleep(backoff(self.inner.backoff_base, transient_retries)).await;
                    continue;
                }
                _ => {}
            }

            return match (outcome, result) {
                (Outcome::Success, Ok(res)) => Ok(res.body),
                (Outcome::RetryRateLimited, _) => Err(Error::RateLimited {
                    route: template,
                    retry_after: retry_after.unwrap_or_default(),
                }),
                (_, Ok(res)) => Err(Error::from_response(template, res.status, &res.body)),
                (_, Err(e)) => Err(Error::http(template, e)),
            };
        }
    }

    /// 1 回だけ送り、本文まで読む。
    async fn attempt(
        &self,
        route: &Route,
        auth: Auth,
        body: &Body,
    ) -> Result<Response, reqwest::Error> {
        let mut req = self.inner.http.request(
            route.method.clone(),
            format!("{}{}", self.inner.base, route.path),
        );
        if auth == Auth::Bot {
            req = req.header(AUTHORIZATION, self.inner.authorization.clone());
        }
        if let Body::Json(bytes) = body {
            req = req
                .header(CONTENT_TYPE, "application/json")
                .body(bytes.clone());
        }

        // reqwest のエラーは URL を含み、URL には interaction token が入ることがある
        let res = req.send().await.map_err(reqwest::Error::without_url)?;
        let status = res.status();
        let headers = res.headers().clone();
        let body = res
            .bytes()
            .await
            .map_err(reqwest::Error::without_url)?
            .into();
        Ok(Response {
            status,
            headers,
            body,
        })
    }
}

struct Response {
    status: StatusCode,
    headers: HeaderMap,
    body: Vec<u8>,
}

/// 1 回送った結果。
#[derive(Debug, Clone, Copy)]
enum Attempt {
    /// レスポンスが返ってきた。
    Status(StatusCode),
    /// 接続できなかった (リクエストは届いていない)。
    ConnectError,
    /// それ以外の通信エラー (タイムアウトなど。届いたかどうか分からない)。
    HttpError,
}

/// 結果をどう扱うか。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Outcome {
    Success,
    Failure,
    /// 429。待つべき時間はレート制限の側が覚えていて、次の acquire で待つ。
    RetryRateLimited,
    /// 一時的なエラー。少し待ってから送り直す。
    RetryTransient,
}

/// 返すか、送り直すかを決める。回数の上限は見ない。
fn classify(attempt: Attempt, idempotent: bool) -> Outcome {
    match attempt {
        Attempt::Status(StatusCode::TOO_MANY_REQUESTS) => Outcome::RetryRateLimited,
        Attempt::Status(s) if s.is_success() => Outcome::Success,
        // 届いたかもしれない POST などを送り直すと、メッセージが 2 回送られたりする
        Attempt::Status(s) if s.is_server_error() && idempotent => Outcome::RetryTransient,
        Attempt::Status(_) => Outcome::Failure,
        // 接続できなかったときはリクエストが届いていないので、POST などでも再試行してよい
        Attempt::ConnectError => Outcome::RetryTransient,
        Attempt::HttpError if idempotent => Outcome::RetryTransient,
        Attempt::HttpError => Outcome::Failure,
    }
}

fn backoff(base: Duration, attempt: u32) -> Duration {
    base * 2u32.pow(attempt - 1)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalizes_token_and_hides_it_from_debug() {
        for token in ["secret-token", "Bot secret-token", "  Bot secret-token\n"] {
            let rest = Rest::new(token).unwrap();
            assert_eq!(rest.inner.authorization, "Bot secret-token");
            assert!(!format!("{rest:?}").contains("secret-token"));
        }
    }

    #[test]
    fn classifies_attempts() {
        use Attempt::*;
        use Outcome::*;

        let status = |code: u16| Status(StatusCode::from_u16(code).unwrap());
        for idempotent in [true, false] {
            assert_eq!(classify(status(200), idempotent), Success);
            assert_eq!(classify(status(204), idempotent), Success);
            assert_eq!(classify(status(429), idempotent), RetryRateLimited);
            assert_eq!(classify(status(400), idempotent), Failure);
            assert_eq!(classify(status(401), idempotent), Failure);
            assert_eq!(classify(status(404), idempotent), Failure);
            assert_eq!(classify(ConnectError, idempotent), RetryTransient);
        }
        assert_eq!(classify(status(500), true), RetryTransient);
        assert_eq!(classify(status(502), true), RetryTransient);
        assert_eq!(classify(status(500), false), Failure);
        assert_eq!(classify(HttpError, true), RetryTransient);
        assert_eq!(classify(HttpError, false), Failure);
    }

    #[test]
    fn backoff_doubles() {
        let base = Duration::from_millis(500);
        assert_eq!(backoff(base, 1), Duration::from_millis(500));
        assert_eq!(backoff(base, 2), Duration::from_secs(1));
    }
}
