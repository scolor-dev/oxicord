//! HTTP responses to return (in a form independent of the HTTP server's types).

use oxicord_model::InteractionResponse;

/// `application/json`.
pub const JSON: &str = "application/json";
/// `text/plain; charset=utf-8`.
pub const TEXT: &str = "text/plain; charset=utf-8";

/// Status codes to return.
mod status {
    pub(super) const OK: u16 = 200;
    pub(super) const NO_CONTENT: u16 = 204;
    pub(super) const BAD_REQUEST: u16 = 400;
    pub(super) const UNAUTHORIZED: u16 = 401;
    #[cfg(feature = "server")]
    pub(super) const NOT_FOUND: u16 = 404;
    #[cfg(feature = "server")]
    pub(super) const METHOD_NOT_ALLOWED: u16 = 405;
    #[cfg(feature = "server")]
    pub(super) const REQUEST_TIMEOUT: u16 = 408;
    #[cfg(feature = "server")]
    pub(super) const PAYLOAD_TOO_LARGE: u16 = 413;
    pub(super) const INTERNAL_SERVER_ERROR: u16 = 500;
    #[cfg(feature = "server")]
    pub(super) const SERVICE_UNAVAILABLE: u16 = 503;
}

/// An HTTP response to return. Map it onto the response type of the HTTP server in use.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Response {
    /// The status code.
    pub status: u16,
    /// `Content-Type` (`None` if there is no body).
    pub content_type: Option<&'static str>,
    /// The body (empty if none).
    pub body: Vec<u8>,
}

impl Response {
    /// A response to an interaction (200 with JSON).
    #[must_use]
    pub fn interaction(response: &InteractionResponse) -> Self {
        match serde_json::to_vec(response) {
            Ok(body) => Self {
                status: status::OK,
                content_type: Some(JSON),
                body,
            },
            // oxicord-model types never fail to serialize (Unknown also holds a JSON value)
            Err(_) => Self::internal_error(),
        }
    }

    /// A 204 with no body (acknowledging Webhook Events).
    #[must_use]
    pub const fn no_content() -> Self {
        Self {
            status: status::NO_CONTENT,
            content_type: None,
            body: Vec::new(),
        }
    }

    /// A plain-text response (errors, etc.).
    #[must_use]
    pub fn text(status: u16, text: &str) -> Self {
        Self {
            status,
            content_type: Some(TEXT),
            body: text.as_bytes().to_vec(),
        }
    }

    /// 401 (the signature could not be verified).
    #[must_use]
    pub fn unauthorized() -> Self {
        Self::text(status::UNAUTHORIZED, "invalid request signature")
    }

    /// 400 (the signature is valid, but the body could not be read).
    #[must_use]
    pub fn bad_request() -> Self {
        Self::text(status::BAD_REQUEST, "bad request")
    }

    /// 500 (the app did not answer, etc.).
    #[must_use]
    pub fn internal_error() -> Self {
        Self::text(status::INTERNAL_SERVER_ERROR, "internal server error")
    }
}

/// Responses returned only by the built-in server.
#[cfg(feature = "server")]
impl Response {
    /// 404 (not an endpoint path).
    #[must_use]
    pub(crate) fn not_found() -> Self {
        Self::text(status::NOT_FOUND, "not found")
    }

    /// 405 (not POST).
    #[must_use]
    pub(crate) fn method_not_allowed() -> Self {
        Self::text(status::METHOD_NOT_ALLOWED, "method not allowed")
    }

    /// 408 (the body was not fully read in time).
    #[must_use]
    pub(crate) fn request_timeout() -> Self {
        Self::text(status::REQUEST_TIMEOUT, "request timeout")
    }

    /// 413 (the body exceeded the limit).
    #[must_use]
    pub(crate) fn payload_too_large() -> Self {
        Self::text(status::PAYLOAD_TOO_LARGE, "payload too large")
    }

    /// 503 (the app has dropped the receiver, so it cannot be handed over).
    #[must_use]
    pub(crate) fn service_unavailable() -> Self {
        Self::text(status::SERVICE_UNAVAILABLE, "service unavailable")
    }
}
