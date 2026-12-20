use serde::Serialize;
use serde::de::DeserializeOwned;

use crate::Route;

/// 1 つのエンドポイント。
///
/// エンドポイントを足すときは、この trait を実装した構造体を 1 つ作るだけでよい。
/// 送信・レート制限・エラー処理 ([`crate::Rest::send`]) には手を入れない。
pub trait Request {
    /// 成功したときの戻り値。本文がない (204) エンドポイントは `()`。
    type Response: DeserializeOwned;

    fn route(&self) -> Route;

    fn body(&self) -> Result<Body, serde_json::Error> {
        Ok(Body::Empty)
    }

    fn auth(&self) -> Auth {
        Auth::Bot
    }
}

/// リクエストの本文。
#[derive(Debug, Clone)]
pub enum Body {
    Empty,
    Json(Vec<u8>),
}

impl Body {
    pub fn json<T: Serialize + ?Sized>(value: &T) -> Result<Self, serde_json::Error> {
        serde_json::to_vec(value).map(Body::Json)
    }
}

/// どの認証で送るか。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Auth {
    /// `Authorization: Bot <token>` を付ける。
    Bot,
    /// 付けない。interaction への返答や followup など、URL の interaction token で
    /// 認証されるエンドポイント用。グローバルのレート制限も受けない。
    None,
}
