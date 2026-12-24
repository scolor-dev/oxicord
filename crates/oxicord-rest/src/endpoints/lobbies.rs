//! Social SDK lobbies.

use std::collections::BTreeMap;

use oxicord_model::{
    self as model, EditLobbyMember, LinkLobbyChannel, Lobby, LobbyId, LobbyMember, LobbyMessage,
    MessageId, UserId,
};

use crate::route::route;
use crate::{Body, Query, Request, Route};

/// `POST /lobbies`: Creates a lobby (also adds the users in `members`, if set; up to 25).
#[derive(Debug, Clone)]
pub struct CreateLobby {
    pub body: model::EditLobby,
}

impl CreateLobby {
    #[must_use]
    pub fn new(body: model::EditLobby) -> Self {
        Self { body }
    }
}

impl Request for CreateLobby {
    type Response = Lobby;

    fn route(&self) -> Route {
        route!(POST "/lobbies")
    }

    fn body(&self) -> Result<Body, serde_json::Error> {
        Body::json(&self.body)
    }
}

/// `PUT /lobbies`: Creates a lobby with a secret string, or joins it if it exists
/// (usually called as a user by wrapping with [`crate::Bearer`]; `sdk.social_layer` scope).
#[derive(Debug, Clone)]
pub struct CreateOrJoinLobby {
    pub body: model::CreateOrJoinLobby,
}

impl CreateOrJoinLobby {
    #[must_use]
    pub fn new(body: model::CreateOrJoinLobby) -> Self {
        Self { body }
    }
}

impl Request for CreateOrJoinLobby {
    type Response = Lobby;

    fn route(&self) -> Route {
        route!(PUT "/lobbies")
    }

    fn body(&self) -> Result<Body, serde_json::Error> {
        Body::json(&self.body)
    }
}

/// `GET /lobbies/{lobby_id}`: Gets a lobby.
#[derive(Debug, Clone, Copy)]
pub struct GetLobby {
    pub lobby_id: LobbyId,
}

impl GetLobby {
    #[must_use]
    pub fn new(lobby_id: LobbyId) -> Self {
        Self { lobby_id }
    }
}

impl Request for GetLobby {
    type Response = Lobby;

    fn route(&self) -> Route {
        route!(GET "/lobbies/{lobby_id}", lobby_id = self.lobby_id)
    }
}

/// `PATCH /lobbies/{lobby_id}`: Updates a lobby (setting `members` removes everyone else).
#[derive(Debug, Clone)]
pub struct EditLobby {
    pub lobby_id: LobbyId,
    pub body: model::EditLobby,
}

impl EditLobby {
    #[must_use]
    pub fn new(lobby_id: LobbyId, body: model::EditLobby) -> Self {
        Self { lobby_id, body }
    }
}

impl Request for EditLobby {
    type Response = Lobby;

    fn route(&self) -> Route {
        route!(PATCH "/lobbies/{lobby_id}", lobby_id = self.lobby_id)
    }

    fn body(&self) -> Result<Body, serde_json::Error> {
        Body::json(&self.body)
    }
}

/// `DELETE /lobbies/{lobby_id}`: Deletes a lobby (succeeds even if it is already gone).
#[derive(Debug, Clone, Copy)]
pub struct DeleteLobby {
    pub lobby_id: LobbyId,
}

impl DeleteLobby {
    #[must_use]
    pub fn new(lobby_id: LobbyId) -> Self {
        Self { lobby_id }
    }
}

impl Request for DeleteLobby {
    type Response = ();

    fn route(&self) -> Route {
        route!(DELETE "/lobbies/{lobby_id}", lobby_id = self.lobby_id)
    }
}

/// `PATCH /lobbies/{lobby_id}/channel-linking`: Links a channel to the lobby or unlinks it
/// (usually called as a user by wrapping with [`crate::Bearer`]; requires `CanLinkLobby`).
#[derive(Debug, Clone)]
pub struct EditLobbyChannelLink {
    pub lobby_id: LobbyId,
    pub body: LinkLobbyChannel,
}

impl EditLobbyChannelLink {
    #[must_use]
    pub fn new(lobby_id: LobbyId, body: LinkLobbyChannel) -> Self {
        Self { lobby_id, body }
    }
}

impl Request for EditLobbyChannelLink {
    type Response = Lobby;

    fn route(&self) -> Route {
        route!(PATCH "/lobbies/{lobby_id}/channel-linking", lobby_id = self.lobby_id)
    }

    fn body(&self) -> Result<Body, serde_json::Error> {
        Body::json(&self.body)
    }
}

/// `DELETE /lobbies/{lobby_id}/members/@me`: Leaves a lobby
/// (usually called as a user by wrapping with [`crate::Bearer`]).
#[derive(Debug, Clone, Copy)]
pub struct LeaveLobby {
    pub lobby_id: LobbyId,
}

impl LeaveLobby {
    #[must_use]
    pub fn new(lobby_id: LobbyId) -> Self {
        Self { lobby_id }
    }
}

impl Request for LeaveLobby {
    type Response = ();

    fn route(&self) -> Route {
        route!(DELETE "/lobbies/{lobby_id}/members/@me", lobby_id = self.lobby_id)
    }
}

