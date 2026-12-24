//! Bodies for sending and editing messages.

use serde::{Deserialize, Serialize};

use crate::{
    AttachmentId, Component, CreatePoll, Embed, MessageFlags, MessageId, MessageReference, Nonce,
    Nullable, RoleId, SharedClientTheme, StickerId, UserId,
};

/// Sends a message (`POST /channels/{id}/messages`).
///
/// Also used for the first message of a forum or media channel thread (`message_reference`, `nonce`,
/// `enforce_nonce`, and `tts` cannot be used) and for lobby messages.
///
/// One of `content`, `embeds`, `sticker_ids`, `components`, files, `poll`, or `shared_client_theme`
/// is required (for a forward, `message_reference` alone is enough).
/// With `IS_COMPONENTS_V2` in `flags`, use only `components`.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct CreateMessage {
    /// The content (up to 2000 characters).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub content: Option<String>,
    /// A value for confirming the message was sent. The same value appears in `MESSAGE_CREATE`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub nonce: Option<Nonce>,
    /// If `true` and a message was recently sent with the same `nonce`, returns it instead of creating a new one.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub enforce_nonce: Option<bool>,
    /// Whether it is a text-to-speech message.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tts: Option<bool>,
    /// Embeds (up to 10 `rich` embeds; up to 6000 characters in total).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub embeds: Option<Vec<Embed>>,
    /// Who mentions notify. If omitted, all mentions notify.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub allowed_mentions: Option<AllowedMentions>,
    /// The original message when replying or forwarding.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message_reference: Option<MessageReference>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub components: Option<Vec<Component>>,
    /// Guild stickers (up to 3).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sticker_ids: Option<Vec<StickerId>>,
    /// Attachment info (matched with the files sent as `multipart/form-data`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub attachments: Option<Vec<AttachmentRequest>>,
    /// Flags (only `SUPPRESS_EMBEDS`, `SUPPRESS_NOTIFICATIONS`, `IS_VOICE_MESSAGE`, and
    /// `IS_COMPONENTS_V2`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub flags: Option<MessageFlags>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub poll: Option<CreatePoll>,
    /// The client theme to share.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub shared_client_theme: Option<SharedClientTheme>,
}

/// Edits a message (`PATCH /channels/{id}/messages/{id}`).
///
/// The author can change `content`, `embeds`, `flags`, and `components`. Others can change only
/// `flags`, with `MANAGE_MESSAGES`.
/// When adding `IS_COMPONENTS_V2` to `flags`, set `content` and `poll` to null and
/// make `embeds` and `sticker_ids` empty.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct EditMessage {
    /// The content (up to 2000 characters). Null removes it.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub content: Nullable<String>,
    /// Embeds. An empty list removes them.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub embeds: Option<Vec<Embed>>,
    /// Flags (only `SUPPRESS_EMBEDS` and `IS_COMPONENTS_V2`). Send the existing flags too.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub flags: Option<MessageFlags>,
    /// Who mentions notify.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub allowed_mentions: Option<AllowedMentions>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub components: Option<Vec<Component>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sticker_ids: Option<Vec<StickerId>>,
    /// All attachments, both kept and new (ones not listed here are removed).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub attachments: Option<Vec<AttachmentRequest>>,
    /// The poll. Send null when adding `IS_COMPONENTS_V2` (not in the `OpenAPI` spec; only in the official docs).
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub poll: Nullable<CreatePoll>,
}

/// Who mentions notify.
///
/// Putting the same kind in both `parse` and `users` (or `roles`) is an error.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct AllowedMentions {
    /// The kinds of mentions parsed from the content. If empty, no mention notifies.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub parse: Option<Vec<AllowedMentionType>>,
    /// Users to notify (up to 100).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub users: Option<Vec<UserId>>,
    /// Roles to notify (up to 100).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub roles: Option<Vec<RoleId>>,
    /// For a reply, whether to notify the author of the replied-to message (`false` if omitted).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub replied_user: Option<bool>,
}

impl AllowedMentions {
    /// No mention notifies.
    #[must_use]
    pub fn none() -> Self {
        Self {
            parse: Some(Vec::new()),
            ..Self::default()
        }
    }
}

str_enum! {
    /// The kind of mention parsed from the content.
    pub enum AllowedMentionType {
        /// User mentions.
        Users = "users",
        /// Role mentions.
        Roles = "roles",
        /// @everyone and @here.
        Everyone = "everyone",
    }
}

/// Info for an attachment to send or keep.
///
/// For a new file, set `id` to the `n` of `files[n]`. For a file kept on edit, set it to that attachment's ID.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AttachmentRequest {
    pub id: AttachmentId,
    /// The file name.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub filename: Option<String>,
    /// The file title.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    /// The description (alt text; up to 1024 characters).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// The duration of audio or video (seconds; required for voice messages).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub duration_secs: Option<f64>,
    /// The waveform (base64; required for voice messages).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub waveform: Option<String>,
    /// Whether it is a spoiler (blurred).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_spoiler: Option<bool>,
}

/// Deletes messages in bulk (`POST /channels/{id}/messages/bulk-delete`).
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct BulkDeleteMessageIds {
    /// The messages to delete (2-100; ones older than 14 days cannot be deleted).
    pub messages: Vec<MessageId>,
}
