//! Gateway タスクが外に返すエラー ([`Error`]) と、1 回の接続の中で起きるエラー。

use std::fmt;

use crate::close_code;

/// Gateway タスクが返すエラー: 回復できない切断 (トークン不正、許可されていない Intent など)。
///
/// それ以外の失敗 (通信の切断、タイムアウトなど) は中で繋ぎ直して回復を試み、
/// ログに出すだけで外には出さない。トークンは含めない。
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct Error {
    code: u16,
    reason: String,
    shard: Option<u32>,
}

impl Error {
    pub(crate) fn fatal(code: u16, reason: String) -> Self {
        Self {
            code,
            reason,
            shard: None,
        }
    }

    pub(crate) fn with_shard(mut self, shard: Option<u32>) -> Self {
        self.shard = shard;
        self
    }

    /// Discord が閉じたときの close code (4004 など)。
    #[must_use]
    pub fn close_code(&self) -> u16 {
        self.code
    }

    /// Discord が close frame に付けた理由。
    #[must_use]
    pub fn reason(&self) -> &str {
        &self.reason
    }

    /// 閉じられたシャードの番号。シャードを指定していない接続なら `None`。
    #[must_use]
    pub fn shard(&self) -> Option<u32> {
        self.shard
    }
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if let Some(shard) = self.shard {
            write!(f, "shard {shard}: ")?;
        }
        write!(
            f,
            "gateway closed with code {} ({}): {}",
            self.code,
            close_code::describe(self.code),
            self.reason
        )
    }
}

impl std::error::Error for Error {}

/// 1 回の接続の中で起きたエラー。[`ConnectionError::Fatal`] 以外は繋ぎ直す。
///
/// 表示には自分の層の説明だけを書き、原因のエラーは `source()` でたどる。
#[derive(Debug, thiserror::Error)]
pub(crate) enum ConnectionError {
    /// 回復できない切断。タスクを終える。
    #[error(transparent)]
    Fatal(#[from] Error),

    /// WebSocket の読み書きに失敗した。
    #[error("WebSocket error")]
    WebSocket(#[from] tokio_tungstenite::tungstenite::Error),

    /// 受け取った JSON を読めなかった (Hello を待つ間だけ。受信ループでは捨てて続ける)。
    #[error("invalid payload")]
    Json(#[from] serde_json::Error),

    /// 送るペイロードを、選んだ形 (JSON / ETF) にできなかった。
    #[error("failed to encode payload")]
    Encode(#[from] crate::codec::EncodeError),

    /// 受け取ったものを読めなかった (展開できない、Hello を読めないなど)。繋ぎ直す。
    /// 展開の失敗 (展開の状態を作れなかったときも含む) は、すべてここを通る。
    #[error("failed to decode")]
    Decode(#[from] crate::codec::DecodeError),

    /// Discord が手順どおりでないものを送ってきた。
    #[error("protocol error: {0}")]
    Protocol(&'static str),

    /// 接続・送信・Hello 待ちが決まった時間内に終わらなかった。
    #[error("timed out {0}")]
    Timeout(&'static str),
}
