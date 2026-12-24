//! サウンドボード (developers/resources/soundboard.mdx)。

use serde::{Deserialize, Serialize};

use crate::{EmojiId, GuildId, Nullable, SoundboardSoundId, User};

/// サウンドボードの音。
///
/// `GET /guilds/{id}/soundboard-sounds` などと `GET /soundboard-default-sounds` (既定の音。
/// `guild_id` と `user` はない)、Gateway の `GUILD_SOUNDBOARD_SOUND_*` で届く。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SoundboardSound {
    pub name: String,
    pub sound_id: SoundboardSoundId,
    /// 音量 (0-1)。
    pub volume: f64,
    /// カスタム絵文字。
    pub emoji_id: Option<EmojiId>,
    /// Unicode の絵文字。
    pub emoji_name: Option<String>,
    /// 音のあるサーバー (既定の音にはない)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub guild_id: Option<GuildId>,
    /// 使えるか (ブーストが減ると `false` になることがある)。
    #[serde(default = "crate::serde_helpers::default_true")]
    pub available: bool,
    /// 作った人 (`CREATE_GUILD_EXPRESSIONS` か `MANAGE_GUILD_EXPRESSIONS` があるとき)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub user: Option<User>,
}

/// サーバーのサウンドボードの音の一覧 (`GET /guilds/{id}/soundboard-sounds`)。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SoundboardSounds {
    pub items: Vec<SoundboardSound>,
}

/// 音を足す (`POST /guilds/{id}/soundboard-sounds`)。
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct CreateSoundboardSound {
    /// 名前 (2-32 文字)。
    pub name: String,
    /// 音 (mp3 か ogg の data URI)。
    pub sound: String,
    /// 音量 (0-1。省くと 1)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub volume: Option<f64>,
    /// カスタム絵文字。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub emoji_id: Option<EmojiId>,
    /// Unicode の絵文字。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub emoji_name: Option<String>,
}

/// 音を変える (`PATCH /guilds/{id}/soundboard-sounds/{id}`)。入れなかった項目はそのまま。
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct EditSoundboardSound {
    /// 名前 (2-32 文字)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// 音量 (0-1)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub volume: Option<f64>,
    /// カスタム絵文字 (null で外す)。
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub emoji_id: Nullable<EmojiId>,
    /// Unicode の絵文字 (null で外す)。
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub emoji_name: Nullable<String>,
}

/// 音を鳴らす (`POST /channels/{id}/send-soundboard-sound`)。
///
/// 自分がそのボイスチャンネルにいて、`SPEAK` と `USE_SOUNDBOARD` が要る
/// (ほかのサーバーの音は `USE_EXTERNAL_SOUNDS` も)。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct SendSoundboardSound {
    pub sound_id: SoundboardSoundId,
    /// 音のあるサーバー (ほかのサーバーの音を鳴らすときは要る)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source_guild_id: Option<GuildId>,
}
