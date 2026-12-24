//! 招待と、招待の対象のユーザー。

use oxicord_model::{
    ChannelId, CreateInvite, GuildId, Invite, InviteTargetUsers, LobbyId, LobbyInvite, MessageId,
    ScheduledEventId, TargetUsersJobStatus, UserId,
};

use crate::request::percent_encode;
use crate::route::route;
use crate::{Body, File, Form, Query, RawResponse, Request, Route};

/// `GET /channels/{channel_id}/invites`: チャンネルの招待 (`MANAGE_CHANNELS`)。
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

/// `POST /channels/{channel_id}/invites`: チャンネルの招待を作る (`CREATE_INSTANT_INVITE`)。
///
/// 招待を受けられる人を CSV で渡すときは `target_users_file` を入れる
/// (`multipart/form-data` で送る。本文の `target_user_ids` とは一緒に使えない)。
/// 仕様では本文なし (204) の応答もあるので `Option`。
#[derive(Debug, Clone)]
pub struct CreateChannelInvite {
    pub channel_id: ChannelId,
    pub body: CreateInvite,
    /// 招待を受けられる人の CSV (ユーザー ID の 1 列)。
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

    /// 招待を受けられる人の CSV (ユーザー ID の 1 列)。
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

/// `GET /guilds/{guild_id}/invites`: サーバーの招待 (`MANAGE_GUILD` か `VIEW_AUDIT_LOG`)。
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

/// `GET /invites/{code}`: 招待の情報。
#[derive(Debug, Clone)]
pub struct InviteResolve {
    pub code: String,
    /// おおよその人数 (`approximate_member_count` など) を入れるか。
    pub with_counts: Option<bool>,
    /// 招待にイベントの情報を入れる。
    pub guild_scheduled_event_id: Option<ScheduledEventId>,
    /// 招待の対象のチャンネル。
    pub target_channel_id: Option<ChannelId>,
    /// 招待の対象のメッセージ。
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

/// `DELETE /invites/{code}`: 招待を消す (`MANAGE_CHANNELS` か `MANAGE_GUILD`)。消した招待を返す。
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

/// `GET /invites/{code}/target-users`: 招待を受けられる人 (CSV)。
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

/// `PUT /invites/{code}/target-users`: 招待を受けられる人を CSV で置き換える。
#[derive(Debug, Clone)]
pub struct UpdateInviteTargetUsers {
    pub code: String,
    /// ユーザー ID の 1 列の CSV。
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

/// `POST /invites/{code}/target-users/bulk-add`: 招待を受けられる人を足す。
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

/// `POST /invites/{code}/target-users/bulk-delete`: 招待を受けられる人を外す。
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

/// `GET /invites/{code}/target-users/job-status`: 招待を受けられる人の CSV を読み込む処理の状態。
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

/// `PUT /invites/{code}/target-users/{user_id}`: 招待を受けられる人を 1 人足す。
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

/// `DELETE /invites/{code}/target-users/{user_id}`: 招待を受けられる人から 1 人外す。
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

/// `POST /lobbies/{lobby_id}/members/@me/invites`: ロビーに繋いだチャンネルへの、
/// 自分用の招待を作る。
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

/// `POST /lobbies/{lobby_id}/members/{user_id}/invites`: ロビーに繋いだチャンネルへの、
/// メンバー用の招待を作る。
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
