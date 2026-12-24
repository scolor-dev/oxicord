//! The error the Gateway task returns to the outside ([`Error`]) and the errors that occur within a single connection.

use std::fmt;

use crate::close_code;

/// The error the Gateway task returns: an unrecoverable disconnect (an invalid token, a disallowed Intent, etc.).
///
/// Other failures (transport disconnects, timeouts, etc.) are recovered from internally by reconnecting;
/// they are only logged and never surfaced. The token is never included.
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

    /// Returns the close code Discord closed with (4004, etc.).
    #[must_use]
    pub fn close_code(&self) -> u16 {
        self.code
    }

    /// Returns the reason Discord attached to the close frame.
    #[must_use]
    pub fn reason(&self) -> &str {
        &self.reason
    }

    /// Returns the number of the shard that was closed, or `None` for a connection without a shard.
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

/// An error within a single connection. Everything except [`ConnectionError::Fatal`] leads to a reconnect.
///
/// The display shows only this layer's description; the underlying error is reachable via `source()`.
#[derive(Debug, thiserror::Error)]
pub(crate) enum ConnectionError {
    /// An unrecoverable disconnect. Ends the task.
    #[error(transparent)]
    Fatal(#[from] Error),

    /// Reading from or writing to the WebSocket failed.
    #[error("WebSocket error")]
    WebSocket(#[from] tokio_tungstenite::tungstenite::Error),

    /// The received JSON could not be read (only while waiting for Hello; the receive loop drops it and continues).
    #[error("invalid payload")]
    Json(#[from] serde_json::Error),

    /// The outgoing payload could not be encoded in the chosen format (JSON / ETF).
    #[error("failed to encode payload")]
    Encode(#[from] crate::codec::EncodeError),

    /// What was received could not be read (cannot be decompressed, Hello cannot be read, etc.). Leads to a reconnect.
    /// Every decompression failure (including failing to create the decompression state) goes through here.
    #[error("failed to decode")]
    Decode(#[from] crate::codec::DecodeError),

    /// Discord sent something that does not follow the protocol.
    #[error("protocol error: {0}")]
    Protocol(&'static str),

    /// Connecting, sending, or waiting for Hello did not finish within the set time.
    #[error("timed out {0}")]
    Timeout(&'static str),
}
