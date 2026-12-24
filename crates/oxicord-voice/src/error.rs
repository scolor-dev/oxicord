//! Errors of the connection task and the reasons a single connection attempt failed.
//!
//! Each `Display` describes only its own layer; the underlying errors are reached through
//! `source()`.

use oxicord_model::VoiceCloseCode;

/// Why the connection task ended without recovering.
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum Error {
    /// Discord closed the connection with a close code that is not reconnected (kicked, channel
    /// deleted, call ended, etc.). To rejoin the VC, start over from the main Gateway.
    #[error("voice connection closed with code {} ({})", .0.value(), .0.description())]
    Closed(VoiceCloseCode),
    /// Connecting failed many times in a row.
    #[error("voice connection failed {attempts} times in a row")]
    Failed {
        /// How many times in a row it failed.
        attempts: u32,
        /// Why the last attempt failed.
        #[source]
        source: ConnectionError,
    },
}

/// Why a single connection attempt failed.
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum ConnectionError {
    /// Connecting to, sending on or receiving from the WebSocket failed.
    ///
    /// This goes out inside [`Error::Failed`], so the large error is boxed to keep `Error` small.
    #[error("websocket error")]
    WebSocket(#[from] Box<tokio_tungstenite::tungstenite::Error>),
    /// A timeout passed. The value says what was being done (such as `"connecting"`).
    #[error("timed out {0}")]
    Timeout(&'static str),
    /// The Voice Gateway sent something that does not follow the protocol.
    #[error("voice gateway protocol error: {0}")]
    Protocol(&'static str),
    /// A UDP socket operation failed.
    #[error("UDP error")]
    Udp(#[from] std::io::Error),
    /// IP Discovery failed.
    #[error("IP Discovery failed")]
    IpDiscovery(#[from] crate::IpDiscoveryError),
    /// Setting up transport encryption failed (such as an unsupported mode).
    #[error("encryption error")]
    Crypto(#[from] crate::CryptoError),
    /// A JSON message could not be encoded or decoded.
    #[error("failed to encode or decode a JSON message")]
    Json(#[from] serde_json::Error),
    /// Closed before the connection was ready (with the close code, if any).
    #[error("closed by Discord before the connection was ready{}", code_suffix(*.0))]
    ClosedWith(Option<u16>),
}

impl From<tokio_tungstenite::tungstenite::Error> for ConnectionError {
    fn from(e: tokio_tungstenite::tungstenite::Error) -> Self {
        Self::WebSocket(Box::new(e))
    }
}

/// The close code appended to the `ClosedWith` display (nothing if there is none).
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
