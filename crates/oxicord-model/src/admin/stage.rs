//! Stage instances (developers/resources/stage-instance.mdx).

use serde::{Deserialize, Serialize};

use crate::{ChannelId, GuildId, ScheduledEventId, StageInstanceId};

/// A stage instance (a stage that is currently live).
///
/// Delivered by `GET /stage-instances/{channel_id}` and similar endpoints, and by the Gateway's `STAGE_INSTANCE_*`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StageInstance {
    pub id: StageInstanceId,
    pub guild_id: GuildId,
    /// The stage channel.
    pub channel_id: ChannelId,
    /// The topic (1-120 characters).
    pub topic: String,
    pub privacy_level: StagePrivacyLevel,
    /// Whether stage discovery is disabled (deprecated).
    #[serde(default)]
    pub discoverable_disabled: bool,
    /// The associated scheduled event.
    pub guild_scheduled_event_id: Option<ScheduledEventId>,
}

int_enum! {
    /// Who can see a stage.
    pub enum StagePrivacyLevel: u8 {
        /// Anyone (deprecated).
        Public = 1,
        /// Only server members.
        GuildOnly = 2,
    }
}

/// Starts a stage (`POST /stage-instances`; a type without a name in the spec).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CreateStageInstance {
    /// The stage channel.
    pub channel_id: ChannelId,
    /// The topic (1-120 characters).
    pub topic: String,
    /// `GUILD_ONLY` if omitted.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub privacy_level: Option<StagePrivacyLevel>,
    /// Whether to notify @everyone that it started (requires `MENTION_EVERYONE`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub send_start_notification: Option<bool>,
    /// The scheduled event to associate.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub guild_scheduled_event_id: Option<ScheduledEventId>,
}

/// Edits a stage (`PATCH /stage-instances/{channel_id}`; a type without a name in the spec).
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct EditStageInstance {
    /// The topic (1-120 characters).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub topic: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub privacy_level: Option<StagePrivacyLevel>,
}
