//! Invites and their target users.

use oxicord_model::{
    ChannelId, CreateInvite, GuildId, Invite, InviteTargetUsers, LobbyId, LobbyInvite, MessageId,
    ScheduledEventId, TargetUsersJobStatus, UserId,
};

use crate::request::percent_encode;
use crate::route::route;
use crate::{Body, File, Form, Query, RawResponse, Request, Route};

/// `GET /channels/{channel_id}/invites`: Lists the channel's invites (requires `MANAGE_CHANNELS`).
#[derive(Debug, Clone, Copy)]
pub struct ListChannelInvites {
    pub channel_id: ChannelId,
}

impl ListChannelInvites {
    #[must_use]
    pub fn new(channel_id: ChannelId) -> Self {
        Self { channel_id }
    }
}

impl Request for ListChannelInvites {
    type Response = Vec<Invite>;

    fn route(&self) -> Route {
        route!(GET "/channels/{channel_id}/invites", channel_id = self.channel_id)
    }
}

/// `POST /channels/{channel_id}/invites`: Creates a channel invite (requires
/// `CREATE_INSTANT_INVITE`).
///
/// To pass the users who may accept the invite as a CSV, set `target_users_file` (sent as
/// `multipart/form-data`; cannot be combined with `target_user_ids` in the body). The `OpenAPI`
/// spec also has a response with no body (204), hence `Option`.
#[derive(Debug, Clone)]
pub struct CreateChannelInvite {
    pub channel_id: ChannelId,
    pub body: CreateInvite,
    /// CSV of the users who may accept the invite (a single column of user IDs).
    pub target_users_file: Option<File>,
    pub reason: Option<String>,
}

impl CreateChannelInvite {
    #[must_use]
    pub fn new(channel_id: ChannelId, body: CreateInvite) -> Self {
        Self {
            channel_id,
            body,
            target_users_file: None,
            reason: None,
        }
    }

    /// CSV of the users who may accept the invite (a single column of user IDs).
    #[must_use]
    pub fn target_users_file(mut self, file: File) -> Self {
        self.target_users_file = Some(file);
        self
    }
}

audit_log_reason!(CreateChannelInvite);

impl Request for CreateChannelInvite {
    type Response = Option<Invite>;

    fn route(&self) -> Route {
        route!(POST "/channels/{channel_id}/invites", channel_id = self.channel_id)
    }

    fn body(&self) -> Result<Body, serde_json::Error> {
        match &self.target_users_file {
            None => Body::json(&self.body),
            Some(file) => Ok(Body::Multipart(
                Form::new()
                    .json("payload_json", &self.body)?
                    .file("target_users_file", file),
            )),
        }
    }

    fn audit_log_reason(&self) -> Option<&str> {
        self.reason.as_deref()
    }
}

/// `GET /guilds/{guild_id}/invites`: Lists the guild's invites (requires `MANAGE_GUILD` or
/// `VIEW_AUDIT_LOG`).
#[derive(Debug, Clone, Copy)]
pub struct ListGuildInvites {
    pub guild_id: GuildId,
}

impl ListGuildInvites {
    #[must_use]
    pub fn new(guild_id: GuildId) -> Self {
        Self { guild_id }
    }
}

impl Request for ListGuildInvites {
    type Response = Vec<Invite>;

    fn route(&self) -> Route {
        route!(GET "/guilds/{guild_id}/invites", guild_id = self.guild_id)
    }
}

/// `GET /invites/{code}`: Gets an invite.
#[derive(Debug, Clone)]
pub struct InviteResolve {
    pub code: String,
    /// Whether to include approximate counts (`approximate_member_count` and so on).
    pub with_counts: Option<bool>,
    /// Includes the scheduled event in the invite.
    pub guild_scheduled_event_id: Option<ScheduledEventId>,
    /// The target channel of the invite.
    pub target_channel_id: Option<ChannelId>,
    /// The target message of the invite.
    pub target_message_id: Option<MessageId>,
}

impl InviteResolve {
    #[must_use]
    pub fn new(code: impl Into<String>) -> Self {
        Self {
            code: code.into(),
            with_counts: None,
            guild_scheduled_event_id: None,
            target_channel_id: None,
            target_message_id: None,
        }
    }
}

