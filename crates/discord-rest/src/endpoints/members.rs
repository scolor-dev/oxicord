//! サーバーのメンバー。

use discord_model::{
    self as model, EditCurrentMember, EditCurrentUserNick, EditMember, GuildId, Member, RoleId,
    UserId,
};

use crate::route::route;
use crate::{Body, Query, Request, Route};

/// `GET /guilds/{guild_id}/members`: サーバーのメンバー (ID 順。`GUILD_MEMBERS` の intent が要る)。
#[derive(Debug, Clone, Copy)]
pub struct ListGuildMembers {
    pub guild_id: GuildId,
    /// 件数 (1-1000。既定は 1)。
    pub limit: Option<u32>,
    /// この ID より後のユーザー。
    pub after: Option<UserId>,
}

impl ListGuildMembers {
    #[must_use]
    pub fn new(guild_id: GuildId) -> Self {
        Self {
            guild_id,
            limit: None,
            after: None,
        }
    }
}

optional_setters!(ListGuildMembers {
    limit: u32,
    after: UserId,
});

impl Request for ListGuildMembers {
    type Response = Vec<Member>;

    fn route(&self) -> Route {
        route!(GET "/guilds/{guild_id}/members", guild_id = self.guild_id)
    }

    fn query(&self, query: &mut Query) {
        query.push("limit", &self.limit);
        query.push("after", &self.after);
    }
}

/// `GET /guilds/{guild_id}/members/search`: ユーザー名・ニックネームの先頭が一致するメンバー。
#[derive(Debug, Clone)]
pub struct SearchGuildMembers {
    pub guild_id: GuildId,
    /// 名前の先頭。
    pub query: String,
    /// 件数 (1-1000。既定は 1)。
    pub limit: Option<u32>,
}

impl SearchGuildMembers {
    #[must_use]
    pub fn new(guild_id: GuildId, query: impl Into<String>) -> Self {
        Self {
            guild_id,
            query: query.into(),
            limit: None,
        }
    }
}

optional_setters!(SearchGuildMembers { limit: u32 });

impl Request for SearchGuildMembers {
    type Response = Vec<Member>;

    fn route(&self) -> Route {
        route!(GET "/guilds/{guild_id}/members/search", guild_id = self.guild_id)
    }

    fn query(&self, query: &mut Query) {
        query.push("query", &self.query);
        query.push("limit", &self.limit);
    }
}

/// `GET /guilds/{guild_id}/members/{user_id}`: メンバーの情報。
#[derive(Debug, Clone, Copy)]
pub struct GetGuildMember {
    pub guild_id: GuildId,
    pub user_id: UserId,
}

impl GetGuildMember {
    #[must_use]
    pub fn new(guild_id: GuildId, user_id: UserId) -> Self {
        Self { guild_id, user_id }
    }
}

impl Request for GetGuildMember {
    type Response = Member;

    fn route(&self) -> Route {
        route!(
            GET "/guilds/{guild_id}/members/{user_id}",
            guild_id = self.guild_id,
            user_id = self.user_id,
        )
    }
}

/// `PUT /guilds/{guild_id}/members/{user_id}`: ユーザーの `OAuth2` のアクセストークン
/// (`guilds.join`) で、サーバーに入れる (`CREATE_INSTANT_INVITE`)。
///
/// 入れたら `Some(メンバー)`、すでに入っていたら None (204)。
#[derive(Debug, Clone)]
pub struct AddGuildMember {
    pub guild_id: GuildId,
    pub user_id: UserId,
    pub body: model::AddGuildMember,
}

impl AddGuildMember {
    #[must_use]
    pub fn new(guild_id: GuildId, user_id: UserId, body: model::AddGuildMember) -> Self {
        Self {
            guild_id,
            user_id,
            body,
        }
    }
}

impl Request for AddGuildMember {
    type Response = Option<Member>;

    fn route(&self) -> Route {
        route!(
            PUT "/guilds/{guild_id}/members/{user_id}",
            guild_id = self.guild_id,
            user_id = self.user_id,
        )
    }

    fn body(&self) -> Result<Body, serde_json::Error> {
        Body::json(&self.body)
    }
}

/// `PATCH /guilds/{guild_id}/members/{user_id}`: メンバーのニックネーム・ロール・
/// ボイス・タイムアウトなどを変える。
///
/// 変えたメンバーを返す (仕様では 204 のこともあり、そのときは None)。
#[derive(Debug, Clone)]
pub struct UpdateGuildMember {
    pub guild_id: GuildId,
    pub user_id: UserId,
    pub body: EditMember,
    pub reason: Option<String>,
}

impl UpdateGuildMember {
    #[must_use]
    pub fn new(guild_id: GuildId, user_id: UserId, body: EditMember) -> Self {
        Self {
            guild_id,
            user_id,
            body,
            reason: None,
        }
    }
}

audit_log_reason!(UpdateGuildMember);

impl Request for UpdateGuildMember {
    type Response = Option<Member>;

