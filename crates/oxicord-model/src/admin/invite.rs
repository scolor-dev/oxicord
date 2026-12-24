//! Invites (developers/resources/invite.mdx) and vanity URLs.

use serde::{Deserialize, Serialize};

use crate::{
    Application, ApplicationId, ChannelId, ChannelType, GuildFeature, GuildId, Member, MessageId,
    NsfwLevel, Permissions, RoleColors, RoleId, ScheduledEvent, Timestamp, User, UserId,
    VerificationLevel, WelcomeScreen,
};

/// An invite.
///
/// Delivered by `GET /invites/{code}`, `GET /channels/{id}/invites`, `GET /guilds/{id}/invites`, and
/// `POST /channels/{id}/invites`. The spec has separate types for server, group DM, and friend invites,
/// but they are combined into one type here. Fields that do not apply to a type are `None`.
/// Information about the invite's creation (`uses`, `max_uses`, `max_age`, `temporary`, `created_at`) is
/// included when the bot has `MANAGE_GUILD`, for example.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Invite {
    #[serde(rename = "type")]
    pub kind: InviteType,
    /// The invite code.
    pub code: String,
    /// The server invited to (only some fields; for server invites).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub guild: Option<InviteGuild>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub guild_id: Option<GuildId>,
    /// The channel invited to (only some fields).
    pub channel: Option<InviteChannel>,
    /// The creator.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub inviter: Option<User>,
    /// What a voice channel invite opens.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub target_type: Option<InviteTargetType>,
    /// The user whose stream is shown (for `STREAM`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub target_user: Option<User>,
    /// The application to open (for `EMBEDDED_APPLICATION`; only some fields).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub target_application: Option<Application>,
    /// The channel to open (only in the spec).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub target_channel_id: Option<ChannelId>,
    /// The message to open (only in the spec).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub target_message_id: Option<MessageId>,
    /// The approximate number of online members (with `with_counts=true`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub approximate_presence_count: Option<u32>,
    /// The approximate number of members (with `with_counts=true`; for group DMs, the number of recipients).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub approximate_member_count: Option<u32>,
    /// When it expires (null if it never expires).
    pub expires_at: Option<Timestamp>,
    /// The scheduled event (when fetched with `guild_scheduled_event_id`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub guild_scheduled_event: Option<ScheduledEvent>,
    /// The flags of a server invite.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub flags: Option<InviteFlags>,
    /// The roles given to users who accept the invite (only some fields).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub roles: Option<Vec<InviteRole>>,
    /// The number of times it was used.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub uses: Option<u32>,
    /// The maximum number of uses (0 means unlimited).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_uses: Option<u32>,
    /// The lifetime in seconds (0 means it never expires).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_age: Option<u32>,
    /// Whether it grants temporary membership (members without a role are kicked when they disconnect).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub temporary: Option<bool>,
    /// When it was created.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_at: Option<Timestamp>,
    /// Whether the inviter is in the user's contacts (only in the spec).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_contact: Option<bool>,
    /// The inviter's number of friends (friend invites; only in the spec).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub friends_count: Option<u32>,
    /// Whether joining users can change their nickname (only in the spec).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_nickname_changeable: Option<bool>,
    /// The stage state (deprecated; only in the official docs).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stage_instance: Option<InviteStageInstance>,
}

/// The server invited to (only some fields).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct InviteGuild {
    pub id: GuildId,
    pub name: String,
    /// The hash of the invite splash image.
    pub splash: Option<String>,
    /// The hash of the banner image.
    pub banner: Option<String>,
    pub description: Option<String>,
    /// The hash of the icon image.
    pub icon: Option<String>,
    #[serde(default)]
    pub features: Vec<GuildFeature>,
    pub verification_level: Option<VerificationLevel>,
    /// The vanity URL code.
    pub vanity_url_code: Option<String>,
    pub nsfw_level: Option<NsfwLevel>,
    pub nsfw: Option<bool>,
    /// The number of boosts.
    #[serde(default)]
    pub premium_subscription_count: u32,
    /// The welcome screen (for community servers; only in the official docs).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub welcome_screen: Option<WelcomeScreen>,
}

/// The channel invited to (only some fields).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct InviteChannel {
    pub id: ChannelId,
    #[serde(rename = "type")]
    pub kind: ChannelType,
    pub name: Option<String>,
    /// The hash of the icon image (for group DMs).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub icon: Option<String>,
    /// Whether it is age-restricted.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub nsfw: Option<bool>,
    /// The recipients (for group DMs).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub recipients: Option<Vec<InviteChannelRecipient>>,
}

/// A recipient of the group DM invited to (only some fields).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct InviteChannelRecipient {
    pub id: UserId,
    pub username: String,
    /// The hash of the avatar image.
    pub avatar: Option<String>,
}

