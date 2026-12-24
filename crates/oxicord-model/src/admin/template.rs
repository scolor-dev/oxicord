//! Server templates (developers/resources/guild-template.mdx).

use serde::{Deserialize, Serialize};

use crate::{
    AfkTimeout, AutoArchiveDuration, ChannelId, ChannelType, DefaultMessageNotificationLevel,
    DefaultReaction, EmojiId, ExplicitContentFilterLevel, ForumLayout, ForumSortOrder, ForumTagId,
    GuildId, Locale, Nullable, PermissionOverwrite, Permissions, RoleColors, RoleId,
    SystemChannelFlags, ThreadSearchTagSetting, Timestamp, User, UserId, VerificationLevel,
};

/// A server template (`GET /guilds/templates/{code}`, `GET /guilds/{id}/templates`, and so on).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GuildTemplate {
    /// The code (the template's ID).
    pub code: String,
    pub name: String,
    pub description: Option<String>,
    /// The number of times it was used.
    pub usage_count: u32,
    pub creator_id: UserId,
    pub creator: Option<User>,
    pub created_at: Timestamp,
    /// When it was last synced with the source server.
    pub updated_at: Timestamp,
    /// The source server.
    pub source_guild_id: GuildId,
    /// The snapshot of the server.
    pub serialized_source_guild: TemplateGuild,
    /// Whether it has unsynced changes.
    pub is_dirty: Option<bool>,
}

/// The snapshot of a server inside a template.
///
/// Role and channel IDs are not real IDs but placeholder numbers 0, 1, 2... (integers).
/// `afk_channel_id`, `system_channel_id`, and `parent_id` also point to placeholder numbers.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TemplateGuild {
    pub name: String,
    pub description: Option<String>,
    /// The voice region (deprecated).
    pub region: Option<String>,
    pub verification_level: VerificationLevel,
    pub default_message_notifications: DefaultMessageNotificationLevel,
    pub explicit_content_filter: ExplicitContentFilterLevel,
    pub preferred_locale: Locale,
    pub afk_channel_id: Option<ChannelId>,
    pub afk_timeout: AfkTimeout,
    pub system_channel_id: Option<ChannelId>,
    #[serde(default)]
    pub system_channel_flags: SystemChannelFlags,
    #[serde(default)]
    pub roles: Vec<TemplateRole>,
    #[serde(default)]
    pub channels: Vec<TemplateChannel>,
    /// The hash of the icon image (only in the official docs).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub icon_hash: Option<String>,
}

/// A role inside a template.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TemplateRole {
    /// The placeholder number.
    pub id: RoleId,
    pub name: String,
    pub permissions: Permissions,
    /// The color (deprecated; use `colors`).
    #[serde(default)]
    pub color: u32,
    /// The colors (not in the official docs' example).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub colors: Option<RoleColors>,
    #[serde(default)]
    pub hoist: bool,
    #[serde(default)]
    pub mentionable: bool,
    /// The hash of the icon image.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub icon: Option<String>,
    /// The emoji icon.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub unicode_emoji: Option<String>,
}

/// A channel inside a template.
///
/// The official docs' example has only some fields, so omitted fields take the default value.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TemplateChannel {
    /// The placeholder number.
    pub id: Option<ChannelId>,
    #[serde(rename = "type")]
    pub kind: ChannelType,
    pub name: Option<String>,
    pub position: Option<i32>,
    pub topic: Option<String>,
    /// The bitrate (voice channels).
    #[serde(default)]
    pub bitrate: u32,
    /// The user limit (voice channels; 0 means unlimited).
    #[serde(default)]
    pub user_limit: u32,
    #[serde(default)]
    pub nsfw: bool,
    /// The slowmode in seconds.
    #[serde(default)]
    pub rate_limit_per_user: u32,
    /// The category (a placeholder number).
    pub parent_id: Option<ChannelId>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub default_auto_archive_duration: Option<AutoArchiveDuration>,
    #[serde(default)]
    pub permission_overwrites: Vec<PermissionOverwrite>,
    /// The tags of a forum or media channel.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub available_tags: Option<Vec<TemplateForumTag>>,
    /// Only in the spec (its meaning is not documented).
    #[serde(default)]
    pub template: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub default_reaction_emoji: Option<DefaultReaction>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub default_thread_rate_limit_per_user: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub default_sort_order: Option<ForumSortOrder>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub default_forum_layout: Option<ForumLayout>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub default_tag_setting: Option<ThreadSearchTagSetting>,
    /// The color (only in the spec).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub theme_color: Option<u32>,
}

/// A tag of a forum or media channel inside a template.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TemplateForumTag {
    /// The placeholder number.
    pub id: Option<ForumTagId>,
    pub name: String,
    pub emoji_id: Option<EmojiId>,
    pub emoji_name: Option<String>,
    pub moderated: Option<bool>,
}

/// Creates a template (`POST /guilds/{id}/templates`; a type without a name in the spec).
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct CreateGuildTemplate {
    /// The name (1-100 characters).
    pub name: String,
    /// The description (0-120 characters).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
}

/// Edits the name and description of a template (`PATCH /guilds/{id}/templates/{code}`; a type without a name in the spec).
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct EditGuildTemplate {
    /// The name (1-100 characters).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// The description (0-120 characters; null clears it).
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub description: Nullable<String>,
}
