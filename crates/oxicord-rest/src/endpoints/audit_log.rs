//! サーバーの監査ログ。

use oxicord_model::{AuditLog, AuditLogEntryId, AuditLogEvent, GenericId, GuildId, UserId};

use crate::route::route;
use crate::{Query, Request, Route};

/// `GET /guilds/{guild_id}/audit-logs`: 監査ログ (`VIEW_AUDIT_LOG`)。
#[derive(Debug, Clone, Copy)]
pub struct ListGuildAuditLogEntries {
    pub guild_id: GuildId,
    /// 操作した人。
    pub user_id: Option<UserId>,
    /// 操作の対象 (ユーザー・チャンネル・ロールなど)。
    pub target_id: Option<GenericId>,
    /// 操作の種類。
    pub action_type: Option<AuditLogEvent>,
    /// この ID より前の記録。
    pub before: Option<AuditLogEntryId>,
    /// この ID より後の記録。
    pub after: Option<AuditLogEntryId>,
    /// 件数 (1-100。既定は 50)。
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
