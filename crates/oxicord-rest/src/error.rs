//! Errors of oxicord-rest ([`Error`]).

use std::time::Duration;

use reqwest::StatusCode;
use serde::Deserialize;

/// An error of oxicord-rest.
///
/// No error contains a URL or token (`route` is the form without IDs).
///
/// Display describes only this layer; the underlying error is reachable through `source()`
/// (to show the causes too, walk the chain on the logging side).
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum Error {
    /// Discord returned an error.
    #[error("{route}: Discord returned {status}{}: {message}", code.map(|c| format!(" (code {c})")).unwrap_or_default())]
    Discord {
        route: &'static str,
        status: StatusCode,
        /// The Discord error code (e.g. 50013 = missing permissions). None if not JSON.
        code: Option<u64>,
        message: String,
        /// Details of input validation errors (which fields are wrong).
        errors: Option<serde_json::Value>,
    },

    /// 429s kept coming and the request did not go through within the set number of retries.
    #[error("{route}: still rate limited after retries (retry after {retry_after:?})")]
    RateLimited {
        route: &'static str,
        retry_after: Duration,
    },

    /// Too many 401 / 403 / 429 responses, so sending is stopped here before the IP gets banned.
    #[error("too many invalid requests; refusing to send until {resets_in:?} from now")]
    InvalidRequestLimit { resets_in: Duration },

    /// A transport error (cannot connect, timeout, etc.).
    #[error("{route}: HTTP request failed")]
    Http {
        route: &'static str,
        #[source]
        source: reqwest::Error,
    },

    /// The body could not be encoded as JSON.
    #[error("{route}: failed to encode body")]
    Encode {
        route: &'static str,
        #[source]
        source: serde_json::Error,
    },

    /// A value contained characters not allowed in a header (an access token with a newline, etc.).
    #[error("{route}: the value of the {name} header contains invalid characters")]
    InvalidHeader {
        route: &'static str,
        name: &'static str,
    },

    /// An endpoint that needs a bot token was sent with a [`crate::Rest`] that has no bot token
    /// ([`crate::Rest::without_token`]) (nothing was sent).
    #[error("{route}: this client has no bot token")]
    MissingToken { route: &'static str },

    /// The request succeeded, but the returned body could not be decoded into the expected type.
    #[error("{route}: failed to decode response")]
    Decode {
        route: &'static str,
        #[source]
        source: serde_json::Error,
    },
}

impl Error {
    /// The Discord error code.
    #[must_use]
    pub fn code(&self) -> Option<u64> {
        match self {
            Self::Discord { code, .. } => *code,
            _ => None,
        }
    }

    /// The HTTP status Discord returned (only for [`Error::Discord`]).
    #[must_use]
    pub fn status(&self) -> Option<StatusCode> {
        match self {
            Self::Discord { status, .. } => Some(*status),
            _ => None,
        }
    }

    /// Whether Discord rejected the token (401).
    #[must_use]
    pub fn is_unauthorized(&self) -> bool {
        self.status() == Some(StatusCode::UNAUTHORIZED)
    }

    pub(crate) fn http(route: &'static str, source: reqwest::Error) -> Self {
        // reqwest errors contain the URL, and the URL may contain an interaction token
        Self::Http {
            route,
            source: source.without_url(),
        }
    }

    pub(crate) fn from_response(route: &'static str, status: StatusCode, body: &[u8]) -> Self {
        #[derive(Deserialize)]
        struct DiscordError {
            #[serde(default)]
            code: Option<u64>,
            #[serde(default)]
            message: String,
            #[serde(default)]
            errors: Option<serde_json::Value>,
            /// The `OAuth2` token URL returns errors in the RFC 6749 form (`error`, `error_description`).
            #[serde(default)]
            error: Option<String>,
            #[serde(default)]
            error_description: Option<String>,
        }

        match serde_json::from_slice::<DiscordError>(body) {
            Ok(e) => {
                // In the OAuth2 form, produce e.g. `invalid_grant: Invalid "code" in request.`
                let message = match (e.message.is_empty(), e.error) {
                    (true, Some(error)) => match e.error_description {
                        Some(description) => format!("{error}: {description}"),
                        None => error,
                    },
                    _ => e.message,
                };
                Self::Discord {
                    route,
                    status,
                    code: e.code,
                    message,
                    errors: e.errors,
                }
            }
            // Do not show the contents of Cloudflare HTML pages and the like
            Err(_) => Self::Discord {
                route,
                status,
                code: None,
                message: format!("non-JSON body ({} bytes)", body.len()),
                errors: None,
            },
        }
    }
}
