//! Auto moderation (developers/resources/auto-moderation.mdx).
//!
//! The spec has separate types per rule type (keyword, spam, default keyword list, mention spam,
//! profile), but they differ only in the contents of `trigger_metadata`, so they are combined into
//! one type. The same goes for actions.

use serde::{Deserialize, Serialize};

use crate::{AutoModerationRuleId, ChannelId, GuildId, MessageId, RoleId, UserId};

/// An auto moderation rule.
///
/// Delivered by `GET /guilds/{id}/auto-moderation/rules` and similar endpoints, and by the Gateway's `AUTO_MODERATION_RULE_*`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AutoModerationRule {
    pub id: AutoModerationRuleId,
    pub guild_id: GuildId,
    pub name: String,
    /// The user who first created it.
    pub creator_id: UserId,
    /// In which situations it checks.
    pub event_type: AutoModerationEventType,
    /// What it checks.
    pub trigger_type: AutoModerationTriggerType,
    /// The trigger settings (the fields used are determined by `trigger_type`).
    pub trigger_metadata: AutoModerationTriggerMetadata,
    /// The actions taken when triggered.
    pub actions: Vec<AutoModerationAction>,
    pub enabled: bool,
    /// Roles that are exempt (up to 20).
    #[serde(default)]
    pub exempt_roles: Vec<RoleId>,
    /// Channels that are exempt (up to 50).
    #[serde(default)]
    pub exempt_channels: Vec<ChannelId>,
}

/// The trigger settings of a rule. The same type is used for receiving and sending.
///
/// | Field | Rule types that use it |
/// |-|-|
/// | `keyword_filter`, `regex_patterns` | `KEYWORD`, `USER_PROFILE` |
/// | `presets` | `DEFAULT_KEYWORD_LIST` |
/// | `allow_list` | `KEYWORD`, `DEFAULT_KEYWORD_LIST`, `USER_PROFILE` |
/// | `mention_total_limit`, `mention_raid_protection_enabled` | `MENTION_SPAM` |
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct AutoModerationTriggerMetadata {
    /// Words to look for (up to 1000, each up to 60 characters; `*` for prefix, suffix, or substring matches).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub keyword_filter: Option<Vec<String>>,
    /// Regular expressions to look for (Rust regex; up to 10, each up to 260 characters).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub regex_patterns: Option<Vec<String>>,
    /// Word sets provided by Discord.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub presets: Option<Vec<AutoModerationKeywordPreset>>,
    /// Words that do not trigger (up to 100 for `KEYWORD` and `USER_PROFILE`,
    /// up to 1000 for `DEFAULT_KEYWORD_LIST`; each up to 60 characters).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub allow_list: Option<Vec<String>>,
    /// The number of mentions (users and roles) allowed in one message (up to 50).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mention_total_limit: Option<u8>,
    /// Whether to automatically detect mention raids.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mention_raid_protection_enabled: Option<bool>,
}

/// An action taken when a rule triggers. The same type is used for receiving and sending.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AutoModerationAction {
    #[serde(rename = "type")]
    pub kind: AutoModerationActionType,
    /// The action settings (the fields used are determined by `type`; may be omitted for types that need none).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub metadata: Option<AutoModerationActionMetadata>,
}

/// The settings of an action.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct AutoModerationActionMetadata {
    /// The channel to post the alert to (`FLAG_TO_CHANNEL`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub channel_id: Option<ChannelId>,
    /// The timeout duration (in seconds, up to 2419200 = 4 weeks; `USER_COMMUNICATION_DISABLED`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub duration_seconds: Option<u32>,
    /// The explanation shown to the user when a message is blocked (`BLOCK_MESSAGE`; up to 300 characters
    /// in the spec, up to 150 characters in the official docs).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub custom_message: Option<String>,
}

