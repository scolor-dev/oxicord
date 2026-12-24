//! [`Rest`] (送信・再試行・レート制限の組み合わせ) と、その作り方。

use std::fmt;
use std::sync::Arc;
use std::time::Duration;

use oxicord_model::Token;
use reqwest::StatusCode;
use reqwest::header::{AUTHORIZATION, CONTENT_TYPE, HeaderMap, HeaderValue};

use crate::oauth2::basic_credentials;
use crate::ratelimit::RateLimiter;
use crate::request::percent_encode;
use crate::{Auth, Body, Error, FromResponse, Query, Request, Route};

const API_BASE: &str = "https://discord.com/api/v10";
const USER_AGENT: &str = concat!(
    "DiscordBot (https://github.com/scolor-dev/oxicord, ",
    env!("CARGO_PKG_VERSION"),
    ")"
);
/// 監査ログに残す理由のヘッダ。
const AUDIT_LOG_REASON: &str = "x-audit-log-reason";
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
    /// `Bot <token>`。bot のトークンを持たないとき ([`Rest::without_token`]) は None。
    authorization: Option<HeaderValue>,
    base: String,
    limiter: RateLimiter,
    backoff_base: Duration,
}

// bot のトークンは伏せ字にし、HTTP のクライアントとレート制限の状態は出さない
impl fmt::Debug for Rest {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Rest")
            .field("base", &self.inner.base)
            .field(
                "token",
                &self.inner.authorization.as_ref().map(|_| "<redacted>"),
            )
            .finish_non_exhaustive()
    }
}

