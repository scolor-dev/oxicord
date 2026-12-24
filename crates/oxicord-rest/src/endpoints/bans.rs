//! Guild bans.

use oxicord_model::{
    Ban, BulkBan, BulkBanResult, CreateBan, GuildId, IncidentsData, UpdateIncidentActions, UserId,
};

use crate::route::route;
use crate::{Body, Query, Request, Route};

/// `GET /guilds/{guild_id}/bans`: Lists banned users (ordered by user ID; requires `BAN_MEMBERS`).
#[derive(Debug, Clone, Copy)]
pub struct ListGuildBans {
    pub guild_id: GuildId,
    /// Number of results (1-1000, default 1000).
    pub limit: Option<u32>,
    /// Users before this ID.
    pub before: Option<UserId>,
    /// Users after this ID.
    pub after: Option<UserId>,
}

impl ListGuildBans {
    #[must_use]
    pub fn new(guild_id: GuildId) -> Self {
        Self {
            guild_id,
            limit: None,
            before: None,
            after: None,
        }
    }
}

optional_setters!(ListGuildBans {
    limit: u32,
    before: UserId,
    after: UserId,
});

impl Request for ListGuildBans {
    type Response = Vec<Ban>;

    fn route(&self) -> Route {
        route!(GET "/guilds/{guild_id}/bans", guild_id = self.guild_id)
    }

    fn query(&self, query: &mut Query) {
        query.push("limit", &self.limit);
        query.push("before", &self.before);
        query.push("after", &self.after);
    }
}

/// `GET /guilds/{guild_id}/bans/{user_id}`: Gets a user's ban (requires `BAN_MEMBERS`).
#[derive(Debug, Clone, Copy)]
pub struct GetGuildBan {
    pub guild_id: GuildId,
    pub user_id: UserId,
}

impl GetGuildBan {
    #[must_use]
    pub fn new(guild_id: GuildId, user_id: UserId) -> Self {
        Self { guild_id, user_id }
    }
}

impl Request for GetGuildBan {
    type Response = Ban;

    fn route(&self) -> Route {
        route!(
            GET "/guilds/{guild_id}/bans/{user_id}",
            guild_id = self.guild_id,
            user_id = self.user_id,
        )
    }
}

/// `PUT /guilds/{guild_id}/bans/{user_id}`: Bans a user (requires `BAN_MEMBERS`).
#[derive(Debug, Clone)]
pub struct BanUserFromGuild {
    pub guild_id: GuildId,
    pub user_id: UserId,
    pub body: CreateBan,
    pub reason: Option<String>,
}

impl BanUserFromGuild {
    #[must_use]
    pub fn new(guild_id: GuildId, user_id: UserId, body: CreateBan) -> Self {
        Self {
            guild_id,
            user_id,
            body,
            reason: None,
        }
    }
}

audit_log_reason!(BanUserFromGuild);

impl Request for BanUserFromGuild {
    type Response = ();

    fn route(&self) -> Route {
        route!(
            PUT "/guilds/{guild_id}/bans/{user_id}",
            guild_id = self.guild_id,
            user_id = self.user_id,
        )
    }

    fn body(&self) -> Result<Body, serde_json::Error> {
        Body::json(&self.body)
    }

    fn audit_log_reason(&self) -> Option<&str> {
        self.reason.as_deref()
    }
}

/// `DELETE /guilds/{guild_id}/bans/{user_id}`: Removes a ban (requires `BAN_MEMBERS`).
#[derive(Debug, Clone)]
pub struct UnbanUserFromGuild {
    pub guild_id: GuildId,
    pub user_id: UserId,
    pub reason: Option<String>,
}

impl UnbanUserFromGuild {
    #[must_use]
    pub fn new(guild_id: GuildId, user_id: UserId) -> Self {
        Self {
            guild_id,
            user_id,
            reason: None,
        }
    }
}

audit_log_reason!(UnbanUserFromGuild);

impl Request for UnbanUserFromGuild {
    type Response = ();

    fn route(&self) -> Route {
        route!(
            DELETE "/guilds/{guild_id}/bans/{user_id}",
            guild_id = self.guild_id,
            user_id = self.user_id,
        )
    }

    fn audit_log_reason(&self) -> Option<&str> {
        self.reason.as_deref()
    }
}

/// `POST /guilds/{guild_id}/bulk-ban`: Bans users in bulk (up to 200; requires `BAN_MEMBERS` and
/// `MANAGE_GUILD`).
#[derive(Debug, Clone)]
pub struct BulkBanUsersFromGuild {
    pub guild_id: GuildId,
    pub body: BulkBan,
    pub reason: Option<String>,
}

impl BulkBanUsersFromGuild {
    #[must_use]
    pub fn new(guild_id: GuildId, body: BulkBan) -> Self {
        Self {
            guild_id,
            body,
            reason: None,
        }
    }
}

audit_log_reason!(BulkBanUsersFromGuild);

impl Request for BulkBanUsersFromGuild {
    type Response = BulkBanResult;

    fn route(&self) -> Route {
        route!(POST "/guilds/{guild_id}/bulk-ban", guild_id = self.guild_id)
    }

    fn body(&self) -> Result<Body, serde_json::Error> {
        Body::json(&self.body)
    }

    fn audit_log_reason(&self) -> Option<&str> {
        self.reason.as_deref()
    }
}

/// `PUT /guilds/{guild_id}/incident-actions`: Temporarily pauses invites or DMs, or lifts the
/// pause.
#[derive(Debug, Clone)]
pub struct UpdateGuildIncidentActions {
    pub guild_id: GuildId,
    pub body: UpdateIncidentActions,
}

impl UpdateGuildIncidentActions {
    #[must_use]
    pub fn new(guild_id: GuildId, body: UpdateIncidentActions) -> Self {
        Self { guild_id, body }
    }
}

impl Request for UpdateGuildIncidentActions {
    type Response = IncidentsData;

    fn route(&self) -> Route {
        route!(PUT "/guilds/{guild_id}/incident-actions", guild_id = self.guild_id)
    }

    fn body(&self) -> Result<Body, serde_json::Error> {
        Body::json(&self.body)
    }
}