optional_setters!(InviteResolve {
    with_counts: bool,
    guild_scheduled_event_id: ScheduledEventId,
    target_channel_id: ChannelId,
    target_message_id: MessageId,
});

impl Request for InviteResolve {
    type Response = Invite;

    fn route(&self) -> Route {
        route!(GET "/invites/{code}", code = percent_encode(&self.code))
    }

    fn query(&self, query: &mut Query) {
        query.push("with_counts", &self.with_counts);
        query.push("guild_scheduled_event_id", &self.guild_scheduled_event_id);
        query.push("target_channel_id", &self.target_channel_id);
        query.push("target_message_id", &self.target_message_id);
    }
}

/// `DELETE /invites/{code}`: Deletes an invite (requires `MANAGE_CHANNELS` or `MANAGE_GUILD`).
/// Returns the deleted invite.
#[derive(Debug, Clone)]
pub struct InviteRevoke {
    pub code: String,
    pub reason: Option<String>,
}

impl InviteRevoke {
    #[must_use]
    pub fn new(code: impl Into<String>) -> Self {
        Self {
            code: code.into(),
            reason: None,
        }
    }
}

audit_log_reason!(InviteRevoke);

impl Request for InviteRevoke {
    type Response = Invite;

    fn route(&self) -> Route {
        route!(DELETE "/invites/{code}", code = percent_encode(&self.code))
    }

    fn audit_log_reason(&self) -> Option<&str> {
        self.reason.as_deref()
    }
}

/// `GET /invites/{code}/target-users`: Gets the users who may accept the invite (CSV).
#[derive(Debug, Clone)]
pub struct GetInviteTargetUsers {
    pub code: String,
}

impl GetInviteTargetUsers {
    #[must_use]
    pub fn new(code: impl Into<String>) -> Self {
        Self { code: code.into() }
    }
}

impl Request for GetInviteTargetUsers {
    type Response = RawResponse;

    fn route(&self) -> Route {
        route!(GET "/invites/{code}/target-users", code = percent_encode(&self.code))
    }
}

/// `PUT /invites/{code}/target-users`: Replaces the users who may accept the invite with a CSV.
#[derive(Debug, Clone)]
pub struct UpdateInviteTargetUsers {
    pub code: String,
    /// CSV with a single column of user IDs.
    pub target_users_file: File,
}

impl UpdateInviteTargetUsers {
    #[must_use]
    pub fn new(code: impl Into<String>, target_users_file: File) -> Self {
        Self {
            code: code.into(),
            target_users_file,
        }
    }
}

impl Request for UpdateInviteTargetUsers {
    type Response = ();

    fn route(&self) -> Route {
        route!(PUT "/invites/{code}/target-users", code = percent_encode(&self.code))
    }

    fn body(&self) -> Result<Body, serde_json::Error> {
        Ok(Body::Multipart(
            Form::new().file("target_users_file", &self.target_users_file),
        ))
    }
}

/// `POST /invites/{code}/target-users/bulk-add`: Adds users who may accept the invite.
#[derive(Debug, Clone)]
pub struct BulkAddInviteTargetUsers {
    pub code: String,
    pub body: InviteTargetUsers,
}

impl BulkAddInviteTargetUsers {
    #[must_use]
    pub fn new(code: impl Into<String>, body: InviteTargetUsers) -> Self {
        Self {
            code: code.into(),
            body,
        }
    }
}

impl Request for BulkAddInviteTargetUsers {
    type Response = ();

    fn route(&self) -> Route {
        route!(
            POST "/invites/{code}/target-users/bulk-add",
            code = percent_encode(&self.code),
        )
    }

    fn body(&self) -> Result<Body, serde_json::Error> {
        Body::json(&self.body)
    }
}

/// `POST /invites/{code}/target-users/bulk-delete`: Removes users who may accept the invite.
#[derive(Debug, Clone)]
pub struct BulkRemoveInviteTargetUsers {
    pub code: String,
    pub body: InviteTargetUsers,
}

impl BulkRemoveInviteTargetUsers {
    #[must_use]
    pub fn new(code: impl Into<String>, body: InviteTargetUsers) -> Self {
        Self {
            code: code.into(),
            body,
        }
    }
}