/// [`Rest`] を作れなかった。
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum BuildError {
    /// bot のトークンが、ヘッダに入れられない文字 (改行など) を含んでいる。
    #[error("token contains characters that cannot be sent in a header")]
    InvalidToken,
    /// HTTP のクライアントを作れなかった。
    #[error("failed to build HTTP client")]
    Http(#[from] reqwest::Error),
}

impl Rest {
    /// bot のトークンで作る。接続先は Discord の API (v10)。
    pub fn new(token: impl Into<Token>) -> Result<Self, BuildError> {
        Self::with_base(token, API_BASE)
    }

    /// 接続先を変えて作る (テスト用)。
    pub fn with_base(token: impl Into<Token>, base: impl Into<String>) -> Result<Self, BuildError> {
        let token = token.into();
        let mut authorization = HeaderValue::from_str(&format!("Bot {}", token.expose()))
            .map_err(|_| BuildError::InvalidToken)?;
        authorization.set_sensitive(true);
        Self::build(Some(authorization), base.into())
    }

    /// bot のトークンを持たずに作る。
    ///
    /// bot を持たないアプリが `OAuth2` だけを使うとき (トークンの URL と、[`crate::Bearer`] で
    /// 包んだユーザーとしての呼び出し、URL の token で認証する Webhook など) に使う。
    /// bot のトークンが要るエンドポイントを送ると [`Error::MissingToken`] になる (送らない)。
    pub fn without_token() -> Result<Self, BuildError> {
        Self::without_token_with_base(API_BASE)
    }

    /// [`Rest::without_token`] の、接続先を変えて作るもの (テスト用)。
    pub fn without_token_with_base(base: impl Into<String>) -> Result<Self, BuildError> {
        Self::build(None, base.into())
    }

    fn build(authorization: Option<HeaderValue>, base: String) -> Result<Self, BuildError> {
        let http = reqwest::Client::builder()
            .user_agent(USER_AGENT)
            .timeout(TIMEOUT)
            .build()?;

        Ok(Self {
            inner: Arc::new(Inner {
                http,
                authorization,
                base,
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
        let template = route.template;
        let encode = |source| Error::Encode {
            route: template,
            source,
        };
        let body = request.body().map_err(encode)?;
        let mut query = Query::default();
        request.query(&mut query);
        let query = query.into_result().map_err(encode)?;
        let outgoing = self.prepare(
            &route,
            &query,
            request.auth(),
            request.audit_log_reason(),
            body,
        )?;

        let res = self.execute(&outgoing).await?;
        let content_type = res
            .headers
            .get(CONTENT_TYPE)
            .and_then(|v| v.to_str().ok())
            .map(str::to_owned);
        R::Response::from_response(content_type.as_deref(), res.body).map_err(|source| {
            Error::Decode {
                route: template,
                source,
            }
        })
    }

    /// 送るものを、エンドポイントの型によらない形にまとめる。
    fn prepare<'a>(
        &self,
        route: &'a Route,
        query: &Query,
        auth: Auth<'_>,
        reason: Option<&str>,
        body: Body,
    ) -> Result<Outgoing<'a>, Error> {
        let mut url = format!("{}{}", self.inner.base, route.path);
        if !query.is_empty() {
            url.push('?');
            url += &query.encode();
        }

        let invalid = |name| Error::InvalidHeader {
            route: route.template,
            name,
        };
        let authorization = match auth {
            Auth::Bot => Some(
                self.inner
                    .authorization
                    .clone()
                    .ok_or(Error::MissingToken {
                        route: route.template,
                    })?,
            ),
            Auth::None => None,
            Auth::Bearer(token) => {
                let mut value = HeaderValue::from_str(&format!("Bearer {}", token.expose()))
                    .map_err(|_| invalid("authorization"))?;
                value.set_sensitive(true);
                Some(value)
            }
            Auth::Basic {
                client_id,
                client_secret,
            } => {
                let mut value = HeaderValue::from_str(&basic_credentials(client_id, client_secret))
                    .map_err(|_| invalid("authorization"))?;
                value.set_sensitive(true);
                Some(value)
            }
        };
        let reason = reason
            .map(|r| HeaderValue::from_str(&percent_encode(r)))
            .transpose()
            .map_err(|_| invalid(AUDIT_LOG_REASON))?;
        let (content_type, body) = match body {
            Body::Empty => (None, None),
            Body::Json(bytes) => (
                Some(HeaderValue::from_static("application/json")),
                Some(bytes),
            ),
            Body::Multipart(form) => {
                let (bytes, content_type) = form.encode();
                let content_type =
                    HeaderValue::from_str(&content_type).map_err(|_| invalid("content-type"))?;
                (Some(content_type), Some(bytes))
            }
            Body::UrlEncoded(form) => (
                Some(HeaderValue::from_static(
                    "application/x-www-form-urlencoded",
                )),
                Some(form.encode().into_bytes()),
            ),
        };

        Ok(Outgoing {
            route,
            url,
            global: auth == Auth::Bot,
            authorization,
            reason,
            content_type,
            body,
        })
    }

    /// 送って、成功したときのレスポンスを返す。エンドポイントの型によらない部分
    /// (エンドポイントごとに同じものが作られないよう、generic にしない)。
    async fn execute(&self, outgoing: &Outgoing<'_>) -> Result<Response, Error> {
        let route = outgoing.route;
        let template = route.template;
        // レート制限は、bot のトークンのときだけグローバルの制限を数える
        let auth = if outgoing.global {
            Auth::Bot
        } else {
            Auth::None
        };
        let mut rate_limit_retries = 0;
        let mut transient_retries = 0;
        loop {
            let permit = self.inner.limiter.acquire(route, auth).await?;
            let result = self.attempt(outgoing).await;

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
                                "HTTP error, retrying"
                            );
                        }
                    }
                    tokio::time::sleep(backoff(self.inner.backoff_base, transient_retries)).await;
                    continue;
                }
                _ => {}
            }

            return match (outcome, result) {
                (Outcome::Success, Ok(res)) => Ok(res),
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
    async fn attempt(&self, outgoing: &Outgoing<'_>) -> Result<Response, reqwest::Error> {
        let mut req = self
            .inner
            .http
            .request(outgoing.route.method.clone(), &outgoing.url);
        if let Some(value) = &outgoing.authorization {
            req = req.header(AUTHORIZATION, value.clone());
        }
        if let Some(value) = &outgoing.reason {
            req = req.header(AUDIT_LOG_REASON, value.clone());
        }
        if let (Some(content_type), Some(body)) = (&outgoing.content_type, &outgoing.body) {
            req = req
                .header(CONTENT_TYPE, content_type.clone())
                .body(body.clone());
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

/// 送るもの。再試行のたびに同じものを送る。
struct Outgoing<'a> {
    route: &'a Route,
    /// クエリまで含めた URL。token を含むことがあるので外に出さない。
    url: String,
    /// bot のトークンで送る (グローバルのレート制限を数える) か。
    global: bool,
    authorization: Option<HeaderValue>,
    reason: Option<HeaderValue>,
    content_type: Option<HeaderValue>,
    body: Option<Vec<u8>>,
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
            assert_eq!(
                rest.inner.authorization.as_ref().unwrap(),
                "Bot secret-token"
            );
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
