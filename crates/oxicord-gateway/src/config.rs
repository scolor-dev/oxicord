//! Gateway connection settings ([`GatewayConfig`]) and the timeouts used internally.

use std::fmt;
use std::time::Duration;

use oxicord_model::{Intents, Token, UpdatePresence};

use crate::codec::Encoding;
use crate::compression::Compression;
use crate::shard::{IdentifyLimiter, ShardId};

/// The URL to connect to first. Using the result of `GET /gateway/bot` is the proper way, but this connects.
pub const DEFAULT_URL: &str = "wss://gateway.discord.gg";

/// Gateway connection settings.
#[derive(Clone)]
pub struct GatewayConfig {
    pub(crate) token: Token,
    pub(crate) intents: Intents,
    pub(crate) url: String,
    pub(crate) presence: Option<UpdatePresence>,
    pub(crate) compression: Compression,
    pub(crate) encoding: Encoding,
    pub(crate) shard: Option<ShardId>,
    pub(crate) identify_limiter: Option<IdentifyLimiter>,
    pub(crate) timings: Timings,
}

impl GatewayConfig {
    /// Creates settings from a token and Intents. Other fields take their defaults (the default URL, no presence,
    /// no compression, JSON, no sharding).
    ///
    /// The token may or may not have the `Bot ` prefix.
    #[must_use]
    pub fn new(token: impl Into<Token>, intents: Intents) -> Self {
        Self {
            token: token.into(),
            intents,
            url: DEFAULT_URL.to_owned(),
            presence: None,
            compression: Compression::None,
            encoding: Encoding::Json,
            shard: None,
            identify_limiter: None,
            timings: Timings::default(),
        }
    }

    /// Sets the URL to connect to first (`url` from `GET /gateway/bot`). Do not include a query.
    #[must_use]
    pub fn url(mut self, url: impl Into<String>) -> Self {
        self.url = url.into();
        self
    }

    /// Sets the presence on connect (status and activities).
    #[must_use]
    pub fn presence(mut self, presence: UpdatePresence) -> Self {
        self.presence = Some(presence);
        self
    }

    /// Sets the transport compression. The default is no compression ([`Compression::None`]).
    #[must_use]
    pub fn compression(mut self, compression: Compression) -> Self {
        self.compression = compression;
        self
    }

    /// Sets the payload format (`encoding`). The default is JSON ([`Encoding::Json`]).
    ///
    /// Works with both transport compression ([`compression`](Self::compression)) and shards.
    /// Payload compression (`compress` in Identify) is not supported.
    #[must_use]
    pub fn encoding(mut self, encoding: Encoding) -> Self {
        self.encoding = encoding;
        self
    }

    /// Sets this connection's shard (`shard` in Identify). The default is no sharding (equivalent to `[0, 1]`).
    ///
    /// With a count of 1 (`[0, 1]`), it is the same as omitting it, so it is not included in Identify.
    /// To run multiple shards together, use [`ShardGroup`](crate::ShardGroup).
    #[must_use]
    pub fn shard(mut self, shard: ShardId) -> Self {
        self.shard = Some(shard);
        self
    }

    /// Sets the limiter that paces Identify. Connections of the same bot share the same one.
    ///
    /// By default, one is created per connection (`max_concurrency` 1, once per 5 seconds).
    /// If none is given, [`ShardGroup`](crate::ShardGroup) creates one shared by all shards.
    #[must_use]
    pub fn identify_limiter(mut self, limiter: IdentifyLimiter) -> Self {
        self.identify_limiter = Some(limiter);
        self
    }

    /// Returns the Intents sent in Identify (the ones passed to [`new`](Self::new)).
    #[must_use]
    pub fn intents(&self) -> Intents {
        self.intents
    }
}

// The internal timeouts (`timings`, for shortening in tests) are not shown, so this is written by hand.
// The token is redacted by `Token`'s Debug
impl fmt::Debug for GatewayConfig {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("GatewayConfig")
            .field("token", &self.token)
            .field("intents", &self.intents)
            .field("url", &self.url)
            .field("presence", &self.presence)
            .field("compression", &self.compression)
            .field("encoding", &self.encoding)
            .field("shard", &self.shard)
            .field("identify_limiter", &self.identify_limiter)
            .finish_non_exhaustive()
    }
}

/// Timeout settings. Grouped so tests can shorten them.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Timings {
    /// How long to wait for the TCP / TLS / WebSocket handshake.
    pub connect_timeout: Duration,
    /// How long to wait for a single send, to give up on a connection where the peer stopped receiving.
    pub send_timeout: Duration,
    /// How long to wait for Hello after connecting.
    pub hello_timeout: Duration,
    /// The minimum interval between Identifies (Discord's limit is once per 5 seconds for shards with the same key).
    /// When an [`IdentifyLimiter`] is given, its interval is used instead.
    pub identify_interval: Duration,
    /// The range of the delay after op 9 (Invalid Session) (Discord recommends 1 to 5 seconds).
    pub invalid_session_delay: (Duration, Duration),
    /// The unit of the reconnection delay (multiplied by 1, 2, 4, ...).
    pub backoff_unit: Duration,
    /// The maximum reconnection delay.
    pub backoff_max: Duration,
    /// The reconnection delay is reset only when a connection that lasted this long after Ready / Resumed drops.
    /// This avoids reconnecting without waiting when connections keep getting closed right after connecting.
    pub stable_after: Duration,
}

impl Default for Timings {
    fn default() -> Self {
        Self {
            connect_timeout: Duration::from_secs(30),
            send_timeout: Duration::from_secs(10),
            hello_timeout: Duration::from_secs(20),
            identify_interval: crate::shard::IDENTIFY_INTERVAL,
            invalid_session_delay: (Duration::from_secs(1), Duration::from_secs(5)),
            backoff_unit: Duration::from_secs(1),
            backoff_max: Duration::from_secs(60),
            stable_after: Duration::from_secs(30),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn debug_hides_token() {
        let c = GatewayConfig::new("Bot secret-token", Intents::GUILDS);
        assert_eq!(c.token.expose(), "secret-token");
        assert!(!format!("{c:?}").contains("secret-token"));
    }
}
