use std::fmt;
use std::sync::Arc;
use std::time::Duration;

use discord_model::Token;
use reqwest::StatusCode;
use reqwest::header::{AUTHORIZATION, CONTENT_TYPE, HeaderValue};

use crate::ratelimit::RateLimiter;
use crate::{Auth, Body, Error, Request};

const API_BASE: &str = "https://discord.com/api/v10";
const USER_AGENT: &str = concat!(
    "DiscordBot (https://github.com/scolor-dev/rikka, ",
    env!("CARGO_PKG_VERSION"),
    ")"
);
const TIMEOUT: Duration = Duration::from_secs(15);
/// 429 を受けたときに再試行する回数。
const MAX_RATE_LIMIT_RETRIES: u32 = 3;
/// 5xx や通信エラーで再試行する回数 (冪等なメソッドだけ)。
const MAX_SERVER_ERROR_RETRIES: u32 = 2;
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
    #[error("failed to build http client: {0}")]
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
        let template = route.template;
        let auth = request.auth();
        let body = request.body().map_err(|source| Error::Encode {
            route: template,
            source,
        })?;

        let mut rate_limit_retries = 0;
        let mut server_error_retries = 0;
        loop {
            let mut permit = self.inner.limiter.acquire(&route, auth).await?;

            let mut req = self.inner.http.request(
                route.method.clone(),
                format!("{}{}", self.inner.base, route.path),
            );
            if auth == Auth::Bot {
                req = req.header(AUTHORIZATION, self.inner.authorization.clone());
            }
            if let Body::Json(bytes) = &body {
                req = req
                    .header(CONTENT_TYPE, "application/json")
                    .body(bytes.clone());
            }

            let result = async {
                let res = req.send().await?;
                let status = res.status();
                let headers = res.headers().clone();
                let bytes = res.bytes().await?;
                Ok::<_, reqwest::Error>((status, headers, bytes))
            }
            .await;

            let (status, headers, bytes) = match result {
                Ok(r) => r,
                Err(e) => {
                    drop(permit);
                    // 接続できなかったときはリクエストが届いていないので、POST などでも再試行してよい
                    if (route.is_idempotent() || e.is_connect())
                        && server_error_retries < MAX_SERVER_ERROR_RETRIES
                    {
                        server_error_retries += 1;
                        tracing::warn!(route = ?route, error = %e.without_url(), "http error, retrying");
                        tokio::time::sleep(backoff(self.inner.backoff_base, server_error_retries))
                            .await;
                        continue;
                    }
                    return Err(Error::http(template, e));
                }
            };

            permit.update(&headers);

            if status == StatusCode::TOO_MANY_REQUESTS {
                let retry_after = permit.rate_limited(&headers, &bytes);
                drop(permit);
                if rate_limit_retries < MAX_RATE_LIMIT_RETRIES {
                    rate_limit_retries += 1;
                    continue; // 待つのは次の acquire
                }
                return Err(Error::RateLimited {
                    route: template,
                    retry_after,
                });
            }

            if status.is_success() {
                drop(permit);
                // 204 などの本文なしは null として読む (Response = () のため)
                let bytes: &[u8] = if bytes.is_empty() { b"null" } else { &bytes };
                return serde_json::from_slice(bytes).map_err(|source| Error::Decode {
                    route: template,
                    source,
                });
            }

            if status == StatusCode::UNAUTHORIZED || status == StatusCode::FORBIDDEN {
                permit.invalid();
            }
            drop(permit);

            if status.is_server_error()
                && route.is_idempotent()
                && server_error_retries < MAX_SERVER_ERROR_RETRIES
            {
                server_error_retries += 1;
                tracing::warn!(route = ?route, %status, "server error, retrying");
                tokio::time::sleep(backoff(self.inner.backoff_base, server_error_retries)).await;
                continue;
            }

            return Err(Error::from_response(template, status, &bytes));
        }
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
}
