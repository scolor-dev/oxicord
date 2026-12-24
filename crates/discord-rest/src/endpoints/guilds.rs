//! サーバー (`/guilds/{guild_id}`) そのものの情報と設定。

use discord_model::{
    self as model, ComputedPermissions, Guild, GuildId, GuildPreview, RoleId, UserId,
};

use crate::route::route;
use crate::{Body, Query, Request, Route};

/// `GET /guilds/{guild_id}`: サーバーの情報。
#[derive(Debug, Clone, Copy)]
pub struct GetGuild {
    pub guild_id: GuildId,
    /// メンバー数とオンライン数の概算を入れるか。
    pub with_counts: Option<bool>,
}

impl GetGuild {
    #[must_use]
    pub fn new(guild_id: GuildId) -> Self {
        Self {
            guild_id,
            with_counts: None,
        }
    }
}

optional_setters!(GetGuild { with_counts: bool });

impl Request for GetGuild {
    type Response = Guild;

    fn route(&self) -> Route {
        route!(GET "/guilds/{guild_id}", guild_id = self.guild_id)
    }

    fn query(&self, query: &mut Query) {
        query.push("with_counts", &self.with_counts);
    }
}

/// `PATCH /guilds/{guild_id}`: サーバーの設定を変える (`MANAGE_GUILD`)。
#[derive(Debug, Clone)]
pub struct UpdateGuild {
    pub guild_id: GuildId,
    pub body: model::UpdateGuild,
    pub reason: Option<String>,
}

impl UpdateGuild {
    #[must_use]
    pub fn new(guild_id: GuildId, body: model::UpdateGuild) -> Self {
        Self {
            guild_id,
            body,
            reason: None,
        }
    }
}

audit_log_reason!(UpdateGuild);

impl Request for UpdateGuild {
    type Response = Guild;

    fn route(&self) -> Route {
        route!(PATCH "/guilds/{guild_id}", guild_id = self.guild_id)
    }

    fn body(&self) -> Result<Body, serde_json::Error> {
        Body::json(&self.body)
    }

    fn audit_log_reason(&self) -> Option<&str> {
        self.reason.as_deref()
    }
}

/// `GET /guilds/{guild_id}/preview`: サーバーの概要 (入っていなくても、公開サーバーなら見られる)。
#[derive(Debug, Clone, Copy)]
pub struct GetGuildPreview {
    pub guild_id: GuildId,
}

impl GetGuildPreview {
    #[must_use]
    pub fn new(guild_id: GuildId) -> Self {
        Self { guild_id }
    }
}

impl Request for GetGuildPreview {
    type Response = GuildPreview;

    fn route(&self) -> Route {
        route!(GET "/guilds/{guild_id}/preview", guild_id = self.guild_id)
    }
}

/// `GET /guilds/{guild_id}/permissions/member/{user_id}`: メンバーのサーバーでの権限。
#[derive(Debug, Clone, Copy)]
pub struct GetGuildMemberPermissions {
    pub guild_id: GuildId,
    pub user_id: UserId,
}

impl GetGuildMemberPermissions {
    #[must_use]
    pub fn new(guild_id: GuildId, user_id: UserId) -> Self {
        Self { guild_id, user_id }
    }
}

impl Request for GetGuildMemberPermissions {
    type Response = ComputedPermissions;

    fn route(&self) -> Route {
        route!(
            GET "/guilds/{guild_id}/permissions/member/{user_id}",
            guild_id = self.guild_id,
            user_id = self.user_id,
        )
    }
}

/// `GET /guilds/{guild_id}/permissions/role/{role_id}`: ロールのサーバーでの権限。
#[derive(Debug, Clone, Copy)]
pub struct GetGuildRolePermissions {
    pub guild_id: GuildId,
    pub role_id: RoleId,
}

impl GetGuildRolePermissions {
    #[must_use]
    pub fn new(guild_id: GuildId, role_id: RoleId) -> Self {
        Self { guild_id, role_id }
    }
}

impl Request for GetGuildRolePermissions {
    type Response = ComputedPermissions;

    fn route(&self) -> Route {
        route!(
            GET "/guilds/{guild_id}/permissions/role/{role_id}",
            guild_id = self.guild_id,
            role_id = self.role_id,
        )
    }
}
