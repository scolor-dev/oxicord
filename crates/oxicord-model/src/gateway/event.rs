//! Dispatch (op 0) contents not covered by REST types.
//!
//! Events whose contents are a REST type itself (such as the [`Channel`] of `CHANNEL_CREATE`)
//! use that type. See [`DispatchEvent`](crate::DispatchEvent) for which event uses which type.

use serde::de::{self, Deserializer};
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::{
    Application, ApplicationId, Channel, ChannelId, Emoji, Guild, GuildId, IntegrationId,
    InviteTargetType, Member, MessageId, Nullable, PartialEmoji, Presence, ReactionType, Role,
    RoleId, ScheduledEventId, SoundboardSound, SoundboardSoundId, Sticker, ThreadMember, Timestamp,
    User, UserId, VoiceToken,
};

/// A guild whose contents have not arrived yet (or that is unavailable due to an outage).
///
/// Arrives in the `guilds` of `READY`, in `GUILD_DELETE`, and in `GUILD_CREATE` during an outage.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct UnavailableGuild {
    pub id: GuildId,
    /// Whether it is unavailable due to an outage. If `false` (or absent) in `GUILD_DELETE`, the bot left or was removed.
    #[serde(default)]
    pub unavailable: bool,
}

/// The contents of `GUILD_CREATE`.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(untagged)]
#[non_exhaustive]
pub enum GuildCreate {
    /// An available guild (also includes the fields only in `GUILD_CREATE`, such as `members`).
    Available(Box<Guild>),
    /// A guild unavailable due to an outage (`unavailable` is `true`, with no contents).
    Unavailable(UnavailableGuild),
}

impl<'de> Deserialize<'de> for GuildCreate {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = Value::deserialize(deserializer)?;
        let unavailable = value.get("unavailable").and_then(Value::as_bool) == Some(true);
        if unavailable && value.get("name").is_none() {
            serde_json::from_value(value)
                .map(Self::Unavailable)
                .map_err(de::Error::custom)
        } else {
            serde_json::from_value(value)
                .map(Self::Available)
                .map_err(de::Error::custom)
        }
    }
}

/// `CHANNEL_INFO` (the reply to op 43 Request Channel Info).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChannelInfo {
    pub guild_id: GuildId,
    /// Info per channel (only the requested fields are included).
    pub channels: Vec<VoiceChannelInfo>,
}

/// Ephemeral info about a voice channel (its status and when a call started).
///
/// Arrives as an element of the `channels` of `CHANNEL_INFO` (no `guild_id`), in `VOICE_CHANNEL_STATUS_UPDATE`
/// (no `voice_start_time`), and in `VOICE_CHANNEL_START_TIME_UPDATE` (no `status`).
/// Distinguishes "the field is absent (unknown)" from "null (none)".
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct VoiceChannelInfo {
    /// The channel.
    pub id: ChannelId,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub guild_id: Option<GuildId>,
    /// The voice channel status. Null if not set.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub status: Nullable<String>,
    /// When the call started (Unix seconds). Null if there is no call.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub voice_start_time: Nullable<u64>,
}

/// `THREAD_LIST_SYNC`. The active threads in a channel, sent when the bot gains access to it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ThreadListSync {
    pub guild_id: GuildId,
    /// The parent channels whose threads were synced (includes channels without threads).
    /// `None` means the whole guild was synced.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub channel_ids: Option<Vec<ChannelId>>,
    /// The visible active threads.
    pub threads: Vec<Channel>,
    /// The bot's own member info for the threads in `threads` it has joined.
    pub members: Vec<ThreadMember>,
}

/// `THREAD_MEMBERS_UPDATE`. Users were added to or removed from a thread.
///
/// Without the `GUILD_MEMBERS` intent, it arrives only when the bot itself is added or removed.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ThreadMembersUpdate {
    /// The thread.
    pub id: ChannelId,
    pub guild_id: GuildId,
    /// The approximate member count of the thread (stops counting at 50).
    pub member_count: u32,
    /// The users added (also includes `member` and `presence`).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub added_members: Vec<ThreadMember>,
    /// The users removed.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub removed_member_ids: Vec<UserId>,
}

/// `CHANNEL_PINS_UPDATE`. A message was pinned or unpinned (not sent when a pinned message
/// is deleted).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChannelPinsUpdate {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub guild_id: Option<GuildId>,
    pub channel_id: ChannelId,
    /// When a message was last pinned.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_pin_timestamp: Option<Timestamp>,
}

