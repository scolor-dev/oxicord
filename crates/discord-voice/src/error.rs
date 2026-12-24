//! エラー。

use discord_model::VoiceCloseCode;

/// 接続のタスクが、回復できずに終わった理由。
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum Error {
    /// Discord に閉じられ、繋ぎ直さない close code だった (蹴られた、チャンネルが消された、
    /// 通話が終わったなど)。VC に入り直すなら、メインの Gateway からやり直す。
    #[error("voice connection closed with code {} ({})", .0.value(), .0.description())]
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
    /// 待ち時間を過ぎた。中身は何をしていたか (`"connecting"` など)。
    #[error("timed out {0}")]
    Timeout(&'static str),
    #[error("voice gateway protocol error: {0}")]
    Protocol(&'static str),
    /// UDP のソケットの操作に失敗した。
    #[error("UDP error")]
    Udp(#[from] std::io::Error),
    /// IP Discovery に失敗した。
    #[error("IP Discovery failed")]
    IpDiscovery(#[from] crate::IpDiscoveryError),
    #[error("encryption error")]
    Crypto(#[from] crate::CryptoError),
    /// JSON のメッセージを作れなかった・読めなかった。
    #[error("failed to encode or decode a JSON message")]
    Json(#[from] serde_json::Error),
    /// 接続できる前に閉じられた (close code があれば、その値)。
    #[error("closed by Discord before the connection was ready{}", code_suffix(*.0))]
    ClosedWith(Option<u16>),
}

impl From<tokio_tungstenite::tungstenite::Error> for ConnectionError {
    fn from(e: tokio_tungstenite::tungstenite::Error) -> Self {
        Self::WebSocket(Box::new(e))
    }
}

/// `ClosedWith` の表示に付ける close code (なければ何も付けない)。
fn code_suffix(code: Option<u16>) -> String {
    code.map(|c| format!(" (code {c})")).unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shows_the_close_code_without_option_wrapping() {
        assert_eq!(
            ConnectionError::ClosedWith(Some(4006)).to_string(),
            "closed by Discord before the connection was ready (code 4006)"
        );
        assert_eq!(
            ConnectionError::ClosedWith(None).to_string(),
            "closed by Discord before the connection was ready"
        );
    }

    #[test]
    fn shows_the_code_before_the_description() {
        let e = Error::Closed(VoiceCloseCode::Disconnected);
        assert_eq!(
            e.to_string(),
            format!(
                "voice connection closed with code 4014 ({})",
                VoiceCloseCode::Disconnected.description()
            )
        );
    }
}
