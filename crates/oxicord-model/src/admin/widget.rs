//! Server widgets (Guild Widget in developers/resources/guild.mdx).

use serde::{Deserialize, Serialize};

use crate::{ChannelId, GuildId, Nullable};

/// Widget settings (`GET` / `PATCH /guilds/{id}/widget`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct WidgetSettings {
    pub enabled: bool,
    /// The channel the widget invites to.
    pub channel_id: Option<ChannelId>,
}

/// Edits widget settings (`PATCH /guilds/{id}/widget`; a type without a name in the spec).
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct EditWidgetSettings {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub enabled: Option<bool>,
    /// The channel to invite to (null removes it).
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub channel_id: Nullable<ChannelId>,
}

/// A widget (`GET /guilds/{id}/widget.json`). Can be fetched without authentication.
///
/// Members' `id`, `discriminator`, and `avatar` are anonymized.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Widget {
    pub id: GuildId,
    /// The name (2-100 characters).
    pub name: String,
    /// The invite URL (when there is a channel to invite to).
    pub instant_invite: Option<String>,
    /// Voice and stage channels that @everyone can join.
    pub channels: Vec<WidgetChannel>,
    /// Online members (up to 100).
    pub members: Vec<WidgetMember>,
    /// The number of online members.
    pub presence_count: u32,
}

/// A widget channel.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WidgetChannel {
    pub id: ChannelId,
    pub name: String,
    pub position: i32,
}

/// A widget member.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WidgetMember {
    /// An anonymized number (`"0"`, `"1"`, ...; not the real user ID).
    pub id: String,
    pub username: String,
    /// Anonymized; always `0000`.
    pub discriminator: WidgetDiscriminator,
    /// Anonymized; always null.
    pub avatar: Option<String>,
    /// The online status (`online`, `idle`, `dnd`).
    pub status: String,
    /// The URL of the avatar image.
    pub avatar_url: String,
    /// The activity (only the name).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub activity: Option<WidgetActivity>,
    /// Whether the member is deafened in the server (when in voice).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub deaf: Option<bool>,
    /// Whether the member is muted in the server (when in voice).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mute: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub self_deaf: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub self_mute: Option<bool>,
    /// Whether the member lacks permission to speak (stages).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub suppress: Option<bool>,
    /// The voice channel the member is in.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub channel_id: Option<ChannelId>,
}

/// The activity of a widget member.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WidgetActivity {
    pub name: String,
}

str_enum! {
    /// The discriminator of a widget member (anonymized; always `0000`).
    pub enum WidgetDiscriminator {
        Zeroes = "0000",
    }
}

str_enum! {
    /// The style of the widget image (`GET /guilds/{id}/widget.png?style=`).
    pub enum WidgetStyle {
        /// The Discord icon and the number of online members (the default).
        Shield = "shield",
        /// A large image: the server icon, name, and member count, with "POWERED BY DISCORD" below.
        Banner1 = "banner1",
        /// A small image: the server icon, name, and member count, with the Discord logo on the right.
        Banner2 = "banner2",
        /// A large image with the Discord logo at the bottom left and "Chat Now" at the bottom right.
        Banner3 = "banner3",
        /// A large Discord logo at the top and a "JOIN MY SERVER" button at the bottom.
        Banner4 = "banner4",
    }
}