/// A pair of a guild and a user (`GUILD_BAN_ADD`, `GUILD_BAN_REMOVE`, `GUILD_MEMBER_REMOVE`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GuildUser {
    pub guild_id: GuildId,
    /// The user who was banned, unbanned, or left.
    pub user: User,
}

/// `GUILD_EMOJIS_UPDATE`. The guild's emojis (all of them).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GuildEmojisUpdate {
    pub guild_id: GuildId,
    pub emojis: Vec<Emoji>,
}

/// `GUILD_STICKERS_UPDATE`. The guild's stickers (all of them).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GuildStickersUpdate {
    pub guild_id: GuildId,
    pub stickers: Vec<Sticker>,
}

/// `GUILD_INTEGRATIONS_UPDATE`. The guild's integrations changed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct GuildIntegrationsUpdate {
    pub guild_id: GuildId,
}

/// `GUILD_MEMBERS_CHUNK` (the reply to op 8 Request Guild Members).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GuildMembersChunk {
    pub guild_id: GuildId,
    pub members: Vec<Member>,
    /// Which reply this is (0 to `chunk_count` - 1).
    pub chunk_index: u32,
    /// The number of replies.
    pub chunk_count: u32,
    /// The requested `user_ids` that were not found.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub not_found: Vec<UserId>,
    /// The members' presences, when requested with `presences: true`.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub presences: Vec<Presence>,
    /// The `nonce` attached to the request.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub nonce: Option<String>,
}

/// A pair of a guild and a role (`GUILD_ROLE_CREATE`, `GUILD_ROLE_UPDATE`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GuildRole {
    pub guild_id: GuildId,
    pub role: Role,
}

/// `GUILD_ROLE_DELETE`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct GuildRoleDelete {
    pub guild_id: GuildId,
    pub role_id: RoleId,
}

/// A user marked or unmarked interest in an event (`GUILD_SCHEDULED_EVENT_USER_ADD`,
/// `GUILD_SCHEDULED_EVENT_USER_REMOVE`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct GuildScheduledEventUser {
    pub guild_scheduled_event_id: ScheduledEventId,
    pub user_id: UserId,
    pub guild_id: GuildId,
}

/// `GUILD_SOUNDBOARD_SOUND_DELETE`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct GuildSoundboardSoundDelete {
    pub sound_id: SoundboardSoundId,
    pub guild_id: GuildId,
}

/// A guild's soundboard sounds (`GUILD_SOUNDBOARD_SOUNDS_UPDATE`, and `SOUNDBOARD_SOUNDS`, the reply to
/// op 31 Request Soundboard Sounds).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct GuildSoundboardSounds {
    pub soundboard_sounds: Vec<SoundboardSound>,
    pub guild_id: GuildId,
}

/// `INTEGRATION_DELETE`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct IntegrationDelete {
    pub id: IntegrationId,
    pub guild_id: GuildId,
    /// For a bot or `OAuth2` app integration, that app.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub application_id: Option<ApplicationId>,
}

/// `INVITE_CREATE`.
///
/// It has a different shape from the REST [`Invite`](crate::Invite) (`channel_id` instead of `channel`, no `type`),
/// so it is a separate type.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct InviteCreate {
    pub channel_id: ChannelId,
    /// The invite code.
    pub code: String,
    /// When it was created.
    pub created_at: Timestamp,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub guild_id: Option<GuildId>,
    /// The creator.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub inviter: Option<User>,
    /// How long it is valid, in seconds (0 for no expiry).
    pub max_age: u32,
    /// How many times it can be used (0 for unlimited).
    pub max_uses: u32,
    /// For a voice channel invite, the kind of target it opens.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub target_type: Option<InviteTargetType>,
    /// The user whose stream is shown (for `STREAM`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub target_user: Option<User>,
    /// The app to open (for `EMBEDDED_APPLICATION`; partial).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub target_application: Option<Application>,
    /// Whether it grants temporary membership (members are kicked on disconnect unless given a role).
    pub temporary: bool,
    /// How many times it has been used (always 0).
    pub uses: u32,
    /// When it expires (`None` if it does not expire).
    pub expires_at: Option<Timestamp>,
    /// The roles given to users who accept the invite.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub role_ids: Vec<RoleId>,
}

/// `INVITE_DELETE`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct InviteDelete {
    pub channel_id: ChannelId,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub guild_id: Option<GuildId>,
    /// The invite code.
    pub code: String,
}

/// `MESSAGE_DELETE`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct MessageDelete {
    pub id: MessageId,
    pub channel_id: ChannelId,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub guild_id: Option<GuildId>,
}

