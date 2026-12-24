//! Bulk removal (pruning) of inactive members.

use oxicord_model::{BeginPrune, GuildId, PruneCount, RoleId};

use crate::route::route;
use crate::{Body, Query, Request, Route};

/// `GET /guilds/{guild_id}/prune`: Counts how many members a prune would remove
/// (requires `MANAGE_GUILD` and `KICK_MEMBERS`).
#[derive(Debug, Clone)]
pub struct PreviewPruneGuild {
    pub guild_id: GuildId,
    /// Number of days of inactivity to count (1-30, default 7).
    pub days: Option<u8>,
    /// Roles to include (if omitted, members with roles are not counted).
    pub include_roles: Option<Vec<RoleId>>,
}

impl PreviewPruneGuild {
    #[must_use]
    pub fn new(guild_id: GuildId) -> Self {
        Self {
            guild_id,
            days: None,
            include_roles: None,
        }
    }
}

optional_setters!(PreviewPruneGuild {
    days: u8,
    include_roles: Vec<RoleId>,
});

impl Request for PreviewPruneGuild {
    type Response = PruneCount;

    fn route(&self) -> Route {
        route!(GET "/guilds/{guild_id}/prune", guild_id = self.guild_id)
    }

    fn query(&self, query: &mut Query) {
        query.push("days", &self.days);
        // In the official docs, this is a single comma-separated value
        query.push_joined("include_roles", self.include_roles.as_deref());
    }
}

/// `POST /guilds/{guild_id}/prune`: Removes inactive members in bulk
/// (requires `MANAGE_GUILD` and `KICK_MEMBERS`).
#[derive(Debug, Clone)]
pub struct PruneGuild {
    pub guild_id: GuildId,
    pub body: BeginPrune,
    pub reason: Option<String>,
}

impl PruneGuild {
    #[must_use]
    pub fn new(guild_id: GuildId, body: BeginPrune) -> Self {
        Self {
            guild_id,
            body,
            reason: None,
        }
    }
}

audit_log_reason!(PruneGuild);

impl Request for PruneGuild {
    type Response = PruneCount;

    fn route(&self) -> Route {
        route!(POST "/guilds/{guild_id}/prune", guild_id = self.guild_id)
    }

    fn body(&self) -> Result<Body, serde_json::Error> {
        Body::json(&self.body)
    }

    fn audit_log_reason(&self) -> Option<&str> {
        self.reason.as_deref()
    }
}
