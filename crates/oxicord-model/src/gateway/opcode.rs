//! op コード・close code・Intents。
//!
//! 値は公式ドキュメント (developers/topics/opcodes-and-status-codes.mdx の Gateway Opcodes /
//! Gateway Close Event Codes と、developers/events/gateway.mdx の List of Intents) から。

int_enum! {
    /// Gateway の op コード (ペイロードの `op`)。
    pub enum Opcode: u8 {
        /// 受信: イベント (`t` が名前、`d` が中身)。
        Dispatch = 0,
        /// 送受信: ハートビート。受け取ったらすぐ送り返す。
        Heartbeat = 1,
        /// 送信: 新しいセッションを始める。
        Identify = 2,
        /// 送信: プレゼンスを変える。
        PresenceUpdate = 3,
        /// 送信: VC への参加・移動・退出。
        VoiceStateUpdate = 4,
        /// 送信: 切れたセッションを再開する。
        Resume = 6,
        /// 受信: 繋ぎ直して Resume してほしい。
        Reconnect = 7,
        /// 送信: サーバーのメンバーを要求する。
        RequestGuildMembers = 8,
        /// 受信: セッションが無効になった (`d` は Resume できるか)。
        InvalidSession = 9,
        /// 受信: 接続した直後に届く。ハートビートの間隔を持つ。
        Hello = 10,
        /// 受信: ハートビートを受け取った。
        HeartbeatAck = 11,
        /// 送信: サーバーのサウンドボードの音を要求する。
        RequestSoundboardSounds = 31,
        /// 送信: チャンネルの一時的な情報 (ボイスチャンネルのステータスなど) を要求する。
        RequestChannelInfo = 43,
    }
}

int_enum! {
    /// Gateway が接続を閉じたときの close code。
    pub enum CloseCode: u16 {
        /// 原因が分からない。
        UnknownError = 4000,
        /// 知らない op コードか、op コードに合わない中身を送った。
        UnknownOpcode = 4001,
        /// 読めないペイロードを送った (4096 バイトを超えたときも)。
        DecodeError = 4002,
        /// Identify の前に送った、またはセッションが無効になった。
        NotAuthenticated = 4003,
        /// トークンが正しくない。
        AuthenticationFailed = 4004,
        /// Identify を 2 回送った。
        AlreadyAuthenticated = 4005,
        /// Resume の `seq` が正しくない。新しいセッションを始める。
        InvalidSeq = 4007,
        /// 送るのが速すぎる。
        RateLimited = 4008,
        /// セッションが切れた。新しいセッションを始める。
        SessionTimedOut = 4009,
        /// Identify のシャードが正しくない。
        InvalidShard = 4010,
        /// サーバーが多すぎる。シャーディングが要る。
        ShardingRequired = 4011,
        /// Gateway のバージョンが正しくない。
        InvalidApiVersion = 4012,
        /// Intents の値が正しくない。
        InvalidIntents = 4013,
        /// 許されていない Intent (Developer Portal で有効にしていない特権 Intent など)。
        DisallowedIntents = 4014,
    }
}

impl CloseCode {
    /// 繋ぎ直してよいか (公式ドキュメントの Reconnect の列)。
    ///
    /// 知らない値 (1006 などの WebSocket の close code を含む) は `true` にする。
    /// 4007 と 4009 は繋ぎ直せるが、Resume ではなく新しいセッションを始める。
    #[must_use]
    pub const fn can_reconnect(self) -> bool {
        !matches!(
            self,
            Self::AuthenticationFailed
                | Self::InvalidShard
                | Self::ShardingRequired
                | Self::InvalidApiVersion
                | Self::InvalidIntents
                | Self::DisallowedIntents
        )
    }

    /// 短い説明 (英語。エラーメッセージ用)。
    #[must_use]
    pub const fn description(self) -> &'static str {
        match self {
            Self::UnknownError => "unknown error",
            Self::UnknownOpcode => "unknown opcode",
            Self::DecodeError => "decode error",
            Self::NotAuthenticated => "not authenticated",
            Self::AuthenticationFailed => "authentication failed (the token is invalid)",
            Self::AlreadyAuthenticated => "already authenticated",
            Self::InvalidSeq => "invalid seq",
            Self::RateLimited => "rate limited",
            Self::SessionTimedOut => "session timed out",
            Self::InvalidShard => "invalid shard",
            Self::ShardingRequired => "sharding required",
            Self::InvalidApiVersion => "invalid API version",
            Self::InvalidIntents => "invalid intents",
            Self::DisallowedIntents => {
                "disallowed intents (enable the privileged intents in the Developer Portal)"
            }
            Self::Unknown(_) => "connection closed",
        }
    }
}

