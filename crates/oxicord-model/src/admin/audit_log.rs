//! Audit logs.
//!
//! Action types and the fields of `options` combine the `OpenAPI` spec and the official docs
//! (developers/resources/audit-log.mdx).

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use crate::{
    ApplicationCommand, ApplicationId, AuditLogEntryId, AutoModerationRule, Channel, ChannelId,
    GenericId, GuildId, Integration, IntegrationType, MessageId, ScheduledEvent, User, UserId,
    Webhook,
};

/// A server's audit log (`GET /guilds/{id}/audit-logs`).
///
/// Things referenced in the entries (users, webhooks, and so on) are delivered with it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AuditLog {
    /// The entries (newest first; oldest first when `after` is used).
    #[serde(default)]
    pub audit_log_entries: Vec<AuditLogEntry>,
    /// Referenced users.
    #[serde(default)]
    pub users: Vec<User>,
    /// Referenced integrations (only some fields).
    #[serde(default)]
    pub integrations: Vec<Integration>,
    /// Referenced webhooks.
    #[serde(default)]
    pub webhooks: Vec<Webhook>,
    /// Referenced scheduled events.
    #[serde(default)]
    pub guild_scheduled_events: Vec<ScheduledEvent>,
    /// Referenced threads (including archived ones).
    #[serde(default)]
    pub threads: Vec<Channel>,
    /// Referenced commands.
    #[serde(default)]
    pub application_commands: Vec<ApplicationCommand>,
    /// Referenced auto moderation rules (the spec allows null elements; nulls are skipped).
    #[serde(default, deserialize_with = "crate::serde_helpers::skip_nulls")]
    pub auto_moderation_rules: Vec<AutoModerationRule>,
}

/// A single audit log entry.
///
/// Also delivered by the Gateway's `GUILD_AUDIT_LOG_ENTRY_CREATE` (then `guild_id` is included).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AuditLogEntry {
    pub id: AuditLogEntryId,
    /// The action type.
    pub action_type: AuditLogEvent,
    /// The user (or application) who performed the action.
    pub user_id: Option<UserId>,
    /// The target of the action (a webhook, user, role, and so on; the kind is determined by `action_type`).
    /// For `APPLICATION_COMMAND_PERMISSION_UPDATE`, the ID of a command or application.
    pub target_id: Option<GenericId>,
    /// The changed values.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub changes: Vec<AuditLogChange>,
    /// Additional information per action type.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub options: Option<AuditLogOptions>,
    /// The reason (passed in `X-Audit-Log-Reason`; 1-512 characters).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
    /// The server (only in the Gateway's `GUILD_AUDIT_LOG_ENTRY_CREATE`; only in the official docs).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub guild_id: Option<GuildId>,
}

/// A single changed value in an audit log entry.
///
/// The type of the value is the type of the field named by `key`, so it is kept as a JSON value. Exceptions:
/// - For `MEMBER_ROLE_UPDATE`, `key` is `$add` / `$remove` and the value is an array of role `id` and `name`.
/// - For `APPLICATION_COMMAND_PERMISSION_UPDATE`, `key` is the ID of a role, channel, or user, and
///   the value is the permission setting.
/// - Invites use `channel_id` instead of `channel`, and webhooks use `avatar_hash` instead of `avatar`.
///
/// If there is no `new_value` but there is an `old_value`, the value was cleared (became null).
/// If there is no `old_value`, it was previously null.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AuditLogChange {
    /// The name of the changed field.
    pub key: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub new_value: Option<Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub old_value: Option<Value>,
}

/// Additional information per action type in an audit log entry.
///
/// Discord sends every value as a string (numbers too, as strings like `"5"`).
/// The spec only says "an object with string values", so the fields come from the official docs.
/// Fields not listed here are kept in `other` instead of being discarded.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct AuditLogOptions {
    /// The application of the command whose permissions changed (`APPLICATION_COMMAND_PERMISSION_UPDATE`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub application_id: Option<ApplicationId>,
    /// The name of the auto moderation rule that triggered (`AUTO_MODERATION_*` actions).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub auto_moderation_rule_name: Option<String>,
    /// The type of the auto moderation rule that triggered (a numeric string; `AUTO_MODERATION_*` actions).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub auto_moderation_rule_trigger_type: Option<String>,
    /// The channel where the target was (`MEMBER_MOVE`, `MESSAGE_PIN`, `MESSAGE_DELETE`,
    /// `STAGE_INSTANCE_*`, `AUTO_MODERATION_*` actions, `VOICE_CHANNEL_STATUS_*`, and so on).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub channel_id: Option<ChannelId>,
    /// The number of targets, or the number reordered (`MESSAGE_DELETE`, `MESSAGE_BULK_DELETE`,
    /// `MEMBER_DISCONNECT`, `MEMBER_MOVE`, `CHANNEL_POSITION_UPDATE`, `ROLE_POSITION_UPDATE`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub count: Option<String>,
    /// The number of days of inactivity after which members were pruned (`MEMBER_PRUNE`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub delete_member_days: Option<String>,
    /// The role or member that is the target of the overwrite (`CHANNEL_OVERWRITE_*`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<GenericId>,
    /// The number of members removed (`MEMBER_PRUNE`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub members_removed: Option<String>,
    /// The target message (`MESSAGE_PIN`, `MESSAGE_UNPIN`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message_id: Option<MessageId>,
    /// The name of the role that is the target of the overwrite (only when `type` is `"0"`; `CHANNEL_OVERWRITE_*`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub role_name: Option<String>,
    /// The kind of target of the overwrite (`"0"` is a role, `"1"` is a member; `CHANNEL_OVERWRITE_*`).
    #[serde(rename = "type", skip_serializing_if = "Option::is_none")]
    pub kind: Option<String>,
    /// The type of the integration that performed the action (`MEMBER_KICK`, `MEMBER_ROLE_UPDATE`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub integration_type: Option<IntegrationType>,
    /// The new status of the voice channel (`VOICE_CHANNEL_STATUS_CREATE`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<String>,
    /// Fields not listed here.
    #[serde(flatten)]
    pub other: Map<String, Value>,
}

