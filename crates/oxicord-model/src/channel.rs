//! Channels and threads.
//!
//! Discord treats server channels, threads, DMs, and group DMs all as "channels".
//! Here they are likewise combined into one type, [`Channel`], with fields that depend on the type as `Option`.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::{
    ApplicationId, BearerToken, ChannelId, CreateMessage, EmojiId, ForumTagId, GenericId, GuildId,
    Member, MessageId, Nullable, Permissions, Presence, Timestamp, User, UserId,
};

/// A channel: a server channel, a thread, a DM, or a group DM.
///
/// When a channel the bot cannot view arrives over the Gateway, everything except `id`, `type`, `position`,
/// and `parent_id` may be omitted (`flags` has [`ChannelFlags::CHANNEL_OBFUSCATED`]).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Channel {
    pub id: ChannelId,
    #[serde(rename = "type")]
    pub kind: ChannelType,
    /// For a server channel. May be omitted inside the Gateway's server events.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub guild_id: Option<GuildId>,
    /// The sort position (ties are ordered by ID).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub position: Option<i32>,
    /// Permission overwrites per role and member.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub permission_overwrites: Vec<PermissionOverwrite>,
    /// The name (1-100 characters). `None` for DMs.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// The topic. For forum and media channels, the guidelines for posts.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub topic: Option<String>,
    #[serde(default)]
    pub nsfw: bool,
    /// The last message (for a thread, the last message; for a forum, the last thread).
    /// It does not necessarily exist.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_message_id: Option<MessageId>,
    /// The bitrate of a voice channel (bps).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bitrate: Option<u32>,
    /// The user limit of a voice channel (0 means unlimited).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub user_limit: Option<u32>,
    /// The slowmode in seconds (0-21600). Also applies to creating threads.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rate_limit_per_user: Option<u32>,
    /// The recipients of a DM.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub recipients: Vec<User>,
    /// The hash of the group DM icon image.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub icon: Option<String>,
    /// The creator of a group DM or thread.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub owner_id: Option<UserId>,
    /// The application that created the group DM.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub application_id: Option<ApplicationId>,
    /// Whether the group DM is managed by an application.
    #[serde(default)]
    pub managed: bool,
    /// The parent. For a server channel, the category; for a thread, the channel it was created in.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub parent_id: Option<ChannelId>,
    /// When a message was last pinned.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_pin_timestamp: Option<Timestamp>,
    /// The voice region. `None` means automatic.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rtc_region: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub video_quality_mode: Option<VideoQualityMode>,
    /// The number of messages in a thread (excluding the initial message and deleted messages).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message_count: Option<u32>,
    /// The approximate number of members in a thread (stops counting at 50).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub member_count: Option<u32>,
    /// Information only threads have.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub thread_metadata: Option<ThreadMetadata>,
    /// The bot's thread member information if it has joined the thread (only some endpoints).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub member: Option<ThreadMember>,
    /// The default duration before newly created threads are automatically archived.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub default_auto_archive_duration: Option<AutoArchiveDuration>,
    /// The invoking user's permissions in this channel (an interaction's `resolved` and so on).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub permissions: Option<Permissions>,
    /// The application's permissions in this channel.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub app_permissions: Option<Permissions>,
    #[serde(default)]
    pub flags: ChannelFlags,
    /// The number of messages ever sent in a thread (does not decrease when messages are deleted).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub total_message_sent: Option<u32>,
    /// The tags available in a forum or media channel.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub available_tags: Vec<ForumTag>,
    /// The tags applied to a thread.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub applied_tags: Vec<ForumTagId>,
    /// The default reaction shown on posts in a forum or media channel.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub default_reaction_emoji: Option<DefaultReaction>,
    /// The default slowmode in seconds for newly created threads.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub default_thread_rate_limit_per_user: Option<u32>,
    /// The default sort order of posts in a forum or media channel.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub default_sort_order: Option<ForumSortOrder>,
    /// The default layout of forum posts.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub default_forum_layout: Option<ForumLayout>,
    /// The default condition when filtering by tags.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub default_tag_setting: Option<ThreadSearchTagSetting>,
    /// Whether the thread was just created (only in `THREAD_CREATE`).
    #[serde(default, skip_serializing_if = "crate::serde_helpers::is_false")]
    pub newly_created: bool,
}