/// Creates a rule (`POST /guilds/{id}/auto-moderation/rules`).
///
/// The spec has separate types per rule type, but they differ only in the contents of `trigger_metadata`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CreateAutoModerationRule {
    /// The name (up to 100 characters).
    pub name: String,
    pub event_type: AutoModerationEventType,
    pub trigger_type: AutoModerationTriggerType,
    /// The trigger settings (required for `DEFAULT_KEYWORD_LIST` and `USER_PROFILE`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub trigger_metadata: Option<AutoModerationTriggerMetadata>,
    /// The actions (1-5).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub actions: Option<Vec<AutoModerationAction>>,
    /// Whether to enable it (`false` if omitted).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub enabled: Option<bool>,
    /// Roles that are exempt (up to 20).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub exempt_roles: Option<Vec<RoleId>>,
    /// Channels that are exempt (up to 50).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub exempt_channels: Option<Vec<ChannelId>>,
}

/// Edits a rule (`PATCH /guilds/{id}/auto-moderation/rules/{id}`). Fields not set stay unchanged.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct EditAutoModerationRule {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub event_type: Option<AutoModerationEventType>,
    /// In the spec, but cannot be changed according to the official docs.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub trigger_type: Option<AutoModerationTriggerType>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub trigger_metadata: Option<AutoModerationTriggerMetadata>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub actions: Option<Vec<AutoModerationAction>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub enabled: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub exempt_roles: Option<Vec<RoleId>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub exempt_channels: Option<Vec<ChannelId>>,
}

/// A rule triggered and an action was taken (the Gateway's `AUTO_MODERATION_ACTION_EXECUTION`).
///
/// Not in the spec. Fields come from the official docs (developers/events/gateway-events.mdx).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AutoModerationActionExecution {
    pub guild_id: GuildId,
    /// The action taken.
    pub action: AutoModerationAction,
    pub rule_id: AutoModerationRuleId,
    pub rule_trigger_type: AutoModerationTriggerType,
    /// The user who wrote the content that triggered it.
    pub user_id: UserId,
    /// The channel where the content was written.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub channel_id: Option<ChannelId>,
    /// The message with the content (absent when it was blocked, or when it is not a message).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message_id: Option<MessageId>,
    /// The alert message posted by the action (only for `FLAG_TO_CHANNEL`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub alert_system_message_id: Option<MessageId>,
    /// The content written (requires the `MESSAGE_CONTENT` intent; empty without it).
    #[serde(default)]
    pub content: String,
    /// The word configured in the rule that triggered.
    pub matched_keyword: Option<String>,
    /// The part of the content that triggered (requires the `MESSAGE_CONTENT` intent).
    pub matched_content: Option<String>,
}

int_enum! {
    /// What a rule checks (the name in the official docs is in parentheses).
    pub enum AutoModerationTriggerType: u8 {
        /// Configured words (`KEYWORD`; up to 6 per server).
        Keyword = 1,
        /// Content that looks like spam (`SPAM`; up to 1).
        MlSpam = 3,
        /// Word sets provided by Discord (`KEYWORD_PRESET`; up to 1).
        DefaultKeywordList = 4,
        /// Too many mentions (`MENTION_SPAM`; up to 1).
        MentionSpam = 5,
        /// Words in member profiles (`MEMBER_PROFILE`; up to 1).
        UserProfile = 6,
    }
}

int_enum! {
    /// In which situations a rule checks (the name in the official docs is in parentheses).
    pub enum AutoModerationEventType: u8 {
        /// When a message is sent or edited (`MESSAGE_SEND`).
        MessageSend = 1,
        /// When a member joins or updates their profile (`MEMBER_UPDATE`).
        GuildMemberJoinOrUpdate = 2,
    }
}

int_enum! {
    /// A word set provided by Discord.
    pub enum AutoModerationKeywordPreset: u8 {
        /// Profanity.
        Profanity = 1,
        /// Sexual content.
        SexualContent = 2,
        /// Slurs.
        Slurs = 3,
    }
}

int_enum! {
    /// The type of an action (the name in the official docs is in parentheses).
    pub enum AutoModerationActionType: u8 {
        /// Blocks the message (`BLOCK_MESSAGE`).
        BlockMessage = 1,
        /// Reports the content to a channel (`SEND_ALERT_MESSAGE`).
        FlagToChannel = 2,
        /// Times out the member (`TIMEOUT`; only for `KEYWORD` and `MENTION_SPAM` rules).
        UserCommunicationDisabled = 3,
        /// Blocks the member from using text, voice, and so on (`BLOCK_MEMBER_INTERACTION`).
        QuarantineUser = 4,
    }
}