/// `POST /lobbies/{lobby_id}/members/bulk`: Adds, updates, or removes members in bulk (1-25
/// users). Removed users are not included in the response.
#[derive(Debug, Clone)]
pub struct BulkUpdateLobbyMembers {
    pub lobby_id: LobbyId,
    pub body: Vec<EditLobbyMember>,
}

impl BulkUpdateLobbyMembers {
    #[must_use]
    pub fn new(lobby_id: LobbyId, body: Vec<EditLobbyMember>) -> Self {
        Self { lobby_id, body }
    }
}

impl Request for BulkUpdateLobbyMembers {
    type Response = Vec<LobbyMember>;

    fn route(&self) -> Route {
        route!(POST "/lobbies/{lobby_id}/members/bulk", lobby_id = self.lobby_id)
    }

    fn body(&self) -> Result<Body, serde_json::Error> {
        Body::json(&self.body)
    }
}

/// `PUT /lobbies/{lobby_id}/members/{user_id}`: Adds a member to the lobby (updates them if already
/// a member).
#[derive(Debug, Clone)]
pub struct AddLobbyMember {
    pub lobby_id: LobbyId,
    pub user_id: UserId,
    pub body: EditLobbyMember,
}

impl AddLobbyMember {
    #[must_use]
    pub fn new(lobby_id: LobbyId, user_id: UserId, body: EditLobbyMember) -> Self {
        Self {
            lobby_id,
            user_id,
            body,
        }
    }
}

impl Request for AddLobbyMember {
    type Response = LobbyMember;

    fn route(&self) -> Route {
        route!(
            PUT "/lobbies/{lobby_id}/members/{user_id}",
            lobby_id = self.lobby_id,
            user_id = self.user_id,
        )
    }

    fn body(&self) -> Result<Body, serde_json::Error> {
        Body::json(&self.body)
    }
}

/// `DELETE /lobbies/{lobby_id}/members/{user_id}`: Removes a member from the lobby.
#[derive(Debug, Clone, Copy)]
pub struct DeleteLobbyMember {
    pub lobby_id: LobbyId,
    pub user_id: UserId,
}

impl DeleteLobbyMember {
    #[must_use]
    pub fn new(lobby_id: LobbyId, user_id: UserId) -> Self {
        Self { lobby_id, user_id }
    }
}

impl Request for DeleteLobbyMember {
    type Response = ();

    fn route(&self) -> Route {
        route!(
            DELETE "/lobbies/{lobby_id}/members/{user_id}",
            lobby_id = self.lobby_id,
            user_id = self.user_id,
        )
    }
}

/// `GET /lobbies/{lobby_id}/messages`: Gets the lobby's recent messages
/// (usually called as a user by wrapping with [`crate::Bearer`]; `sdk.social_layer` scope).
#[derive(Debug, Clone, Copy)]
pub struct GetLobbyMessages {
    pub lobby_id: LobbyId,
    /// Number of results (1-200, default 50).
    pub limit: Option<u32>,
}

impl GetLobbyMessages {
    #[must_use]
    pub fn new(lobby_id: LobbyId) -> Self {
        Self {
            lobby_id,
            limit: None,
        }
    }
}

optional_setters!(GetLobbyMessages { limit: u32 });

impl Request for GetLobbyMessages {
    type Response = Vec<LobbyMessage>;

    fn route(&self) -> Route {
        route!(GET "/lobbies/{lobby_id}/messages", lobby_id = self.lobby_id)
    }

    fn query(&self, query: &mut Query) {
        query.push("limit", &self.limit);
    }
}

/// `POST /lobbies/{lobby_id}/messages`: Sends a message to the lobby
/// (usually called as a user by wrapping with [`crate::Bearer`]; `sdk.social_layer` scope).
#[derive(Debug, Clone)]
pub struct CreateLobbyMessage {
    pub lobby_id: LobbyId,
    pub body: model::CreateLobbyMessage,
}

impl CreateLobbyMessage {
    #[must_use]
    pub fn new(lobby_id: LobbyId, body: model::CreateLobbyMessage) -> Self {
        Self { lobby_id, body }
    }
}

impl Request for CreateLobbyMessage {
    type Response = LobbyMessage;

    fn route(&self) -> Route {
        route!(POST "/lobbies/{lobby_id}/messages", lobby_id = self.lobby_id)
    }

    fn body(&self) -> Result<Body, serde_json::Error> {
        Body::json(&self.body)
    }
}

/// `PUT /lobbies/{lobby_id}/messages/{message_id}/moderation-metadata`: Sets moderation
/// metadata on a lobby message (up to 5 entries).
#[derive(Debug, Clone)]
pub struct UpdateLobbyMessageExternalModerationMetadata {
    pub lobby_id: LobbyId,
    pub message_id: MessageId,
    pub body: BTreeMap<String, String>,
}

impl UpdateLobbyMessageExternalModerationMetadata {
    #[must_use]
    pub fn new(lobby_id: LobbyId, message_id: MessageId, body: BTreeMap<String, String>) -> Self {
        Self {
            lobby_id,
            message_id,
            body,
        }
    }
}

impl Request for UpdateLobbyMessageExternalModerationMetadata {
    type Response = ();

    fn route(&self) -> Route {
        route!(
            PUT "/lobbies/{lobby_id}/messages/{message_id}/moderation-metadata",
            lobby_id = self.lobby_id,
            message_id = self.message_id,
        )
    }

    fn body(&self) -> Result<Body, serde_json::Error> {
        Body::json(&self.body)
    }
}
