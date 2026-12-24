//! Auto moderation rules.

use oxicord_model::{
    self as model, AutoModerationRule, AutoModerationRuleId, EditAutoModerationRule, GuildId,
};

use crate::route::route;
use crate::{Body, Request, Route};

/// `GET /guilds/{guild_id}/auto-moderation/rules`: Lists auto moderation rules (requires
/// `MANAGE_GUILD`).
#[derive(Debug, Clone, Copy)]
pub struct ListAutoModerationRules {
    pub guild_id: GuildId,
}

impl ListAutoModerationRules {
    #[must_use]
    pub fn new(guild_id: GuildId) -> Self {
        Self { guild_id }
    }
}

impl Request for ListAutoModerationRules {
    type Response = Vec<AutoModerationRule>;

    fn route(&self) -> Route {
        route!(GET "/guilds/{guild_id}/auto-moderation/rules", guild_id = self.guild_id)
    }
}

/// `GET /guilds/{guild_id}/auto-moderation/rules/{rule_id}`: Gets a rule (requires `MANAGE_GUILD`).
#[derive(Debug, Clone, Copy)]
pub struct GetAutoModerationRule {
    pub guild_id: GuildId,
    pub rule_id: AutoModerationRuleId,
}

impl GetAutoModerationRule {
    #[must_use]
    pub fn new(guild_id: GuildId, rule_id: AutoModerationRuleId) -> Self {
        Self { guild_id, rule_id }
    }
}

impl Request for GetAutoModerationRule {
    type Response = AutoModerationRule;

    fn route(&self) -> Route {
        route!(
            GET "/guilds/{guild_id}/auto-moderation/rules/{rule_id}",
            guild_id = self.guild_id,
            rule_id = self.rule_id,
        )
    }
}

/// `POST /guilds/{guild_id}/auto-moderation/rules`: Creates a rule (requires `MANAGE_GUILD`).
#[derive(Debug, Clone)]
pub struct CreateAutoModerationRule {
    pub guild_id: GuildId,
    pub body: model::CreateAutoModerationRule,
    pub reason: Option<String>,
}

impl CreateAutoModerationRule {
    #[must_use]
    pub fn new(guild_id: GuildId, body: model::CreateAutoModerationRule) -> Self {
        Self {
            guild_id,
            body,
            reason: None,
        }
    }
}

audit_log_reason!(CreateAutoModerationRule);

impl Request for CreateAutoModerationRule {
    type Response = AutoModerationRule;

    fn route(&self) -> Route {
        route!(POST "/guilds/{guild_id}/auto-moderation/rules", guild_id = self.guild_id)
    }

    fn body(&self) -> Result<Body, serde_json::Error> {
        Body::json(&self.body)
    }

    fn audit_log_reason(&self) -> Option<&str> {
        self.reason.as_deref()
    }
}

/// `PATCH /guilds/{guild_id}/auto-moderation/rules/{rule_id}`: Updates a rule (requires
/// `MANAGE_GUILD`).
#[derive(Debug, Clone)]
pub struct UpdateAutoModerationRule {
    pub guild_id: GuildId,
    pub rule_id: AutoModerationRuleId,
    pub body: EditAutoModerationRule,
    pub reason: Option<String>,
}

impl UpdateAutoModerationRule {
    #[must_use]
    pub fn new(
        guild_id: GuildId,
        rule_id: AutoModerationRuleId,
        body: EditAutoModerationRule,
    ) -> Self {
        Self {
            guild_id,
            rule_id,
            body,
            reason: None,
        }
    }
}

audit_log_reason!(UpdateAutoModerationRule);

impl Request for UpdateAutoModerationRule {
    type Response = AutoModerationRule;

    fn route(&self) -> Route {
        route!(
            PATCH "/guilds/{guild_id}/auto-moderation/rules/{rule_id}",
            guild_id = self.guild_id,
            rule_id = self.rule_id,
        )
    }

    fn body(&self) -> Result<Body, serde_json::Error> {
        Body::json(&self.body)
    }

    fn audit_log_reason(&self) -> Option<&str> {
        self.reason.as_deref()
    }
}

/// `DELETE /guilds/{guild_id}/auto-moderation/rules/{rule_id}`: Deletes a rule (requires
/// `MANAGE_GUILD`).
#[derive(Debug, Clone)]
pub struct DeleteAutoModerationRule {
    pub guild_id: GuildId,
    pub rule_id: AutoModerationRuleId,
    pub reason: Option<String>,
}

impl DeleteAutoModerationRule {
    #[must_use]
    pub fn new(guild_id: GuildId, rule_id: AutoModerationRuleId) -> Self {
        Self {
            guild_id,
            rule_id,
            reason: None,
        }
    }
}

audit_log_reason!(DeleteAutoModerationRule);

impl Request for DeleteAutoModerationRule {
    type Response = ();

    fn route(&self) -> Route {
        route!(
            DELETE "/guilds/{guild_id}/auto-moderation/rules/{rule_id}",
            guild_id = self.guild_id,
            rule_id = self.rule_id,
        )
    }

    fn audit_log_reason(&self) -> Option<&str> {
        self.reason.as_deref()
    }
}