int_enum! {
    /// The type of a channel.
    ///
    /// Values from the `OpenAPI` spec and the official docs (Channel Types in developers/resources/channel.mdx)
    /// (`GUILD_MEDIA` is only in the docs).
    pub enum ChannelType: u8 {
        /// A server text channel.
        GuildText = 0,
        /// A DM.
        Dm = 1,
        /// A server voice channel.
        GuildVoice = 2,
        /// A group DM.
        GroupDm = 3,
        /// A category.
        GuildCategory = 4,
        /// An announcement channel.
        GuildAnnouncement = 5,
        /// A thread in an announcement channel.
        AnnouncementThread = 10,
        /// A public thread (in a text, forum, or media channel).
        PublicThread = 11,
        /// A private thread (visible only to invited members and moderators).
        PrivateThread = 12,
        /// A stage channel.
        GuildStageVoice = 13,
        /// The channel listing servers in a hub.
        GuildDirectory = 14,
        /// A forum channel (contains only threads).
        GuildForum = 15,
        /// A media channel (contains only threads; similar to a forum).
        GuildMedia = 16,
    }
}

impl ChannelType {
    /// Whether this is a thread.
    #[must_use]
    pub const fn is_thread(self) -> bool {
        matches!(
            self,
            Self::AnnouncementThread | Self::PublicThread | Self::PrivateThread
        )
    }
}

flags! {
    /// Channel flags.
    ///
    /// Bits from the official docs (Channel Flags in developers/resources/channel.mdx).
    pub struct ChannelFlags: u64 {
        /// A thread pinned at the top of a forum or media channel.
        const PINNED = 1 << 1;
        /// A tag is required to create a thread in a forum or media channel.
        const REQUIRE_TAG = 1 << 4;
        /// Hides the embedded media download options in a media channel.
        const HIDE_MEDIA_DOWNLOAD_OPTIONS = 1 << 15;
        /// The contents are hidden because the bot lacks permission to view it.
        const CHANNEL_OBFUSCATED = 1 << 17;
        /// A spoiler channel (viewing requires consent).
        const IS_SPOILER_CHANNEL = 1 << 21;
    }
}

int_enum! {
    /// The camera video quality of a voice channel.
    pub enum VideoQualityMode: u8 {
        /// Chosen by Discord.
        Auto = 1,
        /// 720p.
        Full = 2,
    }
}

int_enum! {
    /// The sort order of posts in a forum or media channel.
    pub enum ForumSortOrder: u8 {
        /// By recent activity.
        LatestActivity = 0,
        /// By creation time (newest first).
        CreationDate = 1,
    }
}

int_enum! {
    /// The layout of forum posts.
    pub enum ForumLayout: u8 {
        /// Not set.
        NotSet = 0,
        /// A list.
        ListView = 1,
        /// A gallery of tiles.
        GalleryView = 2,
    }
}

str_enum! {
    /// The condition when filtering threads by tags.
    pub enum ThreadSearchTagSetting {
        /// Has all of the tags.
        MatchAll = "match_all",
        /// Has any of the tags.
        MatchSome = "match_some",
    }
}

int_enum! {
    /// The time before a thread is automatically archived (in minutes).
    pub enum AutoArchiveDuration: u16 {
        OneHour = 60,
        OneDay = 1440,
        ThreeDays = 4320,
        OneWeek = 10080,
    }
}

/// A permission overwrite.
///
/// When sent, omitting `allow` / `deny` makes them `"0"`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PermissionOverwrite {
    /// The ID of a role or user (determined by `type`).
    pub id: GenericId,
    #[serde(rename = "type")]
    pub kind: PermissionOverwriteType,
    #[serde(default)]
    pub allow: Permissions,
    #[serde(default)]
    pub deny: Permissions,
}

int_enum! {
    /// The kind of target of a permission overwrite.
    pub enum PermissionOverwriteType: u8 {
        Role = 0,
        Member = 1,
    }
}

