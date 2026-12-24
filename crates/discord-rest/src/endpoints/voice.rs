//! ボイスの地域と、ボイスの状態。

use discord_model::{self as model, GuildId, UserId, VoiceRegion, VoiceState};

use crate::route::route;
use crate::{Body, Request, Route};

/// `GET /voice/regions`: ボイスの地域の一覧。
#[derive(Debug, Clone, Copy)]
pub struct ListVoiceRegions;

impl Request for ListVoiceRegions {
    type Response = Vec<VoiceRegion>;

    fn route(&self) -> Route {
        route!(GET "/voice/regions")
    }
}

/// `GET /guilds/{guild_id}/regions`: サーバーで使えるボイスの地域。
#[derive(Debug, Clone, Copy)]
pub struct ListGuildVoiceRegions {
    pub guild_id: GuildId,
}

impl ListGuildVoiceRegions {
    #[must_use]
    pub fn new(guild_id: GuildId) -> Self {
        Self { guild_id }
    }
}

impl Request for ListGuildVoiceRegions {
    type Response = Vec<VoiceRegion>;

    fn route(&self) -> Route {
        route!(GET "/guilds/{guild_id}/regions", guild_id = self.guild_id)
    }
}

/// `GET /guilds/{guild_id}/voice-states/@me`: 自分のボイスの状態。
#[derive(Debug, Clone, Copy)]
pub struct GetSelfVoiceState {
    pub guild_id: GuildId,
}

impl GetSelfVoiceState {
    #[must_use]
    pub fn new(guild_id: GuildId) -> Self {
        Self { guild_id }
    }
}

impl Request for GetSelfVoiceState {
    type Response = VoiceState;

    fn route(&self) -> Route {
        route!(GET "/guilds/{guild_id}/voice-states/@me", guild_id = self.guild_id)
    }
}

/// `PATCH /guilds/{guild_id}/voice-states/@me`: ステージでの自分の状態 (話す権限・
/// 発言のリクエスト) を変える。
#[derive(Debug, Clone)]
pub struct UpdateSelfVoiceState {
    pub guild_id: GuildId,
    pub body: model::UpdateVoiceState,
}

impl UpdateSelfVoiceState {
    #[must_use]
    pub fn new(guild_id: GuildId, body: model::UpdateVoiceState) -> Self {
        Self { guild_id, body }
    }
}

impl Request for UpdateSelfVoiceState {
    type Response = ();

    fn route(&self) -> Route {
        route!(PATCH "/guilds/{guild_id}/voice-states/@me", guild_id = self.guild_id)
    }

    fn body(&self) -> Result<Body, serde_json::Error> {
        Body::json(&self.body)
    }
}

/// `GET /guilds/{guild_id}/voice-states/{user_id}`: ユーザーのボイスの状態。
#[derive(Debug, Clone, Copy)]
pub struct GetVoiceState {
    pub guild_id: GuildId,
    pub user_id: UserId,
}

impl GetVoiceState {
    #[must_use]
    pub fn new(guild_id: GuildId, user_id: UserId) -> Self {
        Self { guild_id, user_id }
    }
}

impl Request for GetVoiceState {
    type Response = VoiceState;

    fn route(&self) -> Route {
        route!(
            GET "/guilds/{guild_id}/voice-states/{user_id}",
            guild_id = self.guild_id,
            user_id = self.user_id,
        )
    }
}

/// `PATCH /guilds/{guild_id}/voice-states/{user_id}`: ステージでのほかの人の状態
/// (話す権限) を変える (`MUTE_MEMBERS`)。`request_to_speak_timestamp` は使えない。
#[derive(Debug, Clone)]
pub struct UpdateVoiceState {
    pub guild_id: GuildId,
    pub user_id: UserId,
    pub body: model::UpdateVoiceState,
}

impl UpdateVoiceState {
    #[must_use]
    pub fn new(guild_id: GuildId, user_id: UserId, body: model::UpdateVoiceState) -> Self {
        Self {
            guild_id,
            user_id,
            body,
        }
    }
}

impl Request for UpdateVoiceState {
    type Response = ();

    fn route(&self) -> Route {
        route!(
            PATCH "/guilds/{guild_id}/voice-states/{user_id}",
            guild_id = self.guild_id,
            user_id = self.user_id,
        )
    }

    fn body(&self) -> Result<Body, serde_json::Error> {
        Body::json(&self.body)
    }
}
