use std::fmt;
use std::time::Duration;

use discord_model::{Intents, Token, UpdatePresence};

use crate::compression::Compression;

/// 最初に接続する URL。`GET /gateway/bot` の結果を使うのが正式だが、これで繋がる。
pub const DEFAULT_URL: &str = "wss://gateway.discord.gg";

/// Gateway の接続設定。
#[derive(Clone)]
pub struct GatewayConfig {
    pub(crate) token: Token,
    pub(crate) intents: Intents,
    pub(crate) url: String,
    pub(crate) presence: Option<UpdatePresence>,
    pub(crate) compression: Compression,
    pub(crate) timings: Timings,
}

impl GatewayConfig {
    pub fn new(token: impl Into<Token>, intents: Intents) -> Self {
        Self {
            token: token.into(),
            intents,
            url: DEFAULT_URL.to_owned(),
            presence: None,
            compression: Compression::None,
            timings: Timings::default(),
        }
    }

    /// 最初に接続する URL (`GET /gateway/bot` の `url`)。クエリは付けない。
    #[must_use]
    pub fn url(mut self, url: impl Into<String>) -> Self {
        self.url = url.into();
        self
    }

    /// 接続したときのプレゼンス (ステータスやアクティビティ)。
    #[must_use]
    pub fn presence(mut self, presence: UpdatePresence) -> Self {
        self.presence = Some(presence);
        self
    }

    /// 通信の圧縮 (transport compression)。既定は圧縮しない ([`Compression::None`])。
    #[must_use]
    pub fn compression(mut self, compression: Compression) -> Self {
        self.compression = compression;
        self
    }

    #[must_use]
    pub fn intents(&self) -> Intents {
        self.intents
    }
}

// トークンをログに出さないよう Debug を手書きする
impl fmt::Debug for GatewayConfig {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("GatewayConfig")
            .field("token", &self.token)
            .field("intents", &self.intents)
            .field("url", &self.url)
            .field("presence", &self.presence)
            .field("compression", &self.compression)
            .finish_non_exhaustive()
    }
}

/// 待ち時間の設定。テストで縮めるためにまとめてある。
#[derive(Debug, Clone, Copy)]
pub(crate) struct Timings {
    /// TCP / TLS / WebSocket のハンドシェイクを待つ時間。
    pub connect_timeout: Duration,
    /// 1 回の送信を待つ時間。相手が受け取らず詰まった接続を見切るため。
    pub send_timeout: Duration,
    /// 接続してから Hello を待つ時間。
    pub hello_timeout: Duration,
    /// Identify どうしの最小間隔 (Discord の上限は 5 秒に 1 回)。
    pub identify_interval: Duration,
    /// op 9 (Invalid Session) のあと待つ時間の範囲 (Discord の推奨は 1〜5 秒)。
    pub invalid_session_delay: (Duration, Duration),
    /// 再接続の待ち時間の単位 (1, 2, 4, ... 倍)。
    pub backoff_unit: Duration,
    pub backoff_max: Duration,
    /// Ready / Resumed からこれだけ続いた接続が切れたときだけ、再接続の待ち時間を戻す。
    /// 繋がってすぐ切られるのを繰り返すときに、待たずに繋ぎ続けないため。
    pub stable_after: Duration,
}

impl Default for Timings {
    fn default() -> Self {
        Self {
            connect_timeout: Duration::from_secs(30),
            send_timeout: Duration::from_secs(10),
            hello_timeout: Duration::from_secs(20),
            identify_interval: Duration::from_secs(5),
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