/// Information only threads have.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ThreadMetadata {
    pub archived: bool,
    /// The thread is archived after this long without activity.
    pub auto_archive_duration: AutoArchiveDuration,
    /// When the archive status last changed.
    pub archive_timestamp: Option<Timestamp>,
    /// Whether it is locked (without `MANAGE_THREADS` it cannot be unarchived).
    pub locked: bool,
    /// Whether non-moderators can invite others (private threads only).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub invitable: Option<bool>,
    /// When it was created (only for threads created after 2022-01-09).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub create_timestamp: Option<Timestamp>,
}

/// A member of a thread.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ThreadMember {
    /// The thread. Omitted inside `GUILD_CREATE`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<ChannelId>,
    /// Omitted inside `GUILD_CREATE`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub user_id: Option<UserId>,
    /// When the user last joined.
    pub join_timestamp: Timestamp,
    /// Notification and other settings (the meaning of the bits is not public).
    #[serde(default)]
    pub flags: u64,
    /// The member information (when listed with `with_member=true`, and in `added_members` of the
    /// Gateway's `THREAD_MEMBERS_UPDATE`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub member: Option<Member>,
    /// The presence (only in `added_members` of the Gateway's `THREAD_MEMBERS_UPDATE`; may be null).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub presence: Option<Box<Presence>>,
    /// The server (only in the Gateway's `THREAD_MEMBER_UPDATE`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub guild_id: Option<GuildId>,
}

/// The default reaction shown on posts in a forum or media channel.
/// Exactly one of `emoji_id` and `emoji_name` is set.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct DefaultReaction {
    /// A custom emoji of the server.
    pub emoji_id: Option<EmojiId>,
    /// A Unicode emoji.
    pub emoji_name: Option<String>,
}

/// A tag of a forum or media channel.
///
/// When received, `id` is always present. In what is sent when creating or editing a channel,
/// new tags omit `id` and existing tags include it.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct ForumTag {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<ForumTagId>,
    /// The name (0-20 characters).
    pub name: String,
    /// Whether only members with `MANAGE_THREADS` can add or remove it.
    #[serde(default)]
    pub moderated: bool,
    /// A custom emoji of the server (at most one of this and `emoji_name`).
    pub emoji_id: Option<EmojiId>,
    /// A Unicode emoji.
    pub emoji_name: Option<String>,
}

/// Creates a channel in a server (`POST /guilds/{id}/channels`).
///
/// Fields not set take the default value.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct CreateGuildChannel {
    /// The name (1-100 characters).
    pub name: String,
    #[serde(rename = "type", skip_serializing_if = "Option::is_none")]
    pub kind: Option<ChannelType>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub topic: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bitrate: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub user_limit: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rate_limit_per_user: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub position: Option<i32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub permission_overwrites: Option<Vec<PermissionOverwrite>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub parent_id: Option<ChannelId>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub nsfw: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rtc_region: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub video_quality_mode: Option<VideoQualityMode>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub default_auto_archive_duration: Option<AutoArchiveDuration>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub default_reaction_emoji: Option<DefaultReaction>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub available_tags: Option<Vec<ForumTag>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub default_sort_order: Option<ForumSortOrder>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub default_forum_layout: Option<ForumLayout>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub default_thread_rate_limit_per_user: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub default_tag_setting: Option<ThreadSearchTagSetting>,
    /// A field only in the official docs.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub flags: Option<ChannelFlags>,
}

