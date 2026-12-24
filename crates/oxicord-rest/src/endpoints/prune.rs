//! 動きのないメンバーの一括の除外。

use oxicord_model::{BeginPrune, GuildId, PruneCount, RoleId};

use crate::route::route;
use crate::{Body, Query, Request, Route};

/// `GET /guilds/{guild_id}/prune`: 一括で外すと何人外れるかを数える
/// (`MANAGE_GUILD` と `KICK_MEMBERS`)。
#[derive(Debug, Clone)]
pub struct PreviewPruneGuild {
    pub guild_id: GuildId,
    /// 何日動きのない人を数えるか (1-30。既定は 7)。
    pub days: Option<u8>,
    /// 対象に含めるロール (省くとロールのある人は数えない)。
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
        // 公式ドキュメントでは、カンマで繋いだ 1 つの値
        query.push_joined("include_roles", self.include_roles.as_deref());
    }
}

/// `POST /guilds/{guild_id}/prune`: 動きのないメンバーを一括で外す
/// (`MANAGE_GUILD` と `KICK_MEMBERS`)。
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