int_enum! {
    /// The action type of an audit log entry.
    ///
    /// Values combine the `OpenAPI` spec (`AuditLogActionTypes`) and the official docs (Audit Log Events).
    pub enum AuditLogEvent: u16 {
        /// Server settings were changed.
        GuildUpdate = 1,
        ChannelCreate = 10,
        ChannelUpdate = 11,
        ChannelDelete = 12,
        /// A channel permission overwrite was added.
        ChannelOverwriteCreate = 13,
        ChannelOverwriteUpdate = 14,
        ChannelOverwriteDelete = 15,
        /// Channels were reordered.
        ChannelPositionUpdate = 16,
        /// A member was kicked.
        MemberKick = 20,
        /// Inactive members were pruned in bulk.
        MemberPrune = 21,
        MemberBanAdd = 22,
        MemberBanRemove = 23,
        MemberUpdate = 24,
        /// Roles were added to or removed from a member.
        MemberRoleUpdate = 25,
        /// A member was moved to a voice channel.
        MemberMove = 26,
        /// A member was disconnected from a voice channel.
        MemberDisconnect = 27,
        /// A bot was added.
        BotAdd = 28,
        RoleCreate = 30,
        RoleUpdate = 31,
        RoleDelete = 32,
        /// Roles were reordered.
        RolePositionUpdate = 33,
        InviteCreate = 40,
        InviteUpdate = 41,
        InviteDelete = 42,
        WebhookCreate = 50,
        WebhookUpdate = 51,
        WebhookDelete = 52,
        EmojiCreate = 60,
        EmojiUpdate = 61,
        EmojiDelete = 62,
        /// A single message was deleted.
        MessageDelete = 72,
        /// Messages were deleted in bulk.
        MessageBulkDelete = 73,
        MessagePin = 74,
        MessageUnpin = 75,
        /// An application was added.
        IntegrationCreate = 80,
        /// An application was updated (scopes and so on).
        IntegrationUpdate = 81,
        /// An application was removed.
        IntegrationDelete = 82,
        /// A stage was started.
        StageInstanceCreate = 83,
        StageInstanceUpdate = 84,
        /// A stage was ended.
        StageInstanceDelete = 85,
        StickerCreate = 90,
        StickerUpdate = 91,
        StickerDelete = 92,
        GuildScheduledEventCreate = 100,
        GuildScheduledEventUpdate = 101,
        /// A scheduled event was canceled.
        GuildScheduledEventDelete = 102,
        ThreadCreate = 110,
        ThreadUpdate = 111,
        ThreadDelete = 112,
        /// Command permissions were updated.
        ApplicationCommandPermissionUpdate = 121,
        SoundboardSoundCreate = 130,
        SoundboardSoundUpdate = 131,
        SoundboardSoundDelete = 132,
        AutoModerationRuleCreate = 140,
        AutoModerationRuleUpdate = 141,
        AutoModerationRuleDelete = 142,
        /// Auto moderation blocked a message.
        AutoModerationBlockMessage = 143,
        /// Auto moderation flagged a message.
        AutoModerationFlagToChannel = 144,
        /// Auto moderation timed out a member
        /// (`AUTO_MODERATION_USER_COMM_DISABLED` in the spec).
        AutoModerationUserCommunicationDisabled = 145,
        /// Auto moderation quarantined a member.
        AutoModerationQuarantineUser = 146,
        /// A monetization request was made.
        CreatorMonetizationRequestCreated = 150,
        /// The monetization terms were accepted.
        CreatorMonetizationTermsAccepted = 151,
        /// An onboarding prompt was created.
        OnboardingPromptCreate = 163,
        OnboardingPromptUpdate = 164,
        OnboardingPromptDelete = 165,
        /// Onboarding was created.
        OnboardingCreate = 166,
        OnboardingUpdate = 167,
        /// Featured in the server home (only in the spec).
        GuildHomeFeatureItem = 171,
        /// Removed from the server home (only in the spec).
        GuildHomeRemoveItem = 172,
        /// A message with a harmful link was blocked (only in the spec).
        HarmfulLinksBlockedMessage = 180,
        /// The server guide was created.
        HomeSettingsCreate = 190,
        /// The server guide was updated.
        HomeSettingsUpdate = 191,
        /// A voice channel status was set.
        VoiceChannelStatusCreate = 192,
        /// A voice channel status was cleared.
        VoiceChannelStatusDelete = 193,
        /// An exception to a recurring scheduled event was created (only in the spec).
        GuildScheduledEventExceptionCreate = 200,
        /// Only in the spec.
        GuildScheduledEventExceptionUpdate = 201,
        /// Only in the spec.
        GuildScheduledEventExceptionDelete = 202,
        /// The server profile was updated (only in the spec).
        GuildProfileUpdate = 211,
    }
}
