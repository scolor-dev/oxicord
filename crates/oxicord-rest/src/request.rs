//! [`Request`] (one endpoint), and building authentication and queries.

use std::fmt;

use oxicord_model::{ApplicationId, BearerToken, ClientSecret};
use serde::Serialize;
use serde_json::Value;

use crate::{Body, FromResponse, Route};

/// One endpoint.
///
/// Adding an endpoint only takes one struct implementing this trait. Sending, rate limits, and
/// error handling ([`crate::Rest::send`]) need no changes.
pub trait Request {
    /// The value returned on success. `()` for endpoints with no body (204).
    /// [`crate::RawResponse`] for non-JSON bodies (images, etc.).
    type Response: FromResponse;

    /// The method and path ([`crate::Route`]; built with `route!` inside the crate).
    fn route(&self) -> Route;

    /// The query string. Implement it only when there is one, adding fields with [`Query::push`].
    fn query(&self, query: &mut Query) {
        let _ = query;
    }

    /// The body. Leave unimplemented when there is none ([`Body::Empty`]).
    fn body(&self) -> Result<Body, serde_json::Error> {
        Ok(Body::Empty)
    }

    /// Which authentication to send with. Defaults to the bot token ([`Auth::Bot`]).
    fn auth(&self) -> Auth<'_> {
        Auth::Bot
    }

    /// The reason recorded in the audit log (`X-Audit-Log-Reason`). Implemented only by endpoints that support it.
    fn audit_log_reason(&self) -> Option<&str> {
        None
    }
}

/// Which authentication to send with.
#[derive(Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum Auth<'a> {
    /// Adds `Authorization: Bot <token>` (the bot token held by [`crate::Rest`]).
    Bot,
    /// Adds nothing. For endpoints authenticated by the token in the URL, such as interaction
    /// responses, followups, and Webhooks. Not subject to the global rate limit either.
    None,
    /// Adds `Authorization: Bearer <token>` (an `OAuth2` user access token).
    /// Not subject to the bot's global rate limit.
    Bearer(&'a BearerToken),
    /// Adds `Authorization: Basic <base64(client_id:client_secret)>`
    /// (the app identifying itself as a client at the `OAuth2` token URL; `client_secret_basic`).
    /// Not subject to the bot's global rate limit.
    Basic {
        /// The application ID.
        client_id: ApplicationId,
        /// The client secret.
        client_secret: &'a ClientSecret,
    },
}

// Do not show tokens or secrets
impl fmt::Debug for Auth<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Bot => f.write_str("Bot"),
            Self::None => f.write_str("None"),
            Self::Bearer(_) => f.write_str("Bearer(<redacted>)"),
            Self::Basic { client_id, .. } => write!(f, "Basic({client_id}:<redacted>)"),
        }
    }
}

/// Sends with a user access token instead of the bot token.
///
/// Wraps an endpoint usable with both a bot and `OAuth2` (`GET /users/@me`, etc.) to call it
/// as the user.
///
/// ```no_run
/// # async fn f(rest: oxicord_rest::Rest) -> Result<(), oxicord_rest::Error> {
/// use oxicord_rest::{Bearer, endpoints::GetMyUser};
///
/// let user = rest.send(&Bearer::new(GetMyUser, "access-token")).await?;
/// # Ok(()) }
/// ```
#[derive(Debug, Clone)]
pub struct Bearer<R> {
    /// The wrapped endpoint.
    pub request: R,
    /// The user access token.
    pub token: BearerToken,
}

impl<R> Bearer<R> {
    #[must_use]
    pub fn new(request: R, token: impl Into<BearerToken>) -> Self {
        Self {
            request,
            token: token.into(),
        }
    }
}

impl<R: Request> Request for Bearer<R> {
    type Response = R::Response;

    fn route(&self) -> Route {
        self.request.route()
    }

    fn query(&self, query: &mut Query) {
        self.request.query(query);
    }

    fn body(&self) -> Result<Body, serde_json::Error> {
        self.request.body()
    }

    fn auth(&self) -> Auth<'_> {
        Auth::Bearer(&self.token)
    }

    fn audit_log_reason(&self) -> Option<&str> {
        self.request.audit_log_reason()
    }
}

/// A query string.
///
/// Values are written in their JSON form (following Discord's conventions).
/// - Null (`None`) omits the field entirely.
/// - Booleans are `true` / `false`, numbers as is, strings (including IDs and timestamps) as is.
/// - Arrays repeat the same name (`?id=1&id=2`).
///
/// If a value cannot be encoded as JSON, sending fails with [`crate::Error::Encode`].
#[derive(Debug, Default)]
pub struct Query {
    pairs: Vec<(&'static str, String)>,
    error: Option<serde_json::Error>,
}

impl Query {
    /// Adds a field. Does nothing for `None`.
    pub fn push<T: Serialize + ?Sized>(&mut self, key: &'static str, value: &T) {
        if self.error.is_some() {
            return;
        }
        match serde_json::to_value(value) {
            Ok(value) => self.push_value(key, value, true),
            Err(e) => self.error = Some(e),
        }
    }

