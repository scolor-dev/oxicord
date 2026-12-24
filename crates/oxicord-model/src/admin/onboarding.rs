//! Onboarding (Guild Onboarding in developers/resources/guild.mdx).

use serde::{Deserialize, Serialize};

use crate::{
    ChannelId, EmojiId, GuildId, OnboardingPromptId, OnboardingPromptOptionId, PartialEmoji, RoleId,
};

/// A server's onboarding (`GET` / `PUT /guilds/{id}/onboarding`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Onboarding {
    pub guild_id: GuildId,
    /// The prompts shown in onboarding and in "Channels & Roles".
    pub prompts: Vec<OnboardingPrompt>,
    /// The channels members are added to by default.
    pub default_channel_ids: Vec<ChannelId>,
    pub enabled: bool,
    /// How the requirements for enabling it are counted (not in the official docs' example).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mode: Option<OnboardingMode>,
}

/// An onboarding prompt. The same type is used for receiving and sending.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct OnboardingPrompt {
    pub id: OnboardingPromptId,
    /// `MULTIPLE_CHOICE` if omitted when sending.
    #[serde(rename = "type")]
    pub kind: OnboardingPromptType,
    /// The options (1-50 when sending).
    pub options: Vec<OnboardingPromptOption>,
    /// The title (1-100 characters when sending).
    pub title: String,
    /// Whether only one option can be selected.
    #[serde(default)]
    pub single_select: bool,
    /// Whether an answer is required before finishing onboarding.
    #[serde(default)]
    pub required: bool,
    /// Whether it is shown in onboarding (if `false`, it is shown only in "Channels & Roles").
    #[serde(default)]
    pub in_onboarding: bool,
}

/// An option of an onboarding prompt. The same type is used for receiving and sending.
///
/// When received, the emoji is in `emoji`. When sending, use `emoji_id`, `emoji_name`, and
/// `emoji_animated`.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct OnboardingPromptOption {
    /// Always present when received. Omitted when sending a new option.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<OnboardingPromptOptionId>,
    /// The title (1-50 characters when sending).
    pub title: String,
    /// The description (up to 100 characters when sending).
    pub description: Option<String>,
    /// The emoji (when received).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub emoji: Option<PartialEmoji>,
    /// A custom emoji (when sending).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub emoji_id: Option<EmojiId>,
    /// A Unicode emoji, or the name of a custom emoji (when sending).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub emoji_name: Option<String>,
    /// Whether the emoji is animated (when sending).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub emoji_animated: Option<bool>,
    /// The roles given to users who select it (up to 50).
    #[serde(default)]
    pub role_ids: Vec<RoleId>,
    /// The channels users who select it are added to (up to 50).
    #[serde(default)]
    pub channel_ids: Vec<ChannelId>,
}

/// Edits onboarding (`PUT /guilds/{id}/onboarding`). Fields not set stay unchanged.
///
/// To enable it, at least 7 default channels are required, and @everyone must be able to send
/// messages in at least 5 of them.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct EditOnboarding {
    /// The prompts (up to 15).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub prompts: Option<Vec<OnboardingPrompt>>,
    /// The channels members are added to by default (up to 500).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub default_channel_ids: Option<Vec<ChannelId>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub enabled: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mode: Option<OnboardingMode>,
}

int_enum! {
    /// How the requirements for enabling onboarding are counted.
    pub enum OnboardingMode: u8 {
        /// Counts only default channels.
        OnboardingDefault = 0,
        /// Counts default channels and prompts.
        OnboardingAdvanced = 1,
    }
}

int_enum! {
    /// The format of an onboarding prompt.
    pub enum OnboardingPromptType: u8 {
        /// A list of options.
        MultipleChoice = 0,
        /// A dropdown.
        Dropdown = 1,
    }
}