    fn route(&self) -> Route {
        route!(
            PATCH "/guilds/{guild_id}/members/{user_id}",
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

/// `DELETE /guilds/{guild_id}/members/{user_id}`: メンバーをキックする (`KICK_MEMBERS`)。
#[derive(Debug, Clone)]
pub struct DeleteGuildMember {
    pub guild_id: GuildId,
    pub user_id: UserId,
    pub reason: Option<String>,
}

impl DeleteGuildMember {
    #[must_use]
    pub fn new(guild_id: GuildId, user_id: UserId) -> Self {
        Self {
            guild_id,
            user_id,
            reason: None,
        }
    }
}

audit_log_reason!(DeleteGuildMember);

impl Request for DeleteGuildMember {
    type Response = ();

    fn route(&self) -> Route {
        route!(
            DELETE "/guilds/{guild_id}/members/{user_id}",
            guild_id = self.guild_id,
            user_id = self.user_id,
        )
    }

    fn audit_log_reason(&self) -> Option<&str> {
        self.reason.as_deref()
    }
}

/// `PATCH /guilds/{guild_id}/members/@me`: 自分のニックネームなどを変える。
#[derive(Debug, Clone)]
pub struct UpdateMyGuildMember {
    pub guild_id: GuildId,
    pub body: EditCurrentMember,
    pub reason: Option<String>,
}

impl UpdateMyGuildMember {
    #[must_use]
    pub fn new(guild_id: GuildId, body: EditCurrentMember) -> Self {
        Self {
            guild_id,
            body,
            reason: None,
        }
    }
}

audit_log_reason!(UpdateMyGuildMember);

impl Request for UpdateMyGuildMember {
    type Response = Member;

    fn route(&self) -> Route {
        route!(PATCH "/guilds/{guild_id}/members/@me", guild_id = self.guild_id)
    }

    fn body(&self) -> Result<Body, serde_json::Error> {
        Body::json(&self.body)
    }

    fn audit_log_reason(&self) -> Option<&str> {
        self.reason.as_deref()
    }
}

/// `PATCH /guilds/{guild_id}/members/@me/nick`: 自分のニックネームを変える (非推奨)。
///
/// 仕様 (`OpenAPI`) になく、公式ドキュメント (guild.mdx の Modify Current User Nick) から作る。
/// 公式ドキュメントは [`UpdateMyGuildMember`] (`PATCH /guilds/{guild_id}/members/@me`) を使うよう書いている。
/// 変えたあとのニックネーム (`{"nick": ...}`) を返す。
#[deprecated(note = "use UpdateMyGuildMember (PATCH /guilds/{guild_id}/members/@me) instead")]
#[derive(Debug, Clone)]
pub struct UpdateMyGuildMemberNick {
    pub guild_id: GuildId,
    pub body: EditCurrentUserNick,
    pub reason: Option<String>,
}

#[expect(deprecated, reason = "the deprecated endpoint is still implemented")]
impl UpdateMyGuildMemberNick {
    #[must_use]
    pub fn new(guild_id: GuildId, body: EditCurrentUserNick) -> Self {
        Self {
            guild_id,
            body,
            reason: None,
        }
    }

    /// 監査ログに残す理由 (`X-Audit-Log-Reason`)。
    #[must_use]
    pub fn reason(mut self, reason: impl Into<String>) -> Self {
        self.reason = Some(reason.into());
        self
    }
}

#[expect(deprecated, reason = "the deprecated endpoint is still implemented")]
impl Request for UpdateMyGuildMemberNick {
    type Response = EditCurrentUserNick;

    fn route(&self) -> Route {
        route!(PATCH "/guilds/{guild_id}/members/@me/nick", guild_id = self.guild_id)
    }

    fn body(&self) -> Result<Body, serde_json::Error> {
        Body::json(&self.body)
    }

    fn audit_log_reason(&self) -> Option<&str> {
        self.reason.as_deref()
    }
}

/// `PUT /guilds/{guild_id}/members/{user_id}/roles/{role_id}`: メンバーにロールを付ける
/// (`MANAGE_ROLES`)。
#[derive(Debug, Clone)]
pub struct AddGuildMemberRole {
    pub guild_id: GuildId,
    pub user_id: UserId,
    pub role_id: RoleId,
    pub reason: Option<String>,
}

impl AddGuildMemberRole {
    #[must_use]
    pub fn new(guild_id: GuildId, user_id: UserId, role_id: RoleId) -> Self {
        Self {
            guild_id,
            user_id,
            role_id,
            reason: None,
        }
    }
}

audit_log_reason!(AddGuildMemberRole);

impl Request for AddGuildMemberRole {
    type Response = ();

    fn route(&self) -> Route {
        route!(
            PUT "/guilds/{guild_id}/members/{user_id}/roles/{role_id}",
            guild_id = self.guild_id,
            user_id = self.user_id,
            role_id = self.role_id,
        )
    }

    fn audit_log_reason(&self) -> Option<&str> {
        self.reason.as_deref()
    }
}

/// `DELETE /guilds/{guild_id}/members/{user_id}/roles/{role_id}`: メンバーからロールを外す
/// (`MANAGE_ROLES`)。
#[derive(Debug, Clone)]
pub struct DeleteGuildMemberRole {
    pub guild_id: GuildId,
    pub user_id: UserId,
    pub role_id: RoleId,
    pub reason: Option<String>,
}

impl DeleteGuildMemberRole {
    #[must_use]
    pub fn new(guild_id: GuildId, user_id: UserId, role_id: RoleId) -> Self {
        Self {
            guild_id,
            user_id,
            role_id,
            reason: None,
        }
    }
}

audit_log_reason!(DeleteGuildMemberRole);

impl Request for DeleteGuildMemberRole {
    type Response = ();

    fn route(&self) -> Route {
        route!(
            DELETE "/guilds/{guild_id}/members/{user_id}/roles/{role_id}",
            guild_id = self.guild_id,
            user_id = self.user_id,
            role_id = self.role_id,
        )
    }

    fn audit_log_reason(&self) -> Option<&str> {
        self.reason.as_deref()
    }
}
