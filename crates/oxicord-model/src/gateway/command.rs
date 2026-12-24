//! Payloads sent to the Gateway (Send Events in the official docs).
//!
//! These types exist for the sending side, but they also implement `Deserialize` so received JSON
//! (tests and recordings) can be read.

use serde::{Deserialize, Serialize};

use crate::{
    Activity, ChannelId, GatewayCapabilities, GuildId, Intents, Opcode, Status, Token, UserId,
};

/// The type of the `d` of a payload sent to the Gateway. Holds the op code to send it with.
pub trait GatewayCommand: Serialize {
    /// The op code to send it with.
    const OPCODE: Opcode;
}

/// op 1: a heartbeat. The last received sequence number (`None`, i.e. null, if none yet).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Heartbeat(pub Option<u64>);

impl GatewayCommand for Heartbeat {
    const OPCODE: Opcode = Opcode::Heartbeat;
}

/// op 2: starts a new session.
///
/// The token is a [`Token`], so it does not appear in `Debug`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Identify {
    pub token: Token,
    /// The kinds of events to receive.
    pub intents: Intents,
    pub properties: ConnectionProperties,
    /// Whether payload compression is supported (default `false`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub compress: Option<bool>,
    /// In guilds with more members than this, offline members are not sent (50-250; default 50).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub large_threshold: Option<u8>,
    /// Sharding ([shard ID, number of shards]).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub shard: Option<[u32; 2]>,
    /// The presence on connect.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub presence: Option<UpdatePresence>,
    /// Bits that select Gateway behavior (default 0).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub capabilities: Option<GatewayCapabilities>,
}

impl Identify {
    /// Creates one with only the required fields.
    #[must_use]
    pub fn new(
        token: impl Into<Token>,
        intents: Intents,
        properties: ConnectionProperties,
    ) -> Self {
        Self {
            token: token.into(),
            intents,
            properties,
            compress: None,
            large_threshold: None,
            shard: None,
            presence: None,
            capabilities: None,
        }
    }
}

impl GatewayCommand for Identify {
    const OPCODE: Opcode = Opcode::Identify;
}

/// The `properties` of Identify (info about the client).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ConnectionProperties {
    /// OS.
    pub os: String,
    /// The library name.
    pub browser: String,
    /// The library name.
    pub device: String,
}

/// op 6: resumes a dropped session.
///
/// The token is a [`Token`], so it does not appear in `Debug`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Resume {
    pub token: Token,
    /// The `session_id` from READY.
    pub session_id: String,
    /// The last received sequence number.
    pub seq: u64,
}

impl GatewayCommand for Resume {
    const OPCODE: Opcode = Opcode::Resume;
}

/// op 8: requests guild members. The results arrive via `GUILD_MEMBERS_CHUNK`.
///
/// Specify either `query` or `user_ids`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RequestGuildMembers {
    pub guild_id: GuildId,
    /// A username prefix. An empty string means everyone (requires the `GUILD_MEMBERS` intent).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub query: Option<String>,
    /// The maximum number for `query` (0 for unlimited).
    pub limit: u32,
    /// Whether presences are also wanted (requires the `GUILD_PRESENCES` intent).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub presences: Option<bool>,
    /// The users wanted (up to 100). The official docs allow a single ID too, so both are accepted when
    /// reading (an array is written).
    #[serde(
        default,
        with = "crate::serde_helpers::id_list",
        skip_serializing_if = "Option::is_none"
    )]
    pub user_ids: Option<Vec<UserId>>,
    /// A string for matching the reply (`GUILD_MEMBERS_CHUNK`) (up to 32 bytes).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub nonce: Option<String>,
}

impl GatewayCommand for RequestGuildMembers {
    const OPCODE: Opcode = Opcode::RequestGuildMembers;
}

/// op 31: requests a guild's soundboard sounds. The results arrive per guild via `SOUNDBOARD_SOUNDS`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RequestSoundboardSounds {
    pub guild_ids: Vec<GuildId>,
}

impl GatewayCommand for RequestSoundboardSounds {
    const OPCODE: Opcode = Opcode::RequestSoundboardSounds;
}

/// op 43: requests ephemeral info about guild channels. The results arrive via `CHANNEL_INFO`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RequestChannelInfo {
    pub guild_id: GuildId,
    /// The fields wanted.
    pub fields: Vec<ChannelInfoField>,
}

impl GatewayCommand for RequestChannelInfo {
    const OPCODE: Opcode = Opcode::RequestChannelInfo;
}

str_enum! {
    /// Fields that can be requested with [`RequestChannelInfo`].
    pub enum ChannelInfoField {
        /// The voice channel status.
        Status = "status",
        /// When a call started in the voice channel.
        VoiceStartTime = "voice_start_time",
    }
}

/// op 4: joins, moves between, or leaves voice channels. The results arrive via `VOICE_STATE_UPDATE` and `VOICE_SERVER_UPDATE`.
///
/// Not the same as [`EditVoiceState`](crate::EditVoiceState), which changes stage state over REST.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct GatewayVoiceStateUpdate {
    pub guild_id: GuildId,
    /// The voice channel to join. `None` (null) to leave.
    pub channel_id: Option<ChannelId>,
    /// Whether to self-mute.
    pub self_mute: bool,
    /// Whether to self-deafen.
    pub self_deaf: bool,
}

impl GatewayCommand for GatewayVoiceStateUpdate {
    const OPCODE: Opcode = Opcode::VoiceStateUpdate;
}

/// op 3: updates the status and activities (also used for the `presence` of Identify).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct UpdatePresence {
    /// When the user went AFK (Unix milliseconds). `None` (null) if not AFK.
    pub since: Option<u64>,
    pub activities: Vec<Activity>,
    pub status: Status,
    /// Whether AFK.
    pub afk: bool,
}

impl UpdatePresence {
    /// Sets only the status, with no activities.
    #[must_use]
    pub fn status(status: Status) -> Self {
        Self {
            since: None,
            activities: Vec::new(),
            status,
            afk: false,
        }
    }

    /// Adds an activity.
    #[must_use]
    pub fn activity(mut self, activity: Activity) -> Self {
        self.activities.push(activity);
        self
    }
}

impl GatewayCommand for UpdatePresence {
    const OPCODE: Opcode = Opcode::PresenceUpdate;
}
