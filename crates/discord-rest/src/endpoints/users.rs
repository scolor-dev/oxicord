//! ユーザーと、自分 (`/users/@me`) の情報・DM・サーバー。

use discord_model::{
    Channel, Connection, CreatePrivateChannel, CurrentUserGuild, GuildId, Member,
    UpdateCurrentUser, User, UserId,
};

use crate::route::route;
use crate::{Auth, BearerToken, Body, Query, Request, Route};

/// `GET /users/@me`: 自分 (bot、または [`crate::Bearer`] で包んだときはそのユーザー) の情報。
/// トークンが有効かの確認にも使える。
#[derive(Debug, Clone, Copy)]
pub struct GetMyUser;

impl Request for GetMyUser {
    type Response = User;

    fn route(&self) -> Route {
        route!(GET "/users/@me")
    }
}

/// `PATCH /users/@me`: 自分のユーザー名・アバター・バナーを変える。
#[derive(Debug, Clone)]
pub struct UpdateMyUser {
    pub body: UpdateCurrentUser,
}

impl UpdateMyUser {
    #[must_use]
    pub fn new(body: UpdateCurrentUser) -> Self {
        Self { body }
    }
}

impl Request for UpdateMyUser {
    type Response = User;

    fn route(&self) -> Route {
        route!(PATCH "/users/@me")
    }

    fn body(&self) -> Result<Body, serde_json::Error> {
        Body::json(&self.body)
    }
}

/// `GET /users/{user_id}`: ユーザーの情報。
#[derive(Debug, Clone, Copy)]
pub struct GetUser {
    pub user_id: UserId,
}

impl GetUser {
    #[must_use]
    pub fn new(user_id: UserId) -> Self {
        Self { user_id }
    }
}

impl Request for GetUser {
    type Response = User;

    fn route(&self) -> Route {
        route!(GET "/users/{user_id}", user_id = self.user_id)
    }
}

/// `POST /users/@me/channels`: DM (またはグループ DM) を開く。すでにあればそれを返す。
#[derive(Debug, Clone)]
pub struct CreateDm {
    pub body: CreatePrivateChannel,
}

impl CreateDm {
    #[must_use]
    pub fn new(body: CreatePrivateChannel) -> Self {
        Self { body }
    }

    /// 1 人との DM を開く。
    #[must_use]
    pub fn to(recipient_id: UserId) -> Self {
        Self::new(CreatePrivateChannel {
            recipient_id: Some(recipient_id),
            ..Default::default()
        })
    }
}

impl Request for CreateDm {
    type Response = Channel;

    fn route(&self) -> Route {
        route!(POST "/users/@me/channels")
    }

    fn body(&self) -> Result<Body, serde_json::Error> {
        Body::json(&self.body)
    }
}

/// `GET /users/@me/connections`: 自分の外部サービスとの連携 (`connections` スコープ)。
#[derive(Debug, Clone, Copy)]
pub struct ListMyConnections;

impl Request for ListMyConnections {
    type Response = Vec<Connection>;

    fn route(&self) -> Route {
        route!(GET "/users/@me/connections")
    }
}

/// `GET /users/@me/guilds`: 自分が入っているサーバー (1 回に 200 件まで)。
#[derive(Debug, Clone, Copy, Default)]
pub struct ListMyGuilds {
    /// この ID より前のサーバー。
    pub before: Option<GuildId>,
    /// この ID より後のサーバー。
    pub after: Option<GuildId>,
    /// 件数 (1-200。既定は 200)。
    pub limit: Option<u32>,
    /// このシャードのサーバーだけ。
    pub shard: Option<u32>,
    /// メンバー数とオンライン数の概算を入れるか。
    pub with_counts: Option<bool>,
}

impl ListMyGuilds {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }
}

optional_setters!(ListMyGuilds {
    before: GuildId,
    after: GuildId,
    limit: u32,
    shard: u32,
    with_counts: bool,
});

impl Request for ListMyGuilds {
    type Response = Vec<CurrentUserGuild>;

    fn route(&self) -> Route {
        route!(GET "/users/@me/guilds")
    }

    fn query(&self, query: &mut Query) {
        query.push("before", &self.before);
        query.push("after", &self.after);
        query.push("limit", &self.limit);
        query.push("shard", &self.shard);
        query.push("with_counts", &self.with_counts);
    }
}

/// `DELETE /users/@me/guilds/{guild_id}`: サーバーから抜ける。
#[derive(Debug, Clone, Copy)]
pub struct LeaveGuild {
    pub guild_id: GuildId,
}

impl LeaveGuild {
    #[must_use]
    pub fn new(guild_id: GuildId) -> Self {
        Self { guild_id }
    }
}

impl Request for LeaveGuild {
    type Response = ();

    fn route(&self) -> Route {
        route!(DELETE "/users/@me/guilds/{guild_id}", guild_id = self.guild_id)
    }
}

/// `GET /users/@me/guilds/{guild_id}/member`: ユーザーのサーバーでのメンバー情報
/// (`OAuth2` の `guilds.members.read` スコープ。bot では呼べない)。
#[derive(Debug, Clone)]
pub struct GetMyGuildMember {
    pub guild_id: GuildId,
    pub token: BearerToken,
}

impl GetMyGuildMember {
    #[must_use]
    pub fn new(guild_id: GuildId, token: impl Into<BearerToken>) -> Self {
        Self {
            guild_id,
            token: token.into(),
        }
    }
}

impl Request for GetMyGuildMember {
    type Response = Member;

    fn route(&self) -> Route {
        route!(GET "/users/@me/guilds/{guild_id}/member", guild_id = self.guild_id)
    }

    fn auth(&self) -> Auth<'_> {
        Auth::Bearer(&self.token)
    }
}
