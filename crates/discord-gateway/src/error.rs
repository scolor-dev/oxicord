use crate::close_code;

/// discord-gateway のエラー。
///
/// タスクの外に出てくるのは [`Error::Fatal`] だけ。それ以外は再接続で回復を試み、
/// ログに出すだけで終わる。どのエラーにもトークンは含めない。
#[derive(Debug, thiserror::Error)]
pub enum Error {
    /// 回復できない切断 (トークン不正、許可されていない Intent など)。
    #[error("gateway closed with code {code} ({}): {reason}", close_code::describe(*code))]
    Fatal { code: u16, reason: String },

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

impl Error {
    /// [`Error::Fatal`] の close code。
    pub fn close_code(&self) -> Option<u16> {
        match self {
            Error::Fatal { code, .. } => Some(*code),
            _ => None,
        }
    }
}
