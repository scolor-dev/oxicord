//! Embeds.

use serde::{Deserialize, Serialize};

use crate::{Component, Timestamp};

/// An embed. Both received ones and sent ones (only `rich`).
///
/// When sending, `type`, `provider`, `video`, and the images' `height`, `width`, and `proxy_url` cannot
/// be set (they are ignored if sent).
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct Embed {
    /// The type. Always `rich` when sending.
    #[serde(rename = "type", skip_serializing_if = "Option::is_none")]
    pub kind: Option<EmbedType>,
    /// The title (up to 256 characters).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    /// The description (up to 4096 characters).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
    /// The timestamp of the content.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub timestamp: Option<Timestamp>,
    /// The color (0xRRGGBB).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub color: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub footer: Option<EmbedFooter>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub image: Option<EmbedMedia>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub thumbnail: Option<EmbedMedia>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub video: Option<EmbedMedia>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub audio: Option<EmbedAudio>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub provider: Option<EmbedProvider>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub author: Option<EmbedAuthor>,
    /// Fields (up to 25).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub fields: Vec<EmbedField>,
    /// An embed built from components (only for the `components` type; its content is a `Container`).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub components: Vec<Component>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub flags: Option<EmbedFlags>,
}

str_enum! {
    /// The type of an embed.
    ///
    /// Values are from the official docs (Embed Types in developers/resources/message.mdx).
    pub enum EmbedType {
        /// A regular embed built from fields (sent embeds are always this).
        Rich = "rich",
        /// An image.
        Image = "image",
        /// A video.
        Video = "video",
        /// Audio (playable inline).
        Audio = "audio",
        /// A GIF shown as a video.
        Gifv = "gifv",
        /// An article.
        Article = "article",
        /// A link.
        Link = "link",
        /// Poll results (the fields hold the results).
        PollResult = "poll_result",
        /// A link preview built from components.
        Components = "components",
    }
}

flags! {
    /// Embed flags.
    ///
    /// Bits are from the official docs (Embed Flags in developers/resources/message.mdx).
    pub struct EmbedFlags: u64 {
        /// Flagged as explicit by Discord's scan.
        const CONTAINS_EXPLICIT_CONTENT = 1 << 4;
        /// An embed in place of a reply to an activity card.
        const IS_CONTENT_INVENTORY_ENTRY = 1 << 5;
        /// Flagged as gore by Discord's scan.
        const CONTAINS_GORE_CONTENT = 1 << 6;
        /// Flagged as self-harm by Discord's scan.
        const CONTAINS_SELF_HARM_CONTENT = 1 << 7;
    }
}

/// An embed image, thumbnail, or video.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct EmbedMedia {
    /// The source URL (http(s) or `attachment://<filename>`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
    /// The proxied URL.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub proxy_url: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub height: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub width: Option<u32>,
    /// The media type.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub content_type: Option<String>,
    /// A placeholder image (thumbhash).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub placeholder: Option<String>,
    /// The version of `placeholder`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub placeholder_version: Option<u32>,
    /// The description (alt text).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub flags: Option<EmbedMediaFlags>,
    /// Whether it is an animated image (only when sending; not in the official docs).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_animated: Option<bool>,
}

flags! {
    /// Embed image and video flags.
    ///
    /// Bits are from the official docs (Embed Media Flags in developers/resources/message.mdx).
    pub struct EmbedMediaFlags: u64 {
        /// An animated image.
        const IS_ANIMATED = 1 << 5;
    }
}

/// Embed audio.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct EmbedAudio {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
    /// The proxied URL.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub proxy_url: Option<String>,
    /// The media type.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub content_type: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
}

/// The embed provider.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct EmbedProvider {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
}

/// The embed author.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct EmbedAuthor {
    /// The name (up to 256 characters).
    #[serde(default)]
    pub name: String,
    /// http(s) only.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
    /// The icon URL (http(s) or `attachment://<filename>`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub icon_url: Option<String>,
    /// The proxied icon URL.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub proxy_icon_url: Option<String>,
}

/// The embed footer.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct EmbedFooter {
    /// The text (up to 2048 characters).
    #[serde(default)]
    pub text: String,
    /// The icon URL (http(s) or `attachment://<filename>`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub icon_url: Option<String>,
    /// The proxied icon URL.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub proxy_icon_url: Option<String>,
}

/// An embed field.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct EmbedField {
    /// The name (up to 256 characters).
    pub name: String,
    /// The value (up to 1024 characters).
    pub value: String,
    /// Whether it is displayed inline.
    #[serde(default)]
    pub inline: bool,
}
