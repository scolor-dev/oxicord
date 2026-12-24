//! The welcome screen (Welcome Screen in developers/resources/guild.mdx) and
//! the home settings for new members (the server guide; only in the spec).

use serde::{Deserialize, Serialize};

use crate::{ChannelId, EmojiId, GuildId, Nullable, PartialEmoji, UserId};

/// A welcome screen (`GET /guilds/{id}/welcome-screen`, and `welcome_screen` of an invite's server).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WelcomeScreen {
    /// The server description shown on the welcome screen.
    pub description: Option<String>,
    /// The channels shown on the welcome screen (up to 5).
    pub welcome_channels: Vec<WelcomeScreenChannel>,
}

/// A channel shown on the welcome screen. The same type is used for receiving and sending.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WelcomeScreenChannel {
    pub channel_id: ChannelId,
    /// The description of the channel (1-50 characters when sending).
    pub description: String,
    /// A custom emoji.
    pub emoji_id: Option<EmojiId>,
    /// The name of a custom emoji, or a Unicode emoji (null if there is no emoji).
    pub emoji_name: Option<String>,
}

/// Edits the welcome screen (`PATCH /guilds/{id}/welcome-screen`). Fields not set stay unchanged.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct EditWelcomeScreen {
    /// Whether to enable it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub enabled: Option<bool>,
    /// The channels to show (up to 5).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub welcome_channels: Option<Vec<WelcomeScreenChannel>>,
    /// The server description (up to 140 characters; null clears it).
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub description: Nullable<String>,
}

/// The home settings for new members (`GET /guilds/{id}/new-member-welcome`; only in the spec).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GuildHomeSettings {
    pub guild_id: GuildId,
    pub enabled: bool,
    /// The welcome message.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub welcome_message: Option<WelcomeMessage>,
    /// The actions new members are asked to take.
    #[serde(default)]
    pub new_member_actions: Vec<NewMemberAction>,
    /// Helpful channels.
    #[serde(default)]
    pub resource_channels: Vec<ResourceChannel>,
}

/// A welcome message (only in the spec).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WelcomeMessage {
    /// The users shown as its authors.
    pub author_ids: Vec<UserId>,
    pub message: String,
}

/// An action new members are asked to take (only in the spec).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NewMemberAction {
    pub channel_id: ChannelId,
    pub action_type: NewMemberActionType,
    pub title: String,
    pub description: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub emoji: Option<PartialEmoji>,
    /// The hash of the icon image.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub icon: Option<String>,
}

int_enum! {
    /// The type of action new members are asked to take (only in the spec).
    pub enum NewMemberActionType: u8 {
        /// View a channel.
        View = 0,
        /// Talk in a channel.
        Talk = 1,
    }
}

/// A helpful channel (only in the spec).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ResourceChannel {
    pub channel_id: ChannelId,
    pub title: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub emoji: Option<PartialEmoji>,
    /// The hash of the icon image.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub icon: Option<String>,
    pub description: String,
}
