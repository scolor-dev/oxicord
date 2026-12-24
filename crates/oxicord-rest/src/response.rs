//! How a successful response body is read.

use std::fmt;

use serde::de::DeserializeOwned;

/// A type that can be built from a successful response body ([`crate::Request::Response`]).
///
/// Every type readable as JSON (`DeserializeOwned`) implements this. An empty body (204) is
/// read as null (for `()` and `Option<T>`). Use [`RawResponse`] to receive a non-JSON body.
pub trait FromResponse: Sized {
    /// `content_type` is the response's `Content-Type` (None if absent).
    fn from_response(content_type: Option<&str>, body: Vec<u8>) -> Result<Self, serde_json::Error>;
}

impl<T: DeserializeOwned> FromResponse for T {
    fn from_response(_: Option<&str>, body: Vec<u8>) -> Result<Self, serde_json::Error> {
        let body: &[u8] = if body.is_empty() { b"null" } else { &body };
        serde_json::from_slice(body)
    }
}

/// Receives a non-JSON body (a guild widget image, CSV, etc.) as is.
#[derive(Clone, PartialEq, Eq)]
pub struct RawResponse {
    /// The response's `Content-Type` (`image/png`, etc.).
    pub content_type: Option<String>,
    /// The body itself.
    pub bytes: Vec<u8>,
}

impl FromResponse for RawResponse {
    fn from_response(content_type: Option<&str>, body: Vec<u8>) -> Result<Self, serde_json::Error> {
        Ok(Self {
            content_type: content_type.map(str::to_owned),
            bytes: body,
        })
    }
}

// The body can be large, so only its length is shown
impl fmt::Debug for RawResponse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("RawResponse")
            .field("content_type", &self.content_type)
            .field("len", &self.bytes.len())
            .finish_non_exhaustive()
    }
}
