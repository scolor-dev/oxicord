//! oxicord-rest のエラー ([`Error`])。

use std::time::Duration;

use reqwest::StatusCode;
use serde::Deserialize;

/// oxicord-rest のエラー。
///
/// どのエラーにも URL やトークンは含めない (`route` は ID を含まない形)。
///
/// 表示 (Display) には自分の層の説明だけを書き、原因のエラーは `source()` で
/// たどれるようにする (原因まで出すときは、ログ側で連鎖をたどる)。
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum Error {
    /// Discord がエラーを返した。
    #[error("{route}: Discord returned {status}{}: {message}", code.map(|c| format!(" (code {c})")).unwrap_or_default())]
    Discord {
        route: &'static str,
        status: StatusCode,
        /// Discord のエラーコード (例: 50013 = 権限不足)。JSON でなければ None。
        code: Option<u64>,
        message: String,
        /// 入力の検証エラーの詳細 (どのフィールドが悪いか)。
        errors: Option<serde_json::Value>,
    },

    /// 429 が続き、決めた回数の再試行で通らなかった。
    #[error("{route}: still rate limited after retries (retry after {retry_after:?})")]
    RateLimited {
        route: &'static str,
        retry_after: Duration,
    },

    /// 401 / 403 / 429 が多すぎるので、IP ごと遮断される前に自分で止めている。
    #[error("too many invalid requests; refusing to send until {resets_in:?} from now")]
    InvalidRequestLimit { resets_in: Duration },

    /// 通信のエラー (接続できない、タイムアウトなど)。
    #[error("{route}: HTTP request failed")]
    Http {
        route: &'static str,
        #[source]
        source: reqwest::Error,
    },

    /// 本文を JSON にできなかった。
    #[error("{route}: failed to encode body")]
    Encode {
        route: &'static str,
        #[source]
        source: serde_json::Error,
    },

    /// ヘッダに入れられない文字を含んでいた (改行を含むアクセストークンなど)。
    #[error("{route}: the value of the {name} header contains invalid characters")]
    InvalidHeader {
        route: &'static str,
        name: &'static str,
    },

    /// bot のトークンを持たない [`crate::Rest`] ([`crate::Rest::without_token`]) で、
    /// bot のトークンが要るエンドポイントを送ろうとした (送っていない)。
    #[error("{route}: this client has no bot token")]
    MissingToken { route: &'static str },

    /// 成功したが、返ってきた本文を期待した型にできなかった。
    #[error("{route}: failed to decode response")]
    Decode {
        route: &'static str,
        #[source]
        source: serde_json::Error,
    },
}

impl Error {
    /// Discord のエラーコード。
    #[must_use]
    pub fn code(&self) -> Option<u64> {
        match self {
            Self::Discord { code, .. } => *code,
            _ => None,
        }
    }

    /// Discord が返した HTTP のステータス ([`Error::Discord`] のときだけ)。
    #[must_use]
    pub fn status(&self) -> Option<StatusCode> {
        match self {
            Self::Discord { status, .. } => Some(*status),
            _ => None,
        }
    }

    /// トークンが Discord に拒否された (401)。
    #[must_use]
    pub fn is_unauthorized(&self) -> bool {
        self.status() == Some(StatusCode::UNAUTHORIZED)
    }

    pub(crate) fn http(route: &'static str, source: reqwest::Error) -> Self {
        // reqwest のエラーは URL を含み、URL には interaction token が入ることがある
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
            /// `OAuth2` のトークンの URL は RFC 6749 の形 (`error`, `error_description`) で返す。
            #[serde(default)]
            error: Option<String>,
            #[serde(default)]
            error_description: Option<String>,
        }

        match serde_json::from_slice::<DiscordError>(body) {
            Ok(e) => {
                // OAuth2 の形なら `invalid_grant: Invalid "code" in request.` のようにする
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
            // Cloudflare の HTML などは中身を出さない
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