/// `MESSAGE_DELETE_BULK`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MessageDeleteBulk {
    pub ids: Vec<MessageId>,
    pub channel_id: ChannelId,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub guild_id: Option<GuildId>,
}

/// A reaction was added or removed (`MESSAGE_REACTION_ADD`, `MESSAGE_REACTION_REMOVE`).
///
/// `member`, `message_author_id`, and `burst_colors` are only in `MESSAGE_REACTION_ADD`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MessageReaction {
    pub user_id: UserId,
    pub channel_id: ChannelId,
    pub message_id: MessageId,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub guild_id: Option<GuildId>,
    /// The user who reacted (in a guild).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub member: Option<Member>,
    /// The emoji (only `id`, `name`, and `animated`).
    pub emoji: PartialEmoji,
    /// The author of the message that was reacted to.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message_author_id: Option<UserId>,
    /// Whether it is a super reaction.
    #[serde(default)]
    pub burst: bool,
    /// Super reaction colors (`#rrggbb`).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub burst_colors: Vec<String>,
    /// The type of reaction.
    #[serde(rename = "type")]
    pub kind: ReactionType,
}

/// `MESSAGE_REACTION_REMOVE_ALL`. All reactions were removed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct MessageReactionRemoveAll {
    pub channel_id: ChannelId,
    pub message_id: MessageId,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub guild_id: Option<GuildId>,
}

/// `MESSAGE_REACTION_REMOVE_EMOJI`. All reactions with one emoji were removed.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MessageReactionRemoveEmoji {
    pub channel_id: ChannelId,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub guild_id: Option<GuildId>,
    pub message_id: MessageId,
    /// The removed emoji (only `id`, `name`, and `animated`).
    pub emoji: PartialEmoji,
}

/// A vote was added or removed (`MESSAGE_POLL_VOTE_ADD`, `MESSAGE_POLL_VOTE_REMOVE`).
/// For polls that allow multiple answers, one arrives per answer.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct MessagePollVote {
    pub user_id: UserId,
    pub channel_id: ChannelId,
    pub message_id: MessageId,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub guild_id: Option<GuildId>,
    /// The answer ID.
    pub answer_id: u32,
}

/// `TYPING_START`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TypingStart {
    pub channel_id: ChannelId,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub guild_id: Option<GuildId>,
    pub user_id: UserId,
    /// When typing started (Unix seconds).
    pub timestamp: u64,
    /// The user who is typing (in a guild).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub member: Option<Member>,
}

/// `VOICE_CHANNEL_EFFECT_SEND`. Someone sent an emoji reaction or a soundboard sound in the voice
/// channel the bot is in.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct VoiceChannelEffectSend {
    pub channel_id: ChannelId,
    pub guild_id: GuildId,
    /// The sender.
    pub user_id: UserId,
    /// The emoji (for emoji reactions and soundboard sounds).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub emoji: Option<PartialEmoji>,
    /// The emoji animation type (for emoji reactions and soundboard sounds).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub animation_type: Option<VoiceChannelEffectAnimationType>,
    /// The emoji animation ID (for emoji reactions and soundboard sounds).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub animation_id: Option<u64>,
    /// The soundboard sound (for soundboard sounds; a small number for default sounds).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sound_id: Option<SoundboardSoundId>,
    /// The soundboard volume (0-1; for soundboard sounds).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sound_volume: Option<f64>,
}

int_enum! {
    /// The type of an emoji animation sent in a voice channel.
    pub enum VoiceChannelEffectAnimationType: u8 {
        /// A fancy animation sent by Nitro users (`PREMIUM`).
        Premium = 0,
        /// A regular animation (`BASIC`).
        Basic = 1,
    }
}

/// `VOICE_SERVER_UPDATE`. Arrives when joining a voice channel and when the voice server changes.
///
/// `token` is a secret used for the voice connection, so it is redacted in `Debug` ([`VoiceToken`]).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct VoiceServerUpdate {
    /// The token used for the voice connection.
    pub token: VoiceToken,
    pub guild_id: GuildId,
    /// The voice server host. `None` means the current server went away and a new one is being allocated
    /// (disconnect and wait for the next `VOICE_SERVER_UPDATE`).
    pub endpoint: Option<String>,
}

/// `WEBHOOKS_UPDATE`. A channel's webhook was created, updated, or deleted.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct WebhooksUpdate {
    pub guild_id: GuildId,
    pub channel_id: ChannelId,
}
