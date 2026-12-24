//! Gateway の接続設定 ([`GatewayConfig`]) と、中で使う待ち時間。

use std::fmt;
use std::time::Duration;

use discord_model::{Intents, Token, UpdatePresence};

use crate::codec::Encoding;
use crate::compression::Compression;
use crate::shard::{IdentifyLimiter, ShardId};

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
    pub(crate) encoding: Encoding,
    pub(crate) shard: Option<ShardId>,
    pub(crate) identify_limiter: Option<IdentifyLimiter>,
    pub(crate) timings: Timings,
}

impl GatewayConfig {
    /// トークンと Intents から作る。ほかの項目は既定の値 (既定の URL、プレゼンスなし、
    /// 圧縮しない、JSON、シャーディングしない)。
    ///
    /// トークンは `Bot ` が付いていてもいなくてもよい。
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

    /// ペイロードの形 (`encoding`)。既定は JSON ([`Encoding::Json`])。
    ///
    /// 通信の圧縮 ([`compression`](Self::compression)) とも、シャードとも一緒に使える。
    /// ペイロードの圧縮 (Identify の `compress`) には対応しない。
    #[must_use]
    pub fn encoding(mut self, encoding: Encoding) -> Self {
        self.encoding = encoding;
        self
    }

    /// この接続のシャード (Identify の `shard`)。既定はシャーディングしない (`[0, 1]` と同じ)。
    ///
    /// 数が 1 のとき (`[0, 1]`) は、付けないのと同じなので Identify に入れない。
    /// 複数のシャードをまとめて動かすなら [`ShardGroup`](crate::ShardGroup) を使う。
    #[must_use]
    pub fn shard(mut self, shard: ShardId) -> Self {
        self.shard = Some(shard);
        self
    }

    /// Identify の間隔を調整するもの。同じ bot の接続どうしで同じものを共有する。
    ///
    /// 既定では接続ごとに 1 つ作る (`max_concurrency` 1、5 秒に 1 回)。
    /// [`ShardGroup`](crate::ShardGroup) は、渡されなければすべてのシャードで共有するものを作る。
    #[must_use]
    pub fn identify_limiter(mut self, limiter: IdentifyLimiter) -> Self {
        self.identify_limiter = Some(limiter);
        self
    }

    /// Identify で送る Intents ([`new`](Self::new) で渡したもの)。
    #[must_use]
    pub fn intents(&self) -> Intents {
        self.intents
    }
}

// 中の待ち時間 (`timings`。テストで縮めるためのもの) は見せないので手書きする。
// トークンは `Token` の Debug が伏せる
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

/// 待ち時間の設定。テストで縮めるためにまとめてある。
#[derive(Debug, Clone, Copy)]
pub(crate) struct Timings {
    /// TCP / TLS / WebSocket のハンドシェイクを待つ時間。
    pub connect_timeout: Duration,
    /// 1 回の送信を待つ時間。相手が受け取らず詰まった接続を見切るため。
    pub send_timeout: Duration,
    /// 接続してから Hello を待つ時間。
    pub hello_timeout: Duration,
    /// Identify どうしの最小間隔 (Discord の上限は、同じ鍵のシャードで 5 秒に 1 回)。
    /// [`IdentifyLimiter`] を渡されたときは、そちらの間隔を使う。
    pub identify_interval: Duration,
    /// op 9 (Invalid Session) のあと待つ時間の範囲 (Discord の推奨は 1〜5 秒)。
    pub invalid_session_delay: (Duration, Duration),
    /// 再接続の待ち時間の単位 (1, 2, 4, ... 倍)。
    pub backoff_unit: Duration,
    /// 再接続の待ち時間の上限。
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
