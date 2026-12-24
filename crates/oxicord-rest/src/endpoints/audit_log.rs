//! Guild audit logs.

use oxicord_model::{AuditLog, AuditLogEntryId, AuditLogEvent, GenericId, GuildId, UserId};

use crate::route::route;
use crate::{Query, Request, Route};

/// `GET /guilds/{guild_id}/audit-logs`: Lists audit log entries (requires `VIEW_AUDIT_LOG`).
#[derive(Debug, Clone, Copy)]
pub struct ListGuildAuditLogEntries {
    pub guild_id: GuildId,
    /// The user who performed the action.
    pub user_id: Option<UserId>,
    /// The target of the action (user, channel, role, and so on).
    pub target_id: Option<GenericId>,
    /// The type of action.
    pub action_type: Option<AuditLogEvent>,
    /// Entries before this ID.
    pub before: Option<AuditLogEntryId>,
    /// Entries after this ID.
    pub after: Option<AuditLogEntryId>,
    /// Number of results (1-100, default 50).
    pub limit: Option<u32>,
}

impl ListGuildAuditLogEntries {
    #[must_use]
    pub fn new(guild_id: GuildId) -> Self {
        Self {
            guild_id,
            user_id: None,
            target_id: None,
            action_type: None,
            before: None,
            after: None,
            limit: None,
        }
    }
}

optional_setters!(ListGuildAuditLogEntries {
    user_id: UserId,
    target_id: GenericId,
    action_type: AuditLogEvent,
    before: AuditLogEntryId,
    after: AuditLogEntryId,
    limit: u32,
});

impl Request for ListGuildAuditLogEntries {
    type Response = AuditLog;

    fn route(&self) -> Route {
        route!(GET "/guilds/{guild_id}/audit-logs", guild_id = self.guild_id)
    }

    fn query(&self, query: &mut Query) {
        query.push("user_id", &self.user_id);
        query.push("target_id", &self.target_id);
        query.push("action_type", &self.action_type);
        query.push("before", &self.before);
        query.push("after", &self.after);
        query.push("limit", &self.limit);
    }
}