    /// Adds an array as one value joined with `,`, instead of repeating the name
    /// (for fields where the official docs specify a separator, like `?sku_ids=1,2`).
    pub fn push_joined<T: Serialize>(&mut self, key: &'static str, values: Option<&[T]>) {
        let Some(values) = values else {
            return;
        };
        let mut parts = Vec::new();
        for v in values {
            match serde_json::to_value(v) {
                Ok(v) => match scalar(v) {
                    Ok(Some(s)) => parts.push(s),
                    Ok(None) => {}
                    Err(e) => {
                        self.error.get_or_insert(e);
                        return;
                    }
                },
                Err(e) => {
                    self.error.get_or_insert(e);
                    return;
                }
            }
        }
        self.pairs.push((key, parts.join(",")));
    }

    fn push_value(&mut self, key: &'static str, value: Value, top: bool) {
        match value {
            Value::Array(items) if top => {
                for item in items {
                    self.push_value(key, item, false);
                }
            }
            v => match scalar(v) {
                Ok(Some(s)) => self.pairs.push((key, s)),
                Ok(None) => {}
                Err(e) => {
                    self.error.get_or_insert(e);
                }
            },
        }
    }

    /// The fields added (names and values before encoding).
    #[must_use]
    pub fn pairs(&self) -> &[(&'static str, String)] {
        &self.pairs
    }

    /// Whether there are no fields.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.pairs.is_empty()
    }

    /// The `a=1&b=2` form (without the leading `?`).
    #[must_use]
    pub fn encode(&self) -> String {
        self.pairs
            .iter()
            .map(|(k, v)| format!("{}={}", percent_encode(k), percent_encode(v)))
            .collect::<Vec<_>>()
            .join("&")
    }

    /// The error, if a value could not be encoded as JSON.
    pub fn into_result(self) -> Result<Self, serde_json::Error> {
        match self.error {
            Some(e) => Err(e),
            None => Ok(self),
        }
    }
}

/// One query value. Null is None.
fn scalar(value: Value) -> Result<Option<String>, serde_json::Error> {
    match value {
        Value::Null => Ok(None),
        Value::Bool(b) => Ok(Some(b.to_string())),
        Value::Number(n) => Ok(Some(n.to_string())),
        Value::String(s) => Ok(Some(s)),
        Value::Array(_) | Value::Object(_) => {
            Err(<serde_json::Error as serde::ser::Error>::custom(
                "a query value must be a scalar or an array of scalars",
            ))
        }
    }
}

/// Makes a value safe to put in a URL (everything except alphanumerics and `-_.~` becomes `%XX`).
pub(crate) fn percent_encode(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for b in s.bytes() {
        if b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.' | b'~') {
            out.push(b as char);
        } else {
            out.push_str(&format!("%{b:02X}"));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use oxicord_model::{RoleId, UserId};

    use super::*;

    #[test]
    fn encodes_values_like_discord_expects() {
        let mut q = Query::default();
        q.push("with_counts", &Some(true));
        q.push("limit", &Some(100u32));
        q.push("after", &Some(UserId::new(42)));
        q.push("before", &None::<UserId>);
        q.push("query", &"a b&c=d/ü");
        q.push("author_id", &vec![UserId::new(1), UserId::new(2)]);
        q.push_joined("sku_ids", Some(&[RoleId::new(3), RoleId::new(4)][..]));
        q.push_joined("none", None::<&[u8]>);
        let q = q.into_result().unwrap();
        assert_eq!(
            q.encode(),
            "with_counts=true&limit=100&after=42&query=a%20b%26c%3Dd%2F%C3%BC\
             &author_id=1&author_id=2&sku_ids=3%2C4"
        );
    }

    #[test]
    fn rejects_objects() {
        let mut q = Query::default();
        q.push("x", &serde_json::json!({"a": 1}));
        assert!(q.into_result().is_err());
    }

    #[test]
    fn hides_bearer_tokens() {
        let token = BearerToken::new("Bearer secret");
        assert_eq!(token.expose(), "secret");
        assert!(!format!("{token:?} {:?}", Auth::Bearer(&token)).contains("secret"));
        let secret = ClientSecret::new("client-secret");
        let basic = Auth::Basic {
            client_id: ApplicationId::new(1),
            client_secret: &secret,
        };
        assert_eq!(format!("{basic:?}"), "Basic(1:<redacted>)");
    }
}