impl Request for BulkRemoveInviteTargetUsers {
    type Response = ();

    fn route(&self) -> Route {
        route!(
            POST "/invites/{code}/target-users/bulk-delete",
            code = percent_encode(&self.code),
        )
    }

    fn body(&self) -> Result<Body, serde_json::Error> {
        Body::json(&self.body)
    }
}

/// `GET /invites/{code}/target-users/job-status`: Gets the status of the job that processes the CSV
/// of users who may accept the invite.
#[derive(Debug, Clone)]
pub struct GetInviteTargetUsersJobStatus {
    pub code: String,
}

impl GetInviteTargetUsersJobStatus {
    #[must_use]
    pub fn new(code: impl Into<String>) -> Self {
        Self { code: code.into() }
    }
}

impl Request for GetInviteTargetUsersJobStatus {
    type Response = TargetUsersJobStatus;

    fn route(&self) -> Route {
        route!(
            GET "/invites/{code}/target-users/job-status",
            code = percent_encode(&self.code),
        )
    }
}

/// `PUT /invites/{code}/target-users/{user_id}`: Adds one user who may accept the invite.
#[derive(Debug, Clone)]
pub struct AddInviteTargetUser {
    pub code: String,
    pub user_id: UserId,
}

impl AddInviteTargetUser {
    #[must_use]
    pub fn new(code: impl Into<String>, user_id: UserId) -> Self {
        Self {
            code: code.into(),
            user_id,
        }
    }
}

impl Request for AddInviteTargetUser {
    type Response = ();

    fn route(&self) -> Route {
        route!(
            PUT "/invites/{code}/target-users/{user_id}",
            code = percent_encode(&self.code),
            user_id = self.user_id,
        )
    }
}

/// `DELETE /invites/{code}/target-users/{user_id}`: Removes one user from those who may accept the
/// invite.
#[derive(Debug, Clone)]
pub struct RemoveInviteTargetUser {
    pub code: String,
    pub user_id: UserId,
}

impl RemoveInviteTargetUser {
    #[must_use]
    pub fn new(code: impl Into<String>, user_id: UserId) -> Self {
        Self {
            code: code.into(),
            user_id,
        }
    }
}

impl Request for RemoveInviteTargetUser {
    type Response = ();

    fn route(&self) -> Route {
        route!(
            DELETE "/invites/{code}/target-users/{user_id}",
            code = percent_encode(&self.code),
            user_id = self.user_id,
        )
    }
}

/// `POST /lobbies/{lobby_id}/members/@me/invites`: Creates an invite for oneself to the
/// channel linked to the lobby.
#[derive(Debug, Clone, Copy)]
pub struct CreateLinkedLobbyGuildInviteForSelf {
    pub lobby_id: LobbyId,
}

impl CreateLinkedLobbyGuildInviteForSelf {
    #[must_use]
    pub fn new(lobby_id: LobbyId) -> Self {
        Self { lobby_id }
    }
}

impl Request for CreateLinkedLobbyGuildInviteForSelf {
    type Response = LobbyInvite;

    fn route(&self) -> Route {
        route!(POST "/lobbies/{lobby_id}/members/@me/invites", lobby_id = self.lobby_id)
    }
}

/// `POST /lobbies/{lobby_id}/members/{user_id}/invites`: Creates an invite for a member to
/// the channel linked to the lobby.
#[derive(Debug, Clone, Copy)]
pub struct CreateLinkedLobbyGuildInviteForUser {
    pub lobby_id: LobbyId,
    pub user_id: UserId,
}

impl CreateLinkedLobbyGuildInviteForUser {
    #[must_use]
    pub fn new(lobby_id: LobbyId, user_id: UserId) -> Self {
        Self { lobby_id, user_id }
    }
}

impl Request for CreateLinkedLobbyGuildInviteForUser {
    type Response = LobbyInvite;

    fn route(&self) -> Route {
        route!(
            POST "/lobbies/{lobby_id}/members/{user_id}/invites",
            lobby_id = self.lobby_id,
            user_id = self.user_id,
        )
    }
}
