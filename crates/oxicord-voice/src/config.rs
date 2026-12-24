//! The connection settings ([`VoiceConfig`]) and the timeouts that tests shorten.

use std::time::Duration;

use oxicord_model::{ChannelId, GuildId, UserId, VoiceSessionId, VoiceToken};

/// The information needed to connect to a VC.
///
/// Built from the bot's own `VOICE_STATE_UPDATE` (`session_id`) and `VOICE_SERVER_UPDATE`
/// (`token`, `endpoint`), which arrive after sending a Voice State Update (op 4) on the main
/// Gateway. The `session_id` and token never appear in `Debug` output ([`VoiceSessionId`],
/// [`VoiceToken`]).
#[derive(Debug, Clone)]
pub struct VoiceConfig {
    pub(crate) guild_id: GuildId,
    pub(crate) channel_id: ChannelId,
    pub(crate) user_id: UserId,
    pub(crate) session_id: VoiceSessionId,
    pub(crate) server: VoiceServer,
    pub(crate) timings: Timings,
}

impl VoiceConfig {
    /// Creates the connection settings.
    ///
    /// - `user_id`: the bot's own ID.
    /// - `session_id`: the `session_id` from the bot's own `VOICE_STATE_UPDATE`.
    /// - `server`: the `endpoint` and `token` from `VOICE_SERVER_UPDATE`.
    #[must_use]
    pub fn new(
        guild_id: GuildId,
        channel_id: ChannelId,
        user_id: UserId,
        session_id: impl Into<VoiceSessionId>,
        server: VoiceServer,
    ) -> Self {
        Self {
            guild_id,
            channel_id,
            user_id,
            session_id: session_id.into(),
            server,
            timings: Timings::default(),
        }
    }
}

/// Where to connect to the voice server (the `endpoint` and `token` of `VOICE_SERVER_UPDATE`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VoiceServer {
    /// The host (such as `xxx.discord.media:443`). May also start with `ws://` / `wss://` (for
    /// tests).
    pub endpoint: String,
    /// The token for connecting to the voice server (the `token` of `VOICE_SERVER_UPDATE`).
    pub token: VoiceToken,
}

impl VoiceServer {
    /// Creates one from the `endpoint` and `token` of `VOICE_SERVER_UPDATE`.
    #[must_use]
    pub fn new(endpoint: impl Into<String>, token: impl Into<VoiceToken>) -> Self {
        Self {
            endpoint: endpoint.into(),
            token: token.into(),
        }
    }

    /// The Voice Gateway URL (`wss://{endpoint}/?v=8`).
    pub(crate) fn url(&self) -> String {
        let endpoint = self.endpoint.trim_end_matches('/');
        let base = if endpoint.contains("://") {
            endpoint.to_owned()
        } else {
            format!("wss://{endpoint}")
        };
        format!("{base}/?v={}", oxicord_model::VOICE_GATEWAY_VERSION)
    }
}

/// Timeouts and similar settings, grouped so tests can shorten them.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Timings {
    /// How long to wait for the TCP / TLS / WebSocket handshake.
    pub connect_timeout: Duration,
    /// How long to wait for a single send, to give up on a connection stuck because the peer is
    /// not reading.
    pub send_timeout: Duration,
    /// How long to wait for Hello after connecting.
    pub hello_timeout: Duration,
    /// How long to wait for Session Description after Identify (or for Resumed after Resume).
    pub ready_timeout: Duration,
    /// The unit of the reconnect delay (multiplied by 1, 2, 4, ...).
    pub backoff_unit: Duration,
    /// The maximum reconnect delay.
    pub backoff_max: Duration,
    /// The reconnect delay is reset only when a connection that lasted this long since Session
    /// Description / Resumed drops, so that connections closed right after connecting are not
    /// retried over and over without waiting.
    pub stable_after: Duration,
    /// How many consecutive failures are allowed. Beyond that, it gives up and ends.
    pub max_failures: u32,
}

impl Default for Timings {
    fn default() -> Self {
        Self {
            connect_timeout: Duration::from_secs(10),
            send_timeout: Duration::from_secs(10),
            hello_timeout: Duration::from_secs(10),
            ready_timeout: Duration::from_secs(15),
            backoff_unit: Duration::from_secs(1),
            backoff_max: Duration::from_secs(30),
            stable_after: Duration::from_secs(30),
            max_failures: 5,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_url_and_hides_token() {
        let s = VoiceServer::new("abc.discord.media:443", "secret-token");
        assert_eq!(s.url(), "wss://abc.discord.media:443/?v=8");
        assert_eq!(
            VoiceServer::new("ws://127.0.0.1:5/", "t").url(),
            "ws://127.0.0.1:5/?v=8"
        );
        let c = VoiceConfig::new(
            GuildId::new(1),
            ChannelId::new(2),
            UserId::new(3),
            "secret-session",
            s,
        );
        let debug = format!("{c:?}");
        assert!(debug.contains("VoiceToken(<redacted>)"), "{debug}");
        assert!(debug.contains("VoiceSessionId(<redacted>)"), "{debug}");
        assert!(!debug.contains("secret-token"));
        assert!(!debug.contains("secret-session"));
    }
}
