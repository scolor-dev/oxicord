//! [`Rest`] (sending, retries, and rate limits put together) and how to build it.

use std::fmt;
use std::sync::Arc;
use std::time::Duration;

use oxicord_model::Token;
use reqwest::StatusCode;
use reqwest::header::{AUTHORIZATION, CONTENT_TYPE, HeaderMap, HeaderValue};

use crate::base64::basic_credentials;
use crate::ratelimit::RateLimiter;
use crate::request::percent_encode;
use crate::{Auth, Body, Error, FromResponse, Query, Request, Route};

const API_BASE: &str = "https://discord.com/api/v10";
const USER_AGENT: &str = concat!(
    "DiscordBot (https://github.com/scolor-dev/oxicord, ",
    env!("CARGO_PKG_VERSION"),
    ")"
);
/// The header carrying the reason recorded in the audit log.
const AUDIT_LOG_REASON: &str = "x-audit-log-reason";
const TIMEOUT: Duration = Duration::from_secs(15);
/// How many times to retry after a 429.
const MAX_RATE_LIMIT_RETRIES: u32 = 3;
/// How many times to retry on transient errors. 5xx and transport errors are retried only for
/// idempotent methods; connection failures (the request never arrived) are retried for any method.
const MAX_TRANSIENT_RETRIES: u32 = 2;
/// The initial retry delay. Doubled on each retry.
const BACKOFF_BASE: Duration = Duration::from_millis(500);

/// A Discord REST API client.
///
/// `Clone` is cheap, and clones share the rate limit state.
#[derive(Clone)]
pub struct Rest {
    inner: Arc<Inner>,
}

struct Inner {
    http: reqwest::Client,
    /// `Bot <token>`. None when there is no bot token ([`Rest::without_token`]).
    authorization: Option<HeaderValue>,
    base: String,
    limiter: RateLimiter,
    backoff_base: Duration,
}

// Redact the bot token, and do not show the HTTP client or the rate limit state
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

/// A [`Rest`] could not be built.
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum BuildError {
    /// The bot token contains characters not allowed in a header (newlines, etc.).
    #[error("token contains characters that cannot be sent in a header")]
    InvalidToken,
    /// No rustls crypto provider is installed: the `aws-lc-rs` feature is off, and the app has
    /// not installed one with `rustls::crypto::CryptoProvider::install_default`.
    #[error("no TLS crypto provider is installed")]
    NoCryptoProvider,
    /// The HTTP client could not be built.
    #[error("failed to build HTTP client")]
    Http(#[from] reqwest::Error),
}

impl Rest {
    /// Creates a client with a bot token. It connects to the Discord API (v10).
    pub fn new(token: impl Into<Token>) -> Result<Self, BuildError> {
        Self::with_base(token, API_BASE)
    }

    /// Creates a client with a different base URL (for tests).
    pub fn with_base(token: impl Into<Token>, base: impl Into<String>) -> Result<Self, BuildError> {
        let token = token.into();
        let mut authorization = HeaderValue::from_str(&format!("Bot {}", token.expose()))
            .map_err(|_| BuildError::InvalidToken)?;
        authorization.set_sensitive(true);
        Self::build(Some(authorization), base.into())
    }

    /// Creates a client without a bot token.
    ///
    /// Used by apps without a bot that only use `OAuth2` (the token URL, calls as the user
    /// wrapped in [`crate::Bearer`], Webhooks authenticated by the token in the URL, etc.).
    /// Sending an endpoint that needs a bot token gives [`Error::MissingToken`] (nothing is sent).
    pub fn without_token() -> Result<Self, BuildError> {
        Self::without_token_with_base(API_BASE)
    }

    /// [`Rest::without_token`] with a different base URL (for tests).
    pub fn without_token_with_base(base: impl Into<String>) -> Result<Self, BuildError> {
        Self::build(None, base.into())
    }

    fn build(authorization: Option<HeaderValue>, base: String) -> Result<Self, BuildError> {
        // Without a provider, reqwest panics while building the client
        if !crate::tls::install_crypto_provider() {
            return Err(BuildError::NoCryptoProvider);
        }
        // Always rustls (even if another dependency turns on reqwest's native-tls), so that the
        // aws-lc-rs feature (or the app's own provider) decides the crypto
        let http = reqwest::Client::builder()
            .tls_backend_rustls()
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

    /// Changes the retry delay (to make tests fast).
    #[cfg(test)]
    pub(crate) fn with_backoff(mut self, base: Duration) -> Self {
        Arc::get_mut(&mut self.inner)
            .expect("set backoff before cloning")
            .backoff_base = base;
        self
    }

    /// Sends one request. Respects the rate limits and retries 429s and transient errors.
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

    /// Gathers what to send into a form independent of the endpoint type.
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

    /// Sends and returns the response on success. The part independent of the endpoint type
    /// (not generic, so that it is not instantiated once per endpoint).
    async fn execute(&self, outgoing: &Outgoing<'_>) -> Result<Response, Error> {
        let route = outgoing.route;
        let template = route.template;
        // For rate limits, only the bot token counts toward the global limit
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
                    // There is no response, so the rate limit state is left unchanged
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
                    continue; // The wait happens in the next acquire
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

    /// Sends once and reads the whole body.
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

        // reqwest errors contain the URL, and the URL may contain an interaction token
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

/// What to send. The same thing is sent on every retry.
struct Outgoing<'a> {
    route: &'a Route,
    /// The URL including the query. Never exposed, since it may contain a token.
    url: String,
    /// Whether this is sent with the bot token (counts toward the global rate limit).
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

/// The result of one send.
#[derive(Debug, Clone, Copy)]
enum Attempt {
    /// A response came back.
    Status(StatusCode),
    /// Could not connect (the request never arrived).
    ConnectError,
    /// Any other transport error (timeout, etc.; unknown whether it arrived).
    HttpError,
}

/// How to handle a result.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Outcome {
    Success,
    Failure,
    /// 429. The rate limiter remembers how long to wait, and the next acquire waits.
    RetryRateLimited,
    /// A transient error. Resend after a short wait.
    RetryTransient,
}

/// Decides whether to return or resend. Does not look at the retry limits.
fn classify(attempt: Attempt, idempotent: bool) -> Outcome {
    match attempt {
        Attempt::Status(StatusCode::TOO_MANY_REQUESTS) => Outcome::RetryRateLimited,
        Attempt::Status(s) if s.is_success() => Outcome::Success,
        // Resending a POST etc. that may have arrived could, e.g., send a message twice
        Attempt::Status(s) if s.is_server_error() && idempotent => Outcome::RetryTransient,
        Attempt::Status(_) => Outcome::Failure,
        // When the connection failed the request never arrived, so even a POST etc. may be retried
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

    /// Without a provider, building fails with an error instead of reqwest's panic.
    /// The other tests build a client, so CI runs this one alone (`no_crypto_provider`).
    #[test]
    #[cfg(not(feature = "aws-lc-rs"))]
    fn no_crypto_provider_is_an_error() {
        assert!(matches!(
            Rest::new("token"),
            Err(BuildError::NoCryptoProvider)
        ));
    }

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