flags! {
    /// Gateway Intents: どの種類のイベントを受け取るか (Identify の `intents`)。
    pub struct Intents: u64 {
        const GUILDS = 1 << 0;
        /// 特権 Intent (Developer Portal で有効にする必要がある)。
        const GUILD_MEMBERS = 1 << 1;
        const GUILD_MODERATION = 1 << 2;
        const GUILD_EXPRESSIONS = 1 << 3;
        const GUILD_INTEGRATIONS = 1 << 4;
        const GUILD_WEBHOOKS = 1 << 5;
        const GUILD_INVITES = 1 << 6;
        const GUILD_VOICE_STATES = 1 << 7;
        /// 特権 Intent。
        const GUILD_PRESENCES = 1 << 8;
        const GUILD_MESSAGES = 1 << 9;
        const GUILD_MESSAGE_REACTIONS = 1 << 10;
        const GUILD_MESSAGE_TYPING = 1 << 11;
        const DIRECT_MESSAGES = 1 << 12;
        const DIRECT_MESSAGE_REACTIONS = 1 << 13;
        const DIRECT_MESSAGE_TYPING = 1 << 14;
        /// 特権 Intent。メンション以外のメッセージの本文を読むのに必要。
        const MESSAGE_CONTENT = 1 << 15;
        const GUILD_SCHEDULED_EVENTS = 1 << 16;
        const AUTO_MODERATION_CONFIGURATION = 1 << 20;
        const AUTO_MODERATION_EXECUTION = 1 << 21;
        const GUILD_MESSAGE_POLLS = 1 << 24;
        const DIRECT_MESSAGE_POLLS = 1 << 25;
    }
}

impl Intents {
    /// 特権 Intent (Developer Portal で有効にしないと 4014 で切られる)。
    pub const PRIVILEGED: Self = Self::from_bits(
        Self::GUILD_MEMBERS.bits() | Self::GUILD_PRESENCES.bits() | Self::MESSAGE_CONTENT.bits(),
    );

    /// 含まれている特権 Intent。
    #[must_use]
    pub const fn privileged(self) -> Self {
        Self::from_bits(self.bits() & Self::PRIVILEGED.bits())
    }
}

flags! {
    /// Gateway のふるまいを選ぶビット (Identify の `capabilities`)。
    ///
    /// 公式ドキュメントでは、いまは選べるものがない。
    pub struct GatewayCapabilities: u64 {}
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn combines_intents() {
        let i = Intents::GUILDS | Intents::GUILD_VOICE_STATES;
        assert_eq!(i.bits(), 129);
        assert!(i.contains(Intents::GUILDS));
        assert!(!i.contains(Intents::MESSAGE_CONTENT));
        assert_eq!(i.privileged(), Intents::empty());
        assert_eq!(
            (i | Intents::MESSAGE_CONTENT).privileged(),
            Intents::MESSAGE_CONTENT
        );
        assert_eq!(serde_json::to_string(&i).unwrap(), "129");
    }

    #[test]
    fn lists_intent_names_in_debug() {
        let i = Intents::GUILDS | Intents::MESSAGE_CONTENT | Intents::from_bits(1 << 40);
        assert_eq!(format!("{i:?}"), "{GUILDS, MESSAGE_CONTENT, 0x10000000000}");
    }

    #[test]
    fn tells_whether_close_codes_allow_reconnect() {
        assert!(CloseCode::from(4000).can_reconnect());
        assert!(CloseCode::from(4009).can_reconnect());
        assert!(!CloseCode::from(4004).can_reconnect());
        assert!(!CloseCode::from(4014).can_reconnect());
        assert!(CloseCode::from(1006).can_reconnect());
        assert_eq!(CloseCode::from(1006), CloseCode::Unknown(1006));
    }
}