/// Edits a channel (`PATCH /channels/{id}`).
///
/// Used for server channels, threads, and group DMs alike (the usable fields depend on the type).
/// Fields not set stay unchanged. Sending null for a [`Nullable`] field clears it (resets it to the default).
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct EditChannel {
    /// The name (1-100 characters).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// The group DM icon (a data URI).
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub icon: Nullable<String>,
    /// The type (can only be changed between text and announcement).
    #[serde(rename = "type", skip_serializing_if = "Option::is_none")]
    pub kind: Option<ChannelType>,
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub position: Nullable<i32>,
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub topic: Nullable<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub nsfw: Option<bool>,
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub rate_limit_per_user: Nullable<u32>,
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub bitrate: Nullable<u32>,
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub user_limit: Nullable<u32>,
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub permission_overwrites: Nullable<Vec<PermissionOverwrite>>,
    /// The category. Null removes the channel from its category.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub parent_id: Nullable<ChannelId>,
    /// The voice region. Null means automatic.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub rtc_region: Nullable<String>,
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub video_quality_mode: Nullable<VideoQualityMode>,
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub default_auto_archive_duration: Nullable<AutoArchiveDuration>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub flags: Option<ChannelFlags>,
    /// The tags of a forum or media channel (all of them are resent).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub available_tags: Option<Vec<ForumTag>>,
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub default_reaction_emoji: Nullable<DefaultReaction>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub default_thread_rate_limit_per_user: Option<u32>,
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub default_sort_order: Nullable<ForumSortOrder>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub default_forum_layout: Option<ForumLayout>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub default_tag_setting: Option<ThreadSearchTagSetting>,
    /// Whether to archive the thread.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub archived: Option<bool>,
    /// The time before the thread is automatically archived.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub auto_archive_duration: Option<AutoArchiveDuration>,
    /// Whether to lock the thread.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub locked: Option<bool>,
    /// Whether non-moderators can invite others to a private thread.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub invitable: Option<bool>,
    /// The tags to apply to a thread (up to 5).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub applied_tags: Option<Vec<ForumTagId>>,
}

/// Starts a thread (`POST /channels/{id}/messages/{id}/threads` and `POST /channels/{id}/threads`).
///
/// When starting from a message, do not use `type` and `invitable`.
/// In forum and media channels, `message` (the initial message) is required and `applied_tags` can also be used.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct CreateThread {
    /// The name (1-100 characters).
    pub name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub auto_archive_duration: Option<AutoArchiveDuration>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rate_limit_per_user: Option<u32>,
    /// The thread type (a private thread if omitted).
    #[serde(rename = "type", skip_serializing_if = "Option::is_none")]
    pub kind: Option<ChannelType>,
    /// Whether non-moderators can invite others to a private thread.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub invitable: Option<bool>,
    /// The tags to apply to a thread in a forum or media channel (up to 5).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub applied_tags: Option<Vec<ForumTagId>>,
    /// The initial message of a thread in a forum or media channel.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message: Option<CreateMessage>,
}

/// Opens a DM or group DM (`POST /users/@me/channels`).
///
/// Set `recipient_id` for a DM, and `access_tokens` and `nicks` for a group DM.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct CreatePrivateChannel {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub recipient_id: Option<UserId>,
    /// `OAuth2` access tokens of the users to add to the group DM (`gdm.join` scope).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub access_tokens: Option<Vec<BearerToken>>,
    /// The nickname of each user in the group DM.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub nicks: Option<BTreeMap<UserId, String>>,
}

/// Creates or edits a permission overwrite (`PUT /channels/{id}/permissions/{overwrite_id}`).
///
/// The ID of the target (a role or user) goes in the path. Omitting `allow` / `deny` makes them 0.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct EditChannelPermissions {
    #[serde(rename = "type", skip_serializing_if = "Option::is_none")]
    pub kind: Option<PermissionOverwriteType>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub allow: Option<Permissions>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub deny: Option<Permissions>,
}

/// Changes the position of a server channel (an element of the array for `PATCH /guilds/{id}/channels`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChannelPosition {
    pub id: ChannelId,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub position: Option<i32>,
    /// The parent category. Null moves the channel out of its category.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub parent_id: Nullable<ChannelId>,
    /// When moving to a category, whether to sync with the category's permissions.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lock_permissions: Option<bool>,
}

/// Adds a user to a group DM (`PUT /channels/{id}/recipients/{user_id}`).
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct AddGroupDmRecipient {
    /// The `OAuth2` access token of the user to add (`gdm.join` scope).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub access_token: Option<BearerToken>,
    /// The nickname in the group DM.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub nick: Option<String>,
}

