use crate::close_code;

/// Gateway タスクが返すエラー: 回復できない切断 (トークン不正、許可されていない Intent など)。
///
/// それ以外の失敗 (通信の切断、タイムアウトなど) は中で繋ぎ直して回復を試み、
/// ログに出すだけで外には出さない。トークンは含めない。
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("gateway closed with code {code} ({}): {reason}", close_code::describe(*code))]
pub struct Error {
    code: u16,
    reason: String,
}

impl Error {
    pub(crate) fn fatal(code: u16, reason: String) -> Self {
        Self { code, reason }
    }

    /// Discord が閉じたときの close code (4004 など)。
    pub fn close_code(&self) -> u16 {
        self.code
    }

    /// Discord が close frame に付けた理由。
    pub fn reason(&self) -> &str {
        &self.reason
    }
}

/// 1 回の接続の中で起きたエラー。[`ConnectionError::Fatal`] 以外は繋ぎ直す。
#[derive(Debug, thiserror::Error)]
pub(crate) enum ConnectionError {
    /// 回復できない切断。タスクを終える。
    #[error(transparent)]
    Fatal(#[from] Error),

    #[error("websocket error: {0}")]
    WebSocket(#[from] tokio_tungstenite::tungstenite::Error),

    #[error("invalid payload: {0}")]
    Json(#[from] serde_json::Error),

    #[error("protocol error: {0}")]
    Protocol(&'static str),

    /// 接続・送信・Hello 待ちが決まった時間内に終わらなかった。
    #[error("timed out {0}")]
    Timeout(&'static str),
}
