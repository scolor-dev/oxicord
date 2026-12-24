//! Guild roles.

use std::collections::HashMap;

use oxicord_model::{EditRole, GuildId, Role, RoleId, UpdateRolePosition};

use crate::route::route;
use crate::{Body, Request, Route};

/// `GET /guilds/{guild_id}/roles`: Lists the guild's roles.
#[derive(Debug, Clone, Copy)]
pub struct ListGuildRoles {
    pub guild_id: GuildId,
}

impl ListGuildRoles {
    #[must_use]
    pub fn new(guild_id: GuildId) -> Self {
        Self { guild_id }
    }
}

impl Request for ListGuildRoles {
    type Response = Vec<Role>;

    fn route(&self) -> Route {
        route!(GET "/guilds/{guild_id}/roles", guild_id = self.guild_id)
    }
}

/// `POST /guilds/{guild_id}/roles`: Creates a role (requires `MANAGE_ROLES`).
#[derive(Debug, Clone)]
pub struct CreateGuildRole {
    pub guild_id: GuildId,
    pub body: EditRole,
    pub reason: Option<String>,
}

impl CreateGuildRole {
    #[must_use]
    pub fn new(guild_id: GuildId, body: EditRole) -> Self {
        Self {
            guild_id,
            body,
            reason: None,
        }
    }
}

audit_log_reason!(CreateGuildRole);

impl Request for CreateGuildRole {
    type Response = Role;

    fn route(&self) -> Route {
        route!(POST "/guilds/{guild_id}/roles", guild_id = self.guild_id)
    }

    fn body(&self) -> Result<Body, serde_json::Error> {
        Body::json(&self.body)
    }

    fn audit_log_reason(&self) -> Option<&str> {
        self.reason.as_deref()
    }
}

/// `PATCH /guilds/{guild_id}/roles`: Updates the order of roles (requires `MANAGE_ROLES`). Returns
/// all roles.
#[derive(Debug, Clone)]
pub struct BulkUpdateGuildRoles {
    pub guild_id: GuildId,
    pub body: Vec<UpdateRolePosition>,
    pub reason: Option<String>,
}

impl BulkUpdateGuildRoles {
    #[must_use]
    pub fn new(guild_id: GuildId, body: Vec<UpdateRolePosition>) -> Self {
        Self {
            guild_id,
            body,
            reason: None,
        }
    }
}

audit_log_reason!(BulkUpdateGuildRoles);

impl Request for BulkUpdateGuildRoles {
    type Response = Vec<Role>;

    fn route(&self) -> Route {
        route!(PATCH "/guilds/{guild_id}/roles", guild_id = self.guild_id)
    }

    fn body(&self) -> Result<Body, serde_json::Error> {
        Body::json(&self.body)
    }

    fn audit_log_reason(&self) -> Option<&str> {
        self.reason.as_deref()
    }
}

/// `GET /guilds/{guild_id}/roles/member-counts`: Gets the member count of each role
/// (`@everyone` is not included).
#[derive(Debug, Clone, Copy)]
pub struct GuildRoleMemberCounts {
    pub guild_id: GuildId,
}

impl GuildRoleMemberCounts {
    #[must_use]
    pub fn new(guild_id: GuildId) -> Self {
        Self { guild_id }
    }
}

impl Request for GuildRoleMemberCounts {
    type Response = HashMap<RoleId, u32>;

    fn route(&self) -> Route {
        route!(GET "/guilds/{guild_id}/roles/member-counts", guild_id = self.guild_id)
    }
}

/// `GET /guilds/{guild_id}/roles/{role_id}`: Gets a role.
#[derive(Debug, Clone, Copy)]
pub struct GetGuildRole {
    pub guild_id: GuildId,
    pub role_id: RoleId,
}

impl GetGuildRole {
    #[must_use]
    pub fn new(guild_id: GuildId, role_id: RoleId) -> Self {
        Self { guild_id, role_id }
    }
}

impl Request for GetGuildRole {
    type Response = Role;

    fn route(&self) -> Route {
        route!(
            GET "/guilds/{guild_id}/roles/{role_id}",
            guild_id = self.guild_id,
            role_id = self.role_id,
        )
    }
}

/// `PATCH /guilds/{guild_id}/roles/{role_id}`: Updates a role (requires `MANAGE_ROLES`).
#[derive(Debug, Clone)]
pub struct UpdateGuildRole {
    pub guild_id: GuildId,
    pub role_id: RoleId,
    pub body: EditRole,
    pub reason: Option<String>,
}

impl UpdateGuildRole {
    #[must_use]
    pub fn new(guild_id: GuildId, role_id: RoleId, body: EditRole) -> Self {
        Self {
            guild_id,
            role_id,
            body,
            reason: None,
        }
    }
}

audit_log_reason!(UpdateGuildRole);

impl Request for UpdateGuildRole {
    type Response = Role;

    fn route(&self) -> Route {
        route!(
            PATCH "/guilds/{guild_id}/roles/{role_id}",
            guild_id = self.guild_id,
            role_id = self.role_id,
        )
    }

    fn body(&self) -> Result<Body, serde_json::Error> {
        Body::json(&self.body)
    }

    fn audit_log_reason(&self) -> Option<&str> {
        self.reason.as_deref()
    }
}

/// `DELETE /guilds/{guild_id}/roles/{role_id}`: Deletes a role (requires `MANAGE_ROLES`).
#[derive(Debug, Clone)]
pub struct DeleteGuildRole {
    pub guild_id: GuildId,
    pub role_id: RoleId,
    pub reason: Option<String>,
}

impl DeleteGuildRole {
    #[must_use]
    pub fn new(guild_id: GuildId, role_id: RoleId) -> Self {
        Self {
            guild_id,
            role_id,
            reason: None,
        }
    }
}

audit_log_reason!(DeleteGuildRole);

impl Request for DeleteGuildRole {
    type Response = ();

    fn route(&self) -> Route {
        route!(
            DELETE "/guilds/{guild_id}/roles/{role_id}",
            guild_id = self.guild_id,
            role_id = self.role_id,
        )
    }

    fn audit_log_reason(&self) -> Option<&str> {
        self.reason.as_deref()
    }
}
