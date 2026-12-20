use std::fmt;
use std::ops::{BitOr, BitOrAssign};
use std::time::Duration;

use discord_model::Token;

use crate::command::UpdatePresence;

/// 最初に接続する URL。`GET /gateway/bot` の結果を使うのが正式だが、これで繋がる。
pub const DEFAULT_URL: &str = "wss://gateway.discord.gg";

/// Gateway の接続設定。
#[derive(Clone)]
pub struct GatewayConfig {
    pub(crate) token: Token,
    pub(crate) intents: Intents,
    pub(crate) url: String,
    pub(crate) presence: Option<UpdatePresence>,
    pub(crate) timings: Timings,
}

impl GatewayConfig {
    pub fn new(token: impl Into<Token>, intents: Intents) -> Self {
        Self {
            token: token.into(),
            intents,
            url: DEFAULT_URL.to_owned(),
            presence: None,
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

/// Gateway Intents: どの種類のイベントを受け取るか。
///
/// <https://discord.com/developers/docs/events/gateway#gateway-intents>
#[derive(Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct Intents(pub u64);

impl Intents {
    pub const GUILDS: Self = Self(1 << 0);
    /// 特権 Intent (Developer Portal で有効にする必要がある)。
    pub const GUILD_MEMBERS: Self = Self(1 << 1);
    pub const GUILD_MODERATION: Self = Self(1 << 2);
    pub const GUILD_EXPRESSIONS: Self = Self(1 << 3);
    pub const GUILD_INTEGRATIONS: Self = Self(1 << 4);
    pub const GUILD_WEBHOOKS: Self = Self(1 << 5);
    pub const GUILD_INVITES: Self = Self(1 << 6);
    pub const GUILD_VOICE_STATES: Self = Self(1 << 7);
    /// 特権 Intent。
    pub const GUILD_PRESENCES: Self = Self(1 << 8);
    pub const GUILD_MESSAGES: Self = Self(1 << 9);
    pub const GUILD_MESSAGE_REACTIONS: Self = Self(1 << 10);
    pub const GUILD_MESSAGE_TYPING: Self = Self(1 << 11);
    pub const DIRECT_MESSAGES: Self = Self(1 << 12);
    pub const DIRECT_MESSAGE_REACTIONS: Self = Self(1 << 13);
    pub const DIRECT_MESSAGE_TYPING: Self = Self(1 << 14);
    /// 特権 Intent。メンション以外のメッセージの本文を読むのに必要。
    pub const MESSAGE_CONTENT: Self = Self(1 << 15);
    pub const GUILD_SCHEDULED_EVENTS: Self = Self(1 << 16);
    pub const AUTO_MODERATION_CONFIGURATION: Self = Self(1 << 20);
    pub const AUTO_MODERATION_EXECUTION: Self = Self(1 << 21);
    pub const GUILD_MESSAGE_POLLS: Self = Self(1 << 24);
    pub const DIRECT_MESSAGE_POLLS: Self = Self(1 << 25);

    /// 特権 Intent (Developer Portal で有効にしないと 4014 で切られる)。
    pub const PRIVILEGED: Self =
        Self(Self::GUILD_MEMBERS.0 | Self::GUILD_PRESENCES.0 | Self::MESSAGE_CONTENT.0);

    const NAMES: [(Self, &'static str); 21] = [
        (Self::GUILDS, "GUILDS"),
        (Self::GUILD_MEMBERS, "GUILD_MEMBERS"),
        (Self::GUILD_MODERATION, "GUILD_MODERATION"),
        (Self::GUILD_EXPRESSIONS, "GUILD_EXPRESSIONS"),
        (Self::GUILD_INTEGRATIONS, "GUILD_INTEGRATIONS"),
        (Self::GUILD_WEBHOOKS, "GUILD_WEBHOOKS"),
        (Self::GUILD_INVITES, "GUILD_INVITES"),
        (Self::GUILD_VOICE_STATES, "GUILD_VOICE_STATES"),
        (Self::GUILD_PRESENCES, "GUILD_PRESENCES"),
        (Self::GUILD_MESSAGES, "GUILD_MESSAGES"),
        (Self::GUILD_MESSAGE_REACTIONS, "GUILD_MESSAGE_REACTIONS"),
        (Self::GUILD_MESSAGE_TYPING, "GUILD_MESSAGE_TYPING"),
        (Self::DIRECT_MESSAGES, "DIRECT_MESSAGES"),
        (Self::DIRECT_MESSAGE_REACTIONS, "DIRECT_MESSAGE_REACTIONS"),
        (Self::DIRECT_MESSAGE_TYPING, "DIRECT_MESSAGE_TYPING"),
        (Self::MESSAGE_CONTENT, "MESSAGE_CONTENT"),
        (Self::GUILD_SCHEDULED_EVENTS, "GUILD_SCHEDULED_EVENTS"),
        (
            Self::AUTO_MODERATION_CONFIGURATION,
            "AUTO_MODERATION_CONFIGURATION",
        ),
        (Self::AUTO_MODERATION_EXECUTION, "AUTO_MODERATION_EXECUTION"),
        (Self::GUILD_MESSAGE_POLLS, "GUILD_MESSAGE_POLLS"),
        (Self::DIRECT_MESSAGE_POLLS, "DIRECT_MESSAGE_POLLS"),
    ];

    #[must_use]
    pub const fn empty() -> Self {
        Self(0)
    }

    #[must_use]
    pub const fn contains(self, other: Self) -> bool {
        self.0 & other.0 == other.0
    }

    /// 含まれている特権 Intent。
    #[must_use]
    pub const fn privileged(self) -> Self {
        Self(self.0 & Self::PRIVILEGED.0)
    }
}

impl fmt::Debug for Intents {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut set = f.debug_set();
        let mut rest = self.0;
        for (flag, name) in Self::NAMES {
            if self.contains(flag) {
                set.entry(&format_args!("{name}"));
                rest &= !flag.0;
            }
        }
        if rest != 0 {
            set.entry(&format_args!("{rest:#x}"));
        }
        set.finish()
    }
}

impl BitOr for Intents {
    type Output = Self;

    fn bitor(self, rhs: Self) -> Self {
        Self(self.0 | rhs.0)
    }
}

impl BitOrAssign for Intents {
    fn bitor_assign(&mut self, rhs: Self) {
        self.0 |= rhs.0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn combines_intents() {
        let i = Intents::GUILDS | Intents::GUILD_VOICE_STATES;
        assert_eq!(i.0, 129);
        assert!(i.contains(Intents::GUILDS));
        assert!(!i.contains(Intents::MESSAGE_CONTENT));
        assert_eq!(i.privileged(), Intents::empty());
        assert_eq!(
            (i | Intents::MESSAGE_CONTENT).privileged(),
            Intents::MESSAGE_CONTENT
        );
    }

    #[test]
    fn debug_lists_names() {
        let i = Intents::GUILDS | Intents::MESSAGE_CONTENT | Intents(1 << 40);
        assert_eq!(format!("{i:?}"), "{GUILDS, MESSAGE_CONTENT, 0x10000000000}");
    }

    #[test]
    fn debug_hides_token() {
        let c = GatewayConfig::new("Bot secret-token", Intents::GUILDS);
        assert_eq!(c.token.expose(), "secret-token");
        assert!(!format!("{c:?}").contains("secret-token"));
    }
}
