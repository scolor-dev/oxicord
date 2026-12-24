//! Guild join requests.

use oxicord_model::{
    ActionJoinRequest, GuildId, JoinRequest, JoinRequestId, JoinRequestStatus, JoinRequests,
};

use crate::route::route;
use crate::{Body, Query, Request, Route};

/// `GET /guilds/{guild_id}/requests`: Lists join requests (only in the `OpenAPI` spec).
#[derive(Debug, Clone)]
pub struct GetGuildJoinRequests {
    pub guild_id: GuildId,
    /// Only requests with this status.
    pub status: Option<JoinRequestStatus>,
    /// Number of results (1-100).
    pub limit: Option<u32>,
    /// Requests before this ID.
    pub before: Option<JoinRequestId>,
    /// Requests after this ID.
    pub after: Option<JoinRequestId>,
}

impl GetGuildJoinRequests {
    #[must_use]
    pub fn new(guild_id: GuildId) -> Self {
        Self {
            guild_id,
            status: None,
            limit: None,
            before: None,
            after: None,
        }
    }
}

optional_setters!(GetGuildJoinRequests {
    status: JoinRequestStatus,
    limit: u32,
    before: JoinRequestId,
    after: JoinRequestId,
});

impl Request for GetGuildJoinRequests {
    type Response = JoinRequests;

    fn route(&self) -> Route {
        route!(GET "/guilds/{guild_id}/requests", guild_id = self.guild_id)
    }

    fn query(&self, query: &mut Query) {
        query.push("status", &self.status);
        query.push("limit", &self.limit);
        query.push("before", &self.before);
        query.push("after", &self.after);
    }
}

/// `PATCH /guilds/{guild_id}/requests/{request_id}`: Approves or rejects a join request (only in
/// the `OpenAPI` spec).
#[derive(Debug, Clone)]
pub struct ActionGuildJoinRequest {
    pub guild_id: GuildId,
    pub request_id: JoinRequestId,
    pub body: ActionJoinRequest,
}

impl ActionGuildJoinRequest {
    #[must_use]
    pub fn new(guild_id: GuildId, request_id: JoinRequestId, body: ActionJoinRequest) -> Self {
        Self {
            guild_id,
            request_id,
            body,
        }
    }
}

impl Request for ActionGuildJoinRequest {
    type Response = JoinRequest;

    fn route(&self) -> Route {
        route!(
            PATCH "/guilds/{guild_id}/requests/{request_id}",
            guild_id = self.guild_id,
            request_id = self.request_id,
        )
    }

    fn body(&self) -> Result<Body, serde_json::Error> {
        Body::json(&self.body)
    }
}