/// Changes the status text of a voice channel (`PUT /channels/{id}/voice-status`).
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct EditVoiceChannelStatus {
    /// The status text (up to 500 characters). `None` (null) clears it.
    pub status: Option<String>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decodes_guild_text_channel() {
        // The Guild Text Channel example from the official docs
        let channel: Channel = serde_json::from_str(
            r#"{
              "id": "41771983423143937",
              "guild_id": "41771983423143937",
              "name": "general",
              "type": 0,
              "position": 6,
              "permission_overwrites": [],
              "rate_limit_per_user": 2,
              "nsfw": true,
              "topic": "24/7 chat about how to gank Mike #2",
              "last_message_id": "155117677105512449",
              "parent_id": "399942396007890945",
              "default_auto_archive_duration": 60
            }"#,
        )
        .unwrap();
        assert_eq!(channel.kind, ChannelType::GuildText);
        assert_eq!(channel.name.as_deref(), Some("general"));
        assert_eq!(channel.rate_limit_per_user, Some(2));
        assert!(channel.nsfw);
        assert_eq!(
            channel.default_auto_archive_duration,
            Some(AutoArchiveDuration::OneHour)
        );
    }

    #[test]
    fn decodes_dm_channel() {
        // The DM Channel example from the official docs
        let channel: Channel = serde_json::from_str(
            r#"{
              "last_message_id": "3343820033257021450",
              "type": 1,
              "id": "319674150115610528",
              "recipients": [
                {"username": "test", "discriminator": "9999", "id": "82198898841029460",
                 "avatar": "33ecab261d4681afa4d85a04691c4a01"}
              ]
            }"#,
        )
        .unwrap();
        assert_eq!(channel.kind, ChannelType::Dm);
        assert_eq!(channel.recipients[0].username, "test");
        assert_eq!(channel.guild_id, None);
    }

    #[test]
    fn decodes_thread_channel() {
        // The Thread Channel example from the official docs
        let channel: Channel = serde_json::from_str(
            r#"{
              "id": "41771983423143937",
              "guild_id": "41771983423143937",
              "parent_id": "41771983423143937",
              "owner_id": "41771983423143937",
              "name": "don't buy dota-2",
              "type": 11,
              "last_message_id": "155117677105512449",
              "message_count": 1,
              "member_count": 5,
              "rate_limit_per_user": 2,
              "thread_metadata": {
                "archived": false,
                "auto_archive_duration": 1440,
                "archive_timestamp": "2021-04-12T23:40:39.855793+00:00",
                "locked": false
              },
              "total_message_sent": 1
            }"#,
        )
        .unwrap();
        assert!(channel.kind.is_thread());
        let meta = channel.thread_metadata.unwrap();
        assert_eq!(meta.auto_archive_duration, AutoArchiveDuration::OneDay);
        assert!(meta.archive_timestamp.is_some());
        assert_eq!(channel.total_message_sent, Some(1));
    }

    #[test]
    fn tells_clear_from_untouched_in_edit_channel() {
        let update = EditChannel {
            name: Some("雑談".into()),
            parent_id: Nullable::Null,
            ..EditChannel::default()
        };
        assert_eq!(
            serde_json::to_string(&update).unwrap(),
            r#"{"name":"雑談","parent_id":null}"#
        );
    }

    #[test]
    fn decodes_overwrite_bits_from_string_and_number() {
        let o: PermissionOverwrite =
            serde_json::from_str(r#"{"id":"1","type":0,"allow":"1024","deny":0}"#).unwrap();
        assert!(o.allow.contains(Permissions::VIEW_CHANNEL));
        assert!(o.deny.is_empty());
        assert_eq!(
            serde_json::to_string(&o).unwrap(),
            r#"{"id":"1","type":0,"allow":"1024","deny":"0"}"#
        );
    }

    #[test]
    fn hides_the_access_token_of_add_group_dm_recipient() {
        let recipient: AddGroupDmRecipient =
            serde_json::from_str(r#"{"access_token":"secret-access"}"#).unwrap();
        assert!(
            !format!("{recipient:?}").contains("secret-"),
            "{recipient:?}"
        );
    }
}
