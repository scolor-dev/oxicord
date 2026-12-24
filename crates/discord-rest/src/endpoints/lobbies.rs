use std::collections::BTreeMap;

use discord_model::{
    EditLobbyMember, LinkLobbyChannel, Lobby, LobbyId, LobbyMember, LobbyMessage, MessageId, UserId,
};

use crate::route::route;
use crate::{Body, Query, Request, Route};

/// `POST /lobbies`: ロビーを作る (`members` を入れれば、その人も入れる。25 人まで)。
#[derive(Debug, Clone)]
pub struct CreateLobby {
    pub body: discord_model::EditLobby,
}

impl CreateLobby {
    #[must_use]
    pub fn new(body: discord_model::EditLobby) -> Self {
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

/// `PUT /lobbies`: 秘密の文字列でロビーを作るか、あれば入る
/// (ふつうは [`crate::Bearer`] で包んでユーザーとして呼ぶ。`sdk.social_layer` スコープ)。
#[derive(Debug, Clone)]
pub struct CreateOrJoinLobby {
    pub body: discord_model::CreateOrJoinLobby,
}

impl CreateOrJoinLobby {
    #[must_use]
    pub fn new(body: discord_model::CreateOrJoinLobby) -> Self {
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

/// `GET /lobbies/{lobby_id}`: ロビーの情報。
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

/// `PATCH /lobbies/{lobby_id}`: ロビーを変える (`members` を入れると、ほかの人は外れる)。
#[derive(Debug, Clone)]
pub struct EditLobby {
    pub lobby_id: LobbyId,
    pub body: discord_model::EditLobby,
}

impl EditLobby {
    #[must_use]
    pub fn new(lobby_id: LobbyId, body: discord_model::EditLobby) -> Self {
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

/// `DELETE /lobbies/{lobby_id}`: ロビーを消す (もう消えていてもよい)。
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

/// `PATCH /lobbies/{lobby_id}/channel-linking`: ロビーにチャンネルをつなぐ・外す
/// (ふつうは [`crate::Bearer`] で包んでユーザーとして呼ぶ。`CanLinkLobby` が要る)。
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

/// `DELETE /lobbies/{lobby_id}/members/@me`: ロビーから抜ける
/// (ふつうは [`crate::Bearer`] で包んでユーザーとして呼ぶ)。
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

/// `POST /lobbies/{lobby_id}/members/bulk`: メンバーをまとめて足す・変える・外す (1-25 人)。
/// 外した人は応答に入らない。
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

/// `PUT /lobbies/{lobby_id}/members/{user_id}`: ロビーにメンバーを足す (もういれば変える)。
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

/// `DELETE /lobbies/{lobby_id}/members/{user_id}`: ロビーからメンバーを外す。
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

/// `GET /lobbies/{lobby_id}/messages`: ロビーの最近のメッセージ
/// (ふつうは [`crate::Bearer`] で包んでユーザーとして呼ぶ。`sdk.social_layer` スコープ)。
#[derive(Debug, Clone, Copy)]
pub struct GetLobbyMessages {
    pub lobby_id: LobbyId,
    /// 件数 (1-200。既定は 50)。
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

/// `POST /lobbies/{lobby_id}/messages`: ロビーにメッセージを送る
/// (ふつうは [`crate::Bearer`] で包んでユーザーとして呼ぶ。`sdk.social_layer` スコープ)。
#[derive(Debug, Clone)]
pub struct CreateLobbyMessage {
    pub lobby_id: LobbyId,
    pub body: discord_model::CreateLobbyMessage,
}

impl CreateLobbyMessage {
    #[must_use]
    pub fn new(lobby_id: LobbyId, body: discord_model::CreateLobbyMessage) -> Self {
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

/// `PUT /lobbies/{lobby_id}/messages/{message_id}/moderation-metadata`: ロビーのメッセージに
/// モデレーションの情報を付ける (5 つまで)。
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