/// A role given to users who accept the invite (only some fields).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct InviteRole {
    pub id: RoleId,
    pub name: String,
    pub position: i32,
    /// The color (deprecated; use `colors`).
    #[serde(default)]
    pub color: u32,
    #[serde(default)]
    pub colors: RoleColors,
    /// The hash of the icon image.
    pub icon: Option<String>,
    /// The emoji icon.
    pub unicode_emoji: Option<String>,
    /// The permissions (only in the spec).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub permissions: Option<Permissions>,
}

/// The state of the stage invited to (deprecated; only in the official docs).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct InviteStageInstance {
    /// The speakers (only some fields).
    #[serde(default)]
    pub members: Vec<Member>,
    /// The number of participants.
    pub participant_count: u32,
    /// The number of speakers.
    pub speaker_count: u32,
    /// The topic (1-120 characters).
    pub topic: String,
}

int_enum! {
    /// The type of an invite.
    pub enum InviteType: u8 {
        /// A server.
        Guild = 0,
        /// A group DM.
        GroupDm = 1,
        /// A friend.
        Friend = 2,
    }
}

int_enum! {
    /// What a voice channel invite opens.
    pub enum InviteTargetType: u8 {
        /// A stream.
        Stream = 1,
        /// An embedded application (an activity).
        EmbeddedApplication = 2,
        /// Purchasing a role subscription (only in the spec).
        RoleSubscriptionsPurchase = 3,
    }
}

flags! {
    /// The flags of a server invite (Guild Invite Flags in the official docs).
    pub struct InviteFlags: u64 {
        /// A guest invite to a voice channel.
        const IS_GUEST_INVITE = 1 << 0;
    }
}

/// Creates an invite (`POST /channels/{id}/invites`).
///
/// The spec has separate types for server channels and group DMs, but group DMs can only use
/// `max_age`, so they are combined into one type. Fields not set take the default value.
/// `target_users_file` (a CSV of the users who can accept the invite) is sent as a `multipart/form-data` file.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct CreateInvite {
    /// The lifetime in seconds (0 means it never expires; 0-5184000 for servers, 1-2592000 for group DMs; 86400 if omitted).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_age: Option<u32>,
    /// The maximum number of uses (0-100; 0 means unlimited; 0 if omitted).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_uses: Option<u32>,
    /// Whether it grants temporary membership (`false` if omitted).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub temporary: Option<bool>,
    /// Whether to always create a new invite instead of reusing a similar one (`false` if omitted).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub unique: Option<bool>,
    /// What a voice channel invite opens.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub target_type: Option<InviteTargetType>,
    /// The user whose stream is shown (for `STREAM`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub target_user_id: Option<UserId>,
    /// The application to open (for `EMBEDDED_APPLICATION`; requires the `EMBEDDED` flag).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub target_application_id: Option<ApplicationId>,
    /// The roles to give to users who accept the invite (up to 250; the spec also accepts a comma-separated string).
    #[serde(
        default,
        with = "crate::serde_helpers::id_list",
        skip_serializing_if = "Option::is_none"
    )]
    pub role_ids: Option<Vec<RoleId>>,
    /// The users who can accept the invite (up to 1000; the spec also accepts a comma-separated string).
    #[serde(
        default,
        with = "crate::serde_helpers::id_list",
        skip_serializing_if = "Option::is_none"
    )]
    pub target_user_ids: Option<Vec<UserId>>,
}

/// Adds or removes users who can accept an invite
/// (`POST /invites/{code}/target-users/bulk-add`, `.../bulk-delete`; a type without a name in the spec).
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct InviteTargetUsers {
    /// The users to add or remove (1-1000).
    pub user_ids: Vec<UserId>,
}

/// The status of the job that loads the CSV of users who can accept an invite
/// (`GET /invites/{code}/target-users/job-status`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TargetUsersJobStatus {
    pub status: TargetUsersJobStatusType,
    /// The number of users to load.
    pub total_users: u32,
    /// The number of users loaded.
    pub processed_users: u32,
    pub created_at: Option<Timestamp>,
    pub completed_at: Option<Timestamp>,
    /// The reason, on failure.
    pub error_message: Option<String>,
}

int_enum! {
    /// The status of the job that loads the users who can accept an invite.
    pub enum TargetUsersJobStatusType: u8 {
        /// The default value (`UNSPECIFIED` in the spec).
        Unspecified = 0,
        /// In progress.
        Processing = 1,
        /// Completed.
        Completed = 2,
        /// Failed (the reason is in `error_message`).
        Failed = 3,
    }
}

/// A server's vanity URL (`GET /guilds/{id}/vanity-url`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct VanityUrl {
    /// The code (null if not set).
    pub code: Option<String>,
    /// The number of times it was used.
    #[serde(default)]
    pub uses: u32,
    /// An error (only in the spec).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<VanityUrlError>,
}

/// A vanity URL error (only in the spec).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct VanityUrlError {
    pub message: String,
    pub code: i32,
}
