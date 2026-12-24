//! Op codes, close codes, and intents.
//!
//! Values are from the official docs (Gateway Opcodes / Gateway Close Event Codes in
//! developers/topics/opcodes-and-status-codes.mdx, and List of Intents in developers/events/gateway.mdx).

int_enum! {
    /// A Gateway op code (the `op` of a payload).
    pub enum Opcode: u8 {
        /// Receive: an event (`t` is the name, `d` the contents).
        Dispatch = 0,
        /// Send/receive: a heartbeat. When received, send one back immediately.
        Heartbeat = 1,
        /// Send: starts a new session.
        Identify = 2,
        /// Send: updates the presence.
        PresenceUpdate = 3,
        /// Send: joins, moves between, or leaves voice channels.
        VoiceStateUpdate = 4,
        /// Send: resumes a dropped session.
        Resume = 6,
        /// Receive: asks the client to reconnect and resume.
        Reconnect = 7,
        /// Send: requests guild members.
        RequestGuildMembers = 8,
        /// Receive: the session was invalidated (`d` is whether it can be resumed).
        InvalidSession = 9,
        /// Receive: arrives right after connecting. Holds the heartbeat interval.
        Hello = 10,
        /// Receive: the heartbeat was received.
        HeartbeatAck = 11,
        /// Send: requests a guild's soundboard sounds.
        RequestSoundboardSounds = 31,
        /// Send: requests ephemeral channel info (such as voice channel statuses).
        RequestChannelInfo = 43,
    }
}

int_enum! {
    /// A close code sent when the Gateway closes the connection.
    pub enum CloseCode: u16 {
        /// The cause is unknown.
        UnknownError = 4000,
        /// Sent an unknown op code, or contents that do not match the op code.
        UnknownOpcode = 4001,
        /// Sent an unreadable payload (also when it exceeds 4096 bytes).
        DecodeError = 4002,
        /// Sent before Identify, or the session was invalidated.
        NotAuthenticated = 4003,
        /// The token is invalid.
        AuthenticationFailed = 4004,
        /// Sent Identify twice.
        AlreadyAuthenticated = 4005,
        /// The Resume `seq` is invalid. Start a new session.
        InvalidSeq = 4007,
        /// Sending too fast.
        RateLimited = 4008,
        /// The session timed out. Start a new session.
        SessionTimedOut = 4009,
        /// The Identify shard is invalid.
        InvalidShard = 4010,
        /// Too many guilds. Sharding is required.
        ShardingRequired = 4011,
        /// The Gateway version is invalid.
        InvalidApiVersion = 4012,
        /// The intents value is invalid.
        InvalidIntents = 4013,
        /// A disallowed intent (such as a privileged intent not enabled in the Developer Portal).
        DisallowedIntents = 4014,
    }
}

impl CloseCode {
    /// Whether reconnecting is allowed (the Reconnect column in the official docs).
    ///
    /// Unknown values (including WebSocket close codes such as 1006) return `true`.
    /// 4007 and 4009 allow reconnecting, but start a new session instead of resuming.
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

    /// A short description (in English; for error messages).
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
    /// Gateway intents: which kinds of events to receive (the `intents` of Identify).
    pub struct Intents: u64 {
        const GUILDS = 1 << 0;
        /// A privileged intent (must be enabled in the Developer Portal).
        const GUILD_MEMBERS = 1 << 1;
        const GUILD_MODERATION = 1 << 2;
        const GUILD_EXPRESSIONS = 1 << 3;
        const GUILD_INTEGRATIONS = 1 << 4;
        const GUILD_WEBHOOKS = 1 << 5;
        const GUILD_INVITES = 1 << 6;
        const GUILD_VOICE_STATES = 1 << 7;
        /// A privileged intent.
        const GUILD_PRESENCES = 1 << 8;
        const GUILD_MESSAGES = 1 << 9;
        const GUILD_MESSAGE_REACTIONS = 1 << 10;
        const GUILD_MESSAGE_TYPING = 1 << 11;
        const DIRECT_MESSAGES = 1 << 12;
        const DIRECT_MESSAGE_REACTIONS = 1 << 13;
        const DIRECT_MESSAGE_TYPING = 1 << 14;
        /// A privileged intent. Required to read the content of messages other than mentions.
        const MESSAGE_CONTENT = 1 << 15;
        const GUILD_SCHEDULED_EVENTS = 1 << 16;
        const AUTO_MODERATION_CONFIGURATION = 1 << 20;
        const AUTO_MODERATION_EXECUTION = 1 << 21;
        const GUILD_MESSAGE_POLLS = 1 << 24;
        const DIRECT_MESSAGE_POLLS = 1 << 25;
    }
}

impl Intents {
    /// The privileged intents (the connection is closed with 4014 unless they are enabled in the Developer Portal).
    pub const PRIVILEGED: Self = Self::from_bits(
        Self::GUILD_MEMBERS.bits() | Self::GUILD_PRESENCES.bits() | Self::MESSAGE_CONTENT.bits(),
    );

    /// Returns the privileged intents included.
    #[must_use]
    pub const fn privileged(self) -> Self {
        Self::from_bits(self.bits() & Self::PRIVILEGED.bits())
    }
}

flags! {
    /// Bits that select Gateway behavior (the `capabilities` of Identify).
    ///
    /// The official docs currently list nothing to select.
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
