//! 返す HTTP の応答 (HTTP サーバーの型に依らない形)。

use discord_model::InteractionResponse;

/// `application/json`。
pub const JSON: &str = "application/json";
/// `text/plain; charset=utf-8`。
pub const TEXT: &str = "text/plain; charset=utf-8";

/// 返すステータスコード。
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

/// 返す HTTP の応答。使う HTTP サーバーの応答の型に写して返す。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Response {
    /// ステータスコード。
    pub status: u16,
    /// `Content-Type` (本文がなければ `None`)。
    pub content_type: Option<&'static str>,
    /// 本文 (なければ空)。
    pub body: Vec<u8>,
}

impl Response {
    /// interaction への応答 (200 と JSON)。
    #[must_use]
    pub fn interaction(response: &InteractionResponse) -> Self {
        match serde_json::to_vec(response) {
            Ok(body) => Self {
                status: status::OK,
                content_type: Some(JSON),
                body,
            },
            // discord-model の型は書き出しに失敗しない (Unknown の中身も JSON の値)
            Err(_) => Self::internal_error(),
        }
    }

    /// 本文のない 204 (Webhook Events の受け取り)。
    #[must_use]
    pub const fn no_content() -> Self {
        Self {
            status: status::NO_CONTENT,
            content_type: None,
            body: Vec::new(),
        }
    }

    /// 文字だけの応答 (エラーなど)。
    #[must_use]
    pub fn text(status: u16, text: &str) -> Self {
        Self {
            status,
            content_type: Some(TEXT),
            body: text.as_bytes().to_vec(),
        }
    }

    /// 401 (署名を確かめられなかった)。
    #[must_use]
    pub fn unauthorized() -> Self {
        Self::text(status::UNAUTHORIZED, "invalid request signature")
    }

    /// 400 (署名は正しいが、本文を読めなかった)。
    #[must_use]
    pub fn bad_request() -> Self {
        Self::text(status::BAD_REQUEST, "bad request")
    }

    /// 500 (app が答えなかった、など)。
    #[must_use]
    pub fn internal_error() -> Self {
        Self::text(status::INTERNAL_SERVER_ERROR, "internal server error")
    }
}

/// 組みこみのサーバーだけが返す応答。
#[cfg(feature = "server")]
impl Response {
    /// 404 (受け口のパスでない)。
    #[must_use]
    pub(crate) fn not_found() -> Self {
        Self::text(status::NOT_FOUND, "not found")
    }

    /// 405 (POST でない)。
    #[must_use]
    pub(crate) fn method_not_allowed() -> Self {
        Self::text(status::METHOD_NOT_ALLOWED, "method not allowed")
    }

    /// 408 (本文を読み終えるのが間に合わなかった)。
    #[must_use]
    pub(crate) fn request_timeout() -> Self {
        Self::text(status::REQUEST_TIMEOUT, "request timeout")
    }

    /// 413 (本文が上限を超えた)。
    #[must_use]
    pub(crate) fn payload_too_large() -> Self {
        Self::text(status::PAYLOAD_TOO_LARGE, "payload too large")
    }

    /// 503 (app が受け口を drop していて、渡せない)。
    #[must_use]
    pub(crate) fn service_unavailable() -> Self {
        Self::text(status::SERVICE_UNAVAILABLE, "service unavailable")
    }
}
