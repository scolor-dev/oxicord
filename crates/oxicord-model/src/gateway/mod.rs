//! Types for the JSON contents (`d`) exchanged over the Gateway (the main WebSocket).
//!
//! Fields are from the official docs (developers/events/gateway-events.mdx, developers/events/gateway.mdx,
//! developers/topics/opcodes-and-status-codes.mdx). The `OpenAPI` spec has no Gateway types.
//!
//! - `opcode`: op codes, close codes, and intents.
//! - `command`: payloads to send (Identify, Update Presence, and so on).
//! - `presence`: presences and activities (the same types for sending and receiving).
//! - `session`: connection-related payloads received (Hello, Ready, Rate Limited).
//! - `event`: Dispatch (op 0) contents not covered by REST types.
//! - `dispatch`: event names, and [`DispatchEvent`], which dispatches the contents by event name.
//!
//! The transport (connecting, heartbeats, reconnection) and the `{ op, d, s, t }` envelope belong to oxicord-gateway.
//!
//! # Fields added to other types for events
//! When an event's contents are "a REST type plus a few fields" (`guild_id` /
//! `member` of `MESSAGE_CREATE`, `members` / `channels` and others of `GUILD_CREATE`, `guild_id` of
//! `GUILD_MEMBER_ADD`, `guild_id` of `THREAD_MEMBER_UPDATE`, `guild_id` of `INTEGRATION_CREATE`,
//! `guild_id` of `GUILD_AUDIT_LOG_ENTRY_CREATE`), no wrapper type is made; the fields are added to the
//! original type as optional fields. Wrapping with `#[serde(flatten)]` would make it impossible to
//! detect missed fields.

mod command;
mod dispatch;
mod event;
mod opcode;
mod presence;
mod session;

use serde::{Deserialize, Serialize};

pub use command::{
    ChannelInfoField, ConnectionProperties, GatewayCommand, GatewayVoiceStateUpdate, Heartbeat,
    Identify, RequestChannelInfo, RequestGuildMembers, RequestSoundboardSounds, Resume,
    UpdatePresence,
};
pub use dispatch::{DispatchEvent, DispatchEventName, WEBHOOK_ONLY_EVENTS};
pub use event::{
    ChannelInfo, ChannelPinsUpdate, GuildCreate, GuildEmojisUpdate, GuildIntegrationsUpdate,
    GuildMembersChunk, GuildRole, GuildRoleDelete, GuildScheduledEventUser,
    GuildSoundboardSoundDelete, GuildSoundboardSounds, GuildStickersUpdate, GuildUser,
    IntegrationDelete, InviteCreate, InviteDelete, MessageDelete, MessageDeleteBulk,
    MessagePollVote, MessageReaction, MessageReactionRemoveAll, MessageReactionRemoveEmoji,
    ThreadListSync, ThreadMembersUpdate, TypingStart, UnavailableGuild,
    VoiceChannelEffectAnimationType, VoiceChannelEffectSend, VoiceChannelInfo, VoiceServerUpdate,
    WebhooksUpdate,
};
pub use opcode::{CloseCode, GatewayCapabilities, Intents, Opcode};
pub use presence::{
    Activity, ActivityAssets, ActivityButton, ActivityFlags, ActivityKind, ActivityParty,
    ActivitySecret, ActivitySecrets, ActivityTimestamps, ClientStatus, Presence, PresenceUser,
    Status, StatusDisplayType,
};
pub use session::{
    Hello, PartialApplication, RateLimitMetadata, RateLimited, Ready, RequestGuildMembersRateLimit,
};

/// The result of `GET /gateway`. The URL to connect to, available without authentication.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Gateway {
    /// The URL to connect to (`wss://...`).
    pub url: String,
}

/// The result of `GET /gateway/bot`. Used to connect to the Gateway.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GatewayBot {
    /// The URL to connect to (`wss://...`). Does not include the query (v, encoding).
    pub url: String,
    /// The recommended number of shards.
    pub shards: u32,
    pub session_start_limit: SessionStartLimit,
}

/// The rate limit on Identify (starting new sessions).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SessionStartLimit {
    /// The number allowed per period.
    pub total: u32,
    /// The remaining number.
    pub remaining: u32,
    /// Milliseconds until the count resets.
    pub reset_after: u64,
    /// The number of Identify calls allowed concurrently per 5 seconds.
    pub max_concurrency: u32,
}

#[cfg(test)]
mod tests;
