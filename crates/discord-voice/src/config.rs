//! 接続の設定 ([`VoiceConfig`]) と、テストで縮める待ち時間。

use std::fmt;
use std::time::Duration;

use discord_model::{ChannelId, GuildId, Token, UserId};

/// VC に接続するための情報。
///
/// メインの Gateway で Voice State Update (op 4) を送ったあとに届く、自分の
/// `VOICE_STATE_UPDATE` (`session_id`) と `VOICE_SERVER_UPDATE` (`token`, `endpoint`) から作る。
#[derive(Clone)]
pub struct VoiceConfig {
    pub(crate) guild_id: GuildId,
    pub(crate) channel_id: ChannelId,
    pub(crate) user_id: UserId,
    pub(crate) session_id: String,
    pub(crate) server: VoiceServer,
    pub(crate) timings: Timings,
}

// トークン (`server` の中) と `session_id` をログに出さないよう Debug を手書きする
impl fmt::Debug for VoiceConfig {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("VoiceConfig")
            .field("guild_id", &self.guild_id)
            .field("channel_id", &self.channel_id)
            .field("user_id", &self.user_id)
            .field("server", &self.server)
            .finish_non_exhaustive()
    }
}

impl VoiceConfig {
    /// 接続の設定を作る。
    ///
    /// - `user_id`: 自分 (bot) の ID。
    /// - `session_id`: 自分の `VOICE_STATE_UPDATE` の `session_id`。
    /// - `server`: `VOICE_SERVER_UPDATE` の `endpoint` と `token`。
    #[must_use]
    pub fn new(
        guild_id: GuildId,
        channel_id: ChannelId,
        user_id: UserId,
        session_id: impl Into<String>,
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

/// 音声サーバーの接続先 (`VOICE_SERVER_UPDATE` の `endpoint` と `token`)。
#[derive(Clone, PartialEq, Eq)]
pub struct VoiceServer {
    /// ホスト (`xxx.discord.media:443` など)。`ws://` / `wss://` から書いてもよい (テスト用)。
    pub endpoint: String,
    /// 音声サーバーに接続するためのトークン (`VOICE_SERVER_UPDATE` の `token`)。
    pub token: Token,
}

// トークンをログに出さないよう Debug を手書きする
impl fmt::Debug for VoiceServer {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("VoiceServer")
            .field("endpoint", &self.endpoint)
            .finish_non_exhaustive()
    }
}

impl VoiceServer {
    /// `VOICE_SERVER_UPDATE` の `endpoint` と `token` から作る。
    #[must_use]
    pub fn new(endpoint: impl Into<String>, token: impl Into<Token>) -> Self {
        Self {
            endpoint: endpoint.into(),
            token: token.into(),
        }
    }

    /// Voice Gateway の URL (`wss://{endpoint}/?v=8`)。
    pub(crate) fn url(&self) -> String {
        let endpoint = self.endpoint.trim_end_matches('/');
        let base = if endpoint.contains("://") {
            endpoint.to_owned()
        } else {
            format!("wss://{endpoint}")
        };
        format!("{base}/?v={}", discord_model::VOICE_GATEWAY_VERSION)
    }
}

/// 待ち時間などの設定。テストで縮めるためにまとめてある。
#[derive(Debug, Clone, Copy)]
pub(crate) struct Timings {
    /// TCP / TLS / WebSocket のハンドシェイクを待つ時間。
    pub connect_timeout: Duration,
    /// 1 回の送信を待つ時間。相手が受け取らず詰まった接続を見切るため。
    pub send_timeout: Duration,
    /// 接続してから Hello を待つ時間。
    pub hello_timeout: Duration,
    /// Identify してから Session Description (または Resume してから Resumed) を待つ時間。
    pub ready_timeout: Duration,
    /// 再接続の待ち時間の単位 (1, 2, 4, ... 倍)。
    pub backoff_unit: Duration,
    /// 再接続の待ち時間の上限。
    pub backoff_max: Duration,
    /// Session Description / Resumed からこれだけ続いた接続が切れたときだけ、
    /// 再接続の待ち時間を戻す。繋がってすぐ切られるのを繰り返すときに、待たずに
    /// 繋ぎ続けないため。
    pub stable_after: Duration,
    /// 続けて失敗してよい回数。超えたら諦めて終了する。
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
            "sess",
            s,
        );
        let debug = format!("{c:?}");
        assert!(!debug.contains("secret-token"));
        assert!(!debug.contains("sess"));
    }
}
