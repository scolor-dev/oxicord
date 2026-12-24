//! Soundboard sounds.

use oxicord_model::{
    self as model, ChannelId, CreateSoundboardSound, EditSoundboardSound, GuildId, SoundboardSound,
    SoundboardSoundId, SoundboardSounds,
};

use crate::route::route;
use crate::{Body, Request, Route};

/// `POST /channels/{channel_id}/send-soundboard-sound`: Plays a sound in a voice channel
/// (the current user must be in that channel; requires `SPEAK` and `USE_SOUNDBOARD`).
#[derive(Debug, Clone, Copy)]
pub struct SendSoundboardSound {
    pub channel_id: ChannelId,
    pub body: model::SendSoundboardSound,
}

impl SendSoundboardSound {
    #[must_use]
    pub fn new(channel_id: ChannelId, body: model::SendSoundboardSound) -> Self {
        Self { channel_id, body }
    }
}

impl Request for SendSoundboardSound {
    type Response = ();

    fn route(&self) -> Route {
        route!(
            POST "/channels/{channel_id}/send-soundboard-sound",
            channel_id = self.channel_id,
        )
    }

    fn body(&self) -> Result<Body, serde_json::Error> {
        Body::json(&self.body)
    }
}

/// `GET /soundboard-default-sounds`: Lists the default sounds.
#[derive(Debug, Clone, Copy)]
pub struct GetSoundboardDefaultSounds;

impl Request for GetSoundboardDefaultSounds {
    type Response = Vec<SoundboardSound>;

    fn route(&self) -> Route {
        route!(GET "/soundboard-default-sounds")
    }
}

/// `GET /guilds/{guild_id}/soundboard-sounds`: Lists the guild's sounds.
#[derive(Debug, Clone, Copy)]
pub struct ListGuildSoundboardSounds {
    pub guild_id: GuildId,
}

impl ListGuildSoundboardSounds {
    #[must_use]
    pub fn new(guild_id: GuildId) -> Self {
        Self { guild_id }
    }
}

impl Request for ListGuildSoundboardSounds {
    type Response = SoundboardSounds;

    fn route(&self) -> Route {
        route!(GET "/guilds/{guild_id}/soundboard-sounds", guild_id = self.guild_id)
    }
}

/// `POST /guilds/{guild_id}/soundboard-sounds`: Adds a sound to the guild (requires
/// `CREATE_GUILD_EXPRESSIONS`).
#[derive(Debug, Clone)]
pub struct CreateGuildSoundboardSound {
    pub guild_id: GuildId,
    pub body: CreateSoundboardSound,
    pub reason: Option<String>,
}

impl CreateGuildSoundboardSound {
    #[must_use]
    pub fn new(guild_id: GuildId, body: CreateSoundboardSound) -> Self {
        Self {
            guild_id,
            body,
            reason: None,
        }
    }
}

audit_log_reason!(CreateGuildSoundboardSound);

impl Request for CreateGuildSoundboardSound {
    type Response = SoundboardSound;

    fn route(&self) -> Route {
        route!(POST "/guilds/{guild_id}/soundboard-sounds", guild_id = self.guild_id)
    }

    fn body(&self) -> Result<Body, serde_json::Error> {
        Body::json(&self.body)
    }

    fn audit_log_reason(&self) -> Option<&str> {
        self.reason.as_deref()
    }
}

/// `GET /guilds/{guild_id}/soundboard-sounds/{sound_id}`: Gets a guild sound.
#[derive(Debug, Clone, Copy)]
pub struct GetGuildSoundboardSound {
    pub guild_id: GuildId,
    pub sound_id: SoundboardSoundId,
}

impl GetGuildSoundboardSound {
    #[must_use]
    pub fn new(guild_id: GuildId, sound_id: SoundboardSoundId) -> Self {
        Self { guild_id, sound_id }
    }
}

impl Request for GetGuildSoundboardSound {
    type Response = SoundboardSound;

    fn route(&self) -> Route {
        route!(
            GET "/guilds/{guild_id}/soundboard-sounds/{sound_id}",
            guild_id = self.guild_id,
            sound_id = self.sound_id,
        )
    }
}

/// `PATCH /guilds/{guild_id}/soundboard-sounds/{sound_id}`: Updates a sound's name, volume, and
/// emoji.
#[derive(Debug, Clone)]
pub struct UpdateGuildSoundboardSound {
    pub guild_id: GuildId,
    pub sound_id: SoundboardSoundId,
    pub body: EditSoundboardSound,
    pub reason: Option<String>,
}

impl UpdateGuildSoundboardSound {
    #[must_use]
    pub fn new(guild_id: GuildId, sound_id: SoundboardSoundId, body: EditSoundboardSound) -> Self {
        Self {
            guild_id,
            sound_id,
            body,
            reason: None,
        }
    }
}

audit_log_reason!(UpdateGuildSoundboardSound);

impl Request for UpdateGuildSoundboardSound {
    type Response = SoundboardSound;

    fn route(&self) -> Route {
        route!(
            PATCH "/guilds/{guild_id}/soundboard-sounds/{sound_id}",
            guild_id = self.guild_id,
            sound_id = self.sound_id,
        )
    }

    fn body(&self) -> Result<Body, serde_json::Error> {
        Body::json(&self.body)
    }

    fn audit_log_reason(&self) -> Option<&str> {
        self.reason.as_deref()
    }
}

/// `DELETE /guilds/{guild_id}/soundboard-sounds/{sound_id}`: Deletes a sound.
#[derive(Debug, Clone)]
pub struct DeleteGuildSoundboardSound {
    pub guild_id: GuildId,
    pub sound_id: SoundboardSoundId,
    pub reason: Option<String>,
}

impl DeleteGuildSoundboardSound {
    #[must_use]
    pub fn new(guild_id: GuildId, sound_id: SoundboardSoundId) -> Self {
        Self {
            guild_id,
            sound_id,
            reason: None,
        }
    }
}

audit_log_reason!(DeleteGuildSoundboardSound);

impl Request for DeleteGuildSoundboardSound {
    type Response = ();

    fn route(&self) -> Route {
        route!(
            DELETE "/guilds/{guild_id}/soundboard-sounds/{sound_id}",
            guild_id = self.guild_id,
            sound_id = self.sound_id,
        )
    }

    fn audit_log_reason(&self) -> Option<&str> {
        self.reason.as_deref()
    }
}
