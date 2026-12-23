//! 返す HTTP の応答 (HTTP サーバーの型に依らない形)。

use discord_model::InteractionResponse;

/// `application/json`。
pub const JSON: &str = "application/json";
/// `text/plain; charset=utf-8`。
pub const TEXT: &str = "text/plain; charset=utf-8";

/// 返す HTTP の応答。使う HTTP サーバーの応答の型に写して返す。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Response {
    /// ステータスコード。
    pub status: u16,
    /// `Content-Type` (本文がなければ None)。
    pub content_type: Option<&'static str>,
    pub body: Vec<u8>,
}

impl Response {
    /// interaction への応答 (200 と JSON)。
    #[must_use]
    pub fn interaction(response: &InteractionResponse) -> Self {
        match serde_json::to_vec(response) {
            Ok(body) => Self {
                status: 200,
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
            status: 204,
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
        Self::text(401, "invalid request signature")
    }

    /// 400 (署名は正しいが、本文を読めなかった)。
    #[must_use]
    pub fn bad_request() -> Self {
        Self::text(400, "bad request")
    }

    /// 500 (app が答えなかった、など)。
    #[must_use]
    pub fn internal_error() -> Self {
        Self::text(500, "internal server error")
    }
}
