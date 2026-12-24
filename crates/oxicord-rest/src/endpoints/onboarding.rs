//! Guild onboarding.

use oxicord_model::{EditOnboarding, GuildId, Onboarding};

use crate::route::route;
use crate::{Body, Request, Route};

/// `GET /guilds/{guild_id}/onboarding`: Gets the onboarding settings.
#[derive(Debug, Clone, Copy)]
pub struct GetGuildsOnboarding {
    pub guild_id: GuildId,
}

impl GetGuildsOnboarding {
    #[must_use]
    pub fn new(guild_id: GuildId) -> Self {
        Self { guild_id }
    }
}

impl Request for GetGuildsOnboarding {
    type Response = Onboarding;

    fn route(&self) -> Route {
        route!(GET "/guilds/{guild_id}/onboarding", guild_id = self.guild_id)
    }
}

/// `PUT /guilds/{guild_id}/onboarding`: Updates onboarding (requires `MANAGE_GUILD` and
/// `MANAGE_ROLES`).
#[derive(Debug, Clone)]
pub struct PutGuildsOnboarding {
    pub guild_id: GuildId,
    pub body: EditOnboarding,
    pub reason: Option<String>,
}

impl PutGuildsOnboarding {
    #[must_use]
    pub fn new(guild_id: GuildId, body: EditOnboarding) -> Self {
        Self {
            guild_id,
            body,
            reason: None,
        }
    }
}

audit_log_reason!(PutGuildsOnboarding);

impl Request for PutGuildsOnboarding {
    type Response = Onboarding;

    fn route(&self) -> Route {
        route!(PUT "/guilds/{guild_id}/onboarding", guild_id = self.guild_id)
    }

    fn body(&self) -> Result<Body, serde_json::Error> {
        Body::json(&self.body)
    }

    fn audit_log_reason(&self) -> Option<&str> {
        self.reason.as_deref()
    }
}
