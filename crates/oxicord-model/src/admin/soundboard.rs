//! The soundboard (developers/resources/soundboard.mdx).

use serde::{Deserialize, Serialize};

use crate::{EmojiId, GuildId, Nullable, SoundboardSoundId, User};

/// A soundboard sound.
///
/// Delivered by `GET /guilds/{id}/soundboard-sounds` and similar endpoints, `GET /soundboard-default-sounds` (default sounds;
/// without `guild_id` and `user`), and the Gateway's `GUILD_SOUNDBOARD_SOUND_*`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SoundboardSound {
    pub name: String,
    pub sound_id: SoundboardSoundId,
    /// The volume (0-1).
    pub volume: f64,
    /// A custom emoji.
    pub emoji_id: Option<EmojiId>,
    /// A Unicode emoji.
    pub emoji_name: Option<String>,
    /// The server the sound belongs to (absent for default sounds).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub guild_id: Option<GuildId>,
    /// Whether it is usable (may become `false` when boosts are lost).
    #[serde(default = "crate::serde_helpers::default_true")]
    pub available: bool,
    /// The creator (with `CREATE_GUILD_EXPRESSIONS` or `MANAGE_GUILD_EXPRESSIONS`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub user: Option<User>,
}

/// A list of a server's soundboard sounds (`GET /guilds/{id}/soundboard-sounds`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SoundboardSounds {
    pub items: Vec<SoundboardSound>,
}

/// Adds a sound (`POST /guilds/{id}/soundboard-sounds`).
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct CreateSoundboardSound {
    /// The name (2-32 characters).
    pub name: String,
    /// The sound (a data URI of mp3 or ogg).
    pub sound: String,
    /// The volume (0-1; 1 if omitted).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub volume: Option<f64>,
    /// A custom emoji.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub emoji_id: Option<EmojiId>,
    /// A Unicode emoji.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub emoji_name: Option<String>,
}

/// Edits a sound (`PATCH /guilds/{id}/soundboard-sounds/{id}`). Fields not set stay unchanged.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct EditSoundboardSound {
    /// The name (2-32 characters).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// The volume (0-1).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub volume: Option<f64>,
    /// A custom emoji (null removes it).
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub emoji_id: Nullable<EmojiId>,
    /// A Unicode emoji (null removes it).
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub emoji_name: Nullable<String>,
}

/// Plays a sound (`POST /channels/{id}/send-soundboard-sound`).
///
/// The bot must be in that voice channel and needs `SPEAK` and `USE_SOUNDBOARD`
/// (and also `USE_EXTERNAL_SOUNDS` for sounds from other servers).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct SendSoundboardSound {
    pub sound_id: SoundboardSoundId,
    /// The server the sound belongs to (required when playing a sound from another server).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source_guild_id: Option<GuildId>,
}
