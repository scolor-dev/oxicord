//! Users, and the current user's (`/users/@me`) information, DMs, and guilds.

use oxicord_model::{
    Channel, Connection, CreatePrivateChannel, CurrentUserGuild, EditCurrentUser, GuildId, Member,
    User, UserId,
};

use crate::route::route;
use crate::{Auth, BearerToken, Body, Query, Request, Route};

/// `GET /users/@me`: Gets the current user (the bot, or the user when wrapped with
/// [`crate::Bearer`]). Can also be used to check whether the token is valid.
#[derive(Debug, Clone, Copy)]
pub struct GetMyUser;

impl Request for GetMyUser {
    type Response = User;

    fn route(&self) -> Route {
        route!(GET "/users/@me")
    }
}

/// `PATCH /users/@me`: Updates the current user's username, avatar, and banner.
#[derive(Debug, Clone)]
pub struct UpdateMyUser {
    pub body: EditCurrentUser,
}

impl UpdateMyUser {
    #[must_use]
    pub fn new(body: EditCurrentUser) -> Self {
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

/// `GET /users/{user_id}`: Gets a user.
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

/// `POST /users/@me/channels`: Opens a DM (or group DM). Returns the existing one if it already
/// exists.
#[derive(Debug, Clone)]
pub struct CreateDm {
    pub body: CreatePrivateChannel,
}

impl CreateDm {
    #[must_use]
    pub fn new(body: CreatePrivateChannel) -> Self {
        Self { body }
    }

    /// Opens a DM with a single user.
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

/// `GET /users/@me/connections`: Lists the current user's connections to external services
/// (`connections` scope).
#[derive(Debug, Clone, Copy)]
pub struct ListMyConnections;

impl Request for ListMyConnections {
    type Response = Vec<Connection>;

    fn route(&self) -> Route {
        route!(GET "/users/@me/connections")
    }
}

/// `GET /users/@me/guilds`: Lists the guilds the current user is in (up to 200 per request).
#[derive(Debug, Clone, Copy, Default)]
pub struct ListMyGuilds {
    /// Guilds before this ID.
    pub before: Option<GuildId>,
    /// Guilds after this ID.
    pub after: Option<GuildId>,
    /// Number of results (1-200, default 200).
    pub limit: Option<u32>,
    /// Only guilds of this shard.
    pub shard: Option<u32>,
    /// Whether to include approximate member and online counts.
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

/// `DELETE /users/@me/guilds/{guild_id}`: Leaves a guild.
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

/// `GET /users/@me/guilds/{guild_id}/member`: Gets the user's member information in the
/// guild (`OAuth2` `guilds.members.read` scope; cannot be called by a bot).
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
