//! Gateway (メインの WebSocket) でやり取りする JSON の中身 (`d`) の型。
//!
//! 項目は公式ドキュメント (developers/events/gateway-events.mdx, developers/events/gateway.mdx,
//! developers/topics/opcodes-and-status-codes.mdx) から。公式の仕様 (`OpenAPI`) には Gateway の型がない。
//!
//! - `opcode`: op コード・close code・Intents。
//! - `command`: 送るもの (Identify, Update Presence など)。
//! - `presence`: プレゼンスとアクティビティ (送るときと受け取るときで同じ型)。
//! - `session`: 接続まわりで受け取るもの (Hello, Ready, Rate Limited)。
//! - `event`: Dispatch (op 0) の中身のうち、REST の型にないもの。
//! - `dispatch`: イベント名と、イベント名で中身を振り分ける [`DispatchEvent`]。
//!
//! 通信 (接続・ハートビート・再接続) と、`{ op, d, s, t }` の封筒は oxicord-gateway が持つ。
//!
//! # ほかのイベントの型に足した項目
//! イベントの中身が「REST の型 + いくつかの項目」のとき (`MESSAGE_CREATE` の `guild_id` /
//! `member`、`GUILD_CREATE` の `members` / `channels` など、`GUILD_MEMBER_ADD` の
//! `guild_id`、`THREAD_MEMBER_UPDATE` の `guild_id`、`INTEGRATION_CREATE` の `guild_id`、
//! `GUILD_AUDIT_LOG_ENTRY_CREATE` の `guild_id`)、包む型を作らず、元の型に
//! 省かれうる項目として足している。`#[serde(flatten)]` で包むと、読み落とした項目を
//! 見つけられなくなるため。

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

/// `GET /gateway` の結果。認証なしで取れる接続先。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Gateway {
    /// 接続先 (`wss://...`)。
    pub url: String,
}

/// `GET /gateway/bot` の結果。Gateway への接続に使う。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GatewayBot {
    /// 接続先 (`wss://...`)。クエリ (v, encoding) は含まない。
    pub url: String,
    /// 推奨のシャード数。
    pub shards: u32,
    pub session_start_limit: SessionStartLimit,
}

/// Identify (新しいセッションの開始) の回数制限。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SessionStartLimit {
    /// 期間中に許される回数。
    pub total: u32,
    /// 残り回数。
    pub remaining: u32,
    /// 回数が戻るまでのミリ秒。
    pub reset_after: u64,
    /// 5 秒あたりに同時に Identify できる数。
    pub max_concurrency: u32,
}

#[cfg(test)]
mod tests;
