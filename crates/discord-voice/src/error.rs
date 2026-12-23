//! エラー。

use discord_model::VoiceCloseCode;

/// 接続のタスクが、回復できずに終わった理由。
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum Error {
    /// Discord に閉じられ、繋ぎ直さない close code だった (蹴られた、チャンネルが消された、
    /// 通話が終わったなど)。VC に入り直すなら、メインの Gateway からやり直す。
    #[error("voice connection closed: {} ({})", .0.description(), .0.value())]
    Closed(VoiceCloseCode),
    /// 続けて何度も接続に失敗した。
    #[error("voice connection failed {attempts} times in a row")]
    Failed {
        attempts: u32,
        #[source]
        source: ConnectionError,
    },
}

/// 1 回の接続の失敗の理由。
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum ConnectionError {
    #[error("websocket error")]
    WebSocket(#[from] Box<tokio_tungstenite::tungstenite::Error>),
    #[error("timed out waiting for {0}")]
    Timeout(&'static str),
    #[error("voice gateway protocol error: {0}")]
    Protocol(String),
    #[error("udp error")]
    Udp(#[from] std::io::Error),
    #[error("ip discovery failed")]
    IpDiscovery(#[from] crate::IpDiscoveryError),
    #[error("encryption error")]
    Crypto(#[from] crate::CryptoError),
    #[error("failed to encode or decode a message")]
    Json(#[from] serde_json::Error),
    /// 接続できる前に閉じられた。
    #[error("closed by discord before the connection was ready (code {0:?})")]
    ClosedWith(Option<u16>),
}

impl From<tokio_tungstenite::tungstenite::Error> for ConnectionError {
    fn from(e: tokio_tungstenite::tungstenite::Error) -> Self {
        Self::WebSocket(Box::new(e))
    }
}
