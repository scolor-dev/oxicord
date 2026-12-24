//! サーバーの連携。

use discord_model::{GuildId, Integration, IntegrationId};

use crate::route::route;
use crate::{Request, Route};

/// `GET /guilds/{guild_id}/integrations`: サーバーの連携 (50 個まで。`MANAGE_GUILD`)。
#[derive(Debug, Clone, Copy)]
pub struct ListGuildIntegrations {
    pub guild_id: GuildId,
}

impl ListGuildIntegrations {
    #[must_use]
    pub fn new(guild_id: GuildId) -> Self {
        Self { guild_id }
    }
}

impl Request for ListGuildIntegrations {
    type Response = Vec<Integration>;

    fn route(&self) -> Route {
        route!(GET "/guilds/{guild_id}/integrations", guild_id = self.guild_id)
    }
}

/// `DELETE /guilds/{guild_id}/integrations/{integration_id}`: 連携を外す
/// (bot なら bot も抜ける。`MANAGE_GUILD`)。
#[derive(Debug, Clone)]
pub struct DeleteGuildIntegration {
    pub guild_id: GuildId,
    pub integration_id: IntegrationId,
    pub reason: Option<String>,
}

impl DeleteGuildIntegration {
    #[must_use]
    pub fn new(guild_id: GuildId, integration_id: IntegrationId) -> Self {
        Self {
            guild_id,
            integration_id,
            reason: None,
        }
    }
}

audit_log_reason!(DeleteGuildIntegration);

impl Request for DeleteGuildIntegration {
    type Response = ();

    fn route(&self) -> Route {
        route!(
            DELETE "/guilds/{guild_id}/integrations/{integration_id}",
            guild_id = self.guild_id,
            integration_id = self.integration_id,
        )
    }

    fn audit_log_reason(&self) -> Option<&str> {
        self.reason.as_deref()
    }
}
