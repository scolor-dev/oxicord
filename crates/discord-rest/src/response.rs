//! 成功したときの本文の読み方。

use std::fmt;

use serde::de::DeserializeOwned;

/// 成功したときの本文から作れる型 ([`crate::Request::Response`])。
///
/// JSON で読める型 (`DeserializeOwned`) はすべてこれになる。本文がない (204) ときは
/// null として読む (`()` や `Option<T>` のため)。JSON でない本文は [`RawResponse`] で受け取る。
pub trait FromResponse: Sized {
    /// `content_type` はレスポンスの `Content-Type` (なければ None)。
    fn from_response(content_type: Option<&str>, body: Vec<u8>) -> Result<Self, serde_json::Error>;
}

impl<T: DeserializeOwned> FromResponse for T {
    fn from_response(_: Option<&str>, body: Vec<u8>) -> Result<Self, serde_json::Error> {
        let body: &[u8] = if body.is_empty() { b"null" } else { &body };
        serde_json::from_slice(body)
    }
}

/// JSON でない本文 (サーバーのウィジェットの画像、CSV など) をそのまま受け取る。
#[derive(Clone, PartialEq, Eq)]
pub struct RawResponse {
    /// レスポンスの `Content-Type` (`image/png` など)。
    pub content_type: Option<String>,
    /// 本文そのもの。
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

// 本文は大きいことがあるので、長さだけを出す。
impl fmt::Debug for RawResponse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("RawResponse")
            .field("content_type", &self.content_type)
            .field("len", &self.bytes.len())
            .finish_non_exhaustive()
    }
}
