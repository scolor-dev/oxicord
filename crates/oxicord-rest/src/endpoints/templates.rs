//! Guild templates.

use oxicord_model::{self as model, GuildId, GuildTemplate};

use crate::request::percent_encode;
use crate::route::route;
use crate::{Body, Request, Route};

/// `GET /guilds/templates/{code}`: Gets a template.
#[derive(Debug, Clone)]
pub struct GetGuildTemplate {
    pub code: String,
}

impl GetGuildTemplate {
    #[must_use]
    pub fn new(code: impl Into<String>) -> Self {
        Self { code: code.into() }
    }
}

impl Request for GetGuildTemplate {
    type Response = GuildTemplate;

    fn route(&self) -> Route {
        route!(GET "/guilds/templates/{code}", code = percent_encode(&self.code))
    }
}

/// `GET /guilds/{guild_id}/templates`: Lists the guild's templates (requires `MANAGE_GUILD`).
#[derive(Debug, Clone, Copy)]
pub struct ListGuildTemplates {
    pub guild_id: GuildId,
}

impl ListGuildTemplates {
    #[must_use]
    pub fn new(guild_id: GuildId) -> Self {
        Self { guild_id }
    }
}

impl Request for ListGuildTemplates {
    type Response = Vec<GuildTemplate>;

    fn route(&self) -> Route {
        route!(GET "/guilds/{guild_id}/templates", guild_id = self.guild_id)
    }
}

/// `POST /guilds/{guild_id}/templates`: Creates a template from the guild (requires
/// `MANAGE_GUILD`).
#[derive(Debug, Clone)]
pub struct CreateGuildTemplate {
    pub guild_id: GuildId,
    pub body: model::CreateGuildTemplate,
}

impl CreateGuildTemplate {
    #[must_use]
    pub fn new(guild_id: GuildId, body: model::CreateGuildTemplate) -> Self {
        Self { guild_id, body }
    }
}

impl Request for CreateGuildTemplate {
    type Response = GuildTemplate;

    fn route(&self) -> Route {
        route!(POST "/guilds/{guild_id}/templates", guild_id = self.guild_id)
    }

    fn body(&self) -> Result<Body, serde_json::Error> {
        Body::json(&self.body)
    }
}

/// `PUT /guilds/{guild_id}/templates/{code}`: Syncs a template to the guild's current state
/// (requires `MANAGE_GUILD`).
#[derive(Debug, Clone)]
pub struct SyncGuildTemplate {
    pub guild_id: GuildId,
    pub code: String,
}

impl SyncGuildTemplate {
    #[must_use]
    pub fn new(guild_id: GuildId, code: impl Into<String>) -> Self {
        Self {
            guild_id,
            code: code.into(),
        }
    }
}

impl Request for SyncGuildTemplate {
    type Response = GuildTemplate;

    fn route(&self) -> Route {
        route!(
            PUT "/guilds/{guild_id}/templates/{code}",
            guild_id = self.guild_id,
            code = percent_encode(&self.code),
        )
    }
}

/// `PATCH /guilds/{guild_id}/templates/{code}`: Updates a template's name and description (requires
/// `MANAGE_GUILD`).
#[derive(Debug, Clone)]
pub struct UpdateGuildTemplate {
    pub guild_id: GuildId,
    pub code: String,
    pub body: model::EditGuildTemplate,
}

impl UpdateGuildTemplate {
    #[must_use]
    pub fn new(guild_id: GuildId, code: impl Into<String>, body: model::EditGuildTemplate) -> Self {
        Self {
            guild_id,
            code: code.into(),
            body,
        }
    }
}

impl Request for UpdateGuildTemplate {
    type Response = GuildTemplate;

    fn route(&self) -> Route {
        route!(
            PATCH "/guilds/{guild_id}/templates/{code}",
            guild_id = self.guild_id,
            code = percent_encode(&self.code),
        )
    }

    fn body(&self) -> Result<Body, serde_json::Error> {
        Body::json(&self.body)
    }
}

/// `DELETE /guilds/{guild_id}/templates/{code}`: Deletes a template (requires `MANAGE_GUILD`).
/// Returns the deleted template.
#[derive(Debug, Clone)]
pub struct DeleteGuildTemplate {
    pub guild_id: GuildId,
    pub code: String,
}

impl DeleteGuildTemplate {
    #[must_use]
    pub fn new(guild_id: GuildId, code: impl Into<String>) -> Self {
        Self {
            guild_id,
            code: code.into(),
        }
    }
}

impl Request for DeleteGuildTemplate {
    type Response = GuildTemplate;

    fn route(&self) -> Route {
        route!(
            DELETE "/guilds/{guild_id}/templates/{code}",
            guild_id = self.guild_id,
            code = percent_encode(&self.code),
        )
    }
}
