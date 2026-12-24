//! Attachments.

use serde::{Deserialize, Serialize};

use crate::{Application, AttachmentId, Timestamp, User};

/// An attachment.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Attachment {
    pub id: AttachmentId,
    /// The file name.
    pub filename: String,
    /// The file title.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    /// The description (alt text; up to 1024 characters).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// The media type (such as `image/png`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub content_type: Option<String>,
    /// The size (bytes).
    pub size: u64,
    pub url: String,
    /// The proxied URL (only for images, videos, and audio).
    pub proxy_url: String,
    /// The height of an image or video.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub height: Option<u32>,
    /// The width of an image or video.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub width: Option<u32>,
    /// A placeholder image for an image or video (thumbhash).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub placeholder: Option<String>,
    /// The version of `placeholder`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub placeholder_version: Option<u32>,
    /// Whether the attachment is ephemeral and removed after a while (ones on a message stay as long as the message exists).
    #[serde(default, skip_serializing_if = "crate::serde_helpers::is_false")]
    pub ephemeral: bool,
    /// The duration of audio or video (seconds). Used for voice messages.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub duration_secs: Option<f64>,
    /// The waveform (one byte per sample, base64-encoded). Used for voice messages.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub waveform: Option<String>,
    #[serde(default)]
    pub flags: AttachmentFlags,
    /// For a clip, the users who were in the stream.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub clip_participants: Vec<User>,
    /// For a clip, when it was created.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub clip_created_at: Option<Timestamp>,
    /// For a clip, the application being streamed (if known).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub application: Option<Application>,
}

flags! {
    /// Attachment flags.
    ///
    /// Bits are from the official docs (Attachment Flags in developers/resources/message.mdx).
    pub struct AttachmentFlags: u64 {
        /// A stream clip.
        const IS_CLIP = 1 << 0;
        /// A thumbnail of a media channel thread (shown in the list, not in the message).
        const IS_THUMBNAIL = 1 << 1;
        /// Edited with the mobile remix feature (deprecated).
        const IS_REMIX = 1 << 2;
        /// A spoiler (blurred until clicked).
        const IS_SPOILER = 1 << 3;
        /// Flagged as explicit by Discord's scan.
        const CONTAINS_EXPLICIT_CONTENT = 1 << 4;
        /// An animated image.
        const IS_ANIMATED = 1 << 5;
        /// Flagged as gore by Discord's scan.
        const CONTAINS_GORE_CONTENT = 1 << 6;
        /// Flagged as self-harm by Discord's scan.
        const CONTAINS_SELF_HARM_CONTENT = 1 << 7;
    }
}

/// A file uploaded for an activity (`POST /applications/{id}/attachment`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ActivitiesAttachment {
    pub attachment: Attachment,
}
