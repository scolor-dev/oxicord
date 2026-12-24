//! Channels (creating, updating, deleting, permission overwrites, group DMs, and so on).

use oxicord_model::{
    self as model, AddGroupDmRecipient, Channel, ChannelId, ChannelPosition, ComputedPermissions,
    EditChannelPermissions, EditVoiceChannelStatus, FollowedChannel, GenericId, GuildId, RoleId,
    UserId,
};
use serde::de::IgnoredAny;

use crate::route::route;
use crate::{Body, Query, Request, Route};

/// `GET /channels/{channel_id}`: Gets a channel (including threads and DMs).
#[derive(Debug, Clone, Copy)]
pub struct GetChannel {
    pub channel_id: ChannelId,
}

impl GetChannel {
    #[must_use]
    pub fn new(channel_id: ChannelId) -> Self {
        Self { channel_id }
    }
}

impl Request for GetChannel {
    type Response = Channel;

    fn route(&self) -> Route {
        route!(GET "/channels/{channel_id}", channel_id = self.channel_id)
    }
}

/// `PATCH /channels/{channel_id}`: Updates a channel's settings (including threads and group DMs).
#[derive(Debug, Clone)]
pub struct UpdateChannel {
    pub channel_id: ChannelId,
    pub body: model::EditChannel,
    pub reason: Option<String>,
}

impl UpdateChannel {
    #[must_use]
    pub fn new(channel_id: ChannelId, body: model::EditChannel) -> Self {
        Self {
            channel_id,
            body,
            reason: None,
        }
    }
}

audit_log_reason!(UpdateChannel);

impl Request for UpdateChannel {
    type Response = Channel;

    fn route(&self) -> Route {
        route!(PATCH "/channels/{channel_id}", channel_id = self.channel_id)
    }

    fn body(&self) -> Result<Body, serde_json::Error> {
        Body::json(&self.body)
    }

    fn audit_log_reason(&self) -> Option<&str> {
        self.reason.as_deref()
    }
}

/// `DELETE /channels/{channel_id}`: Deletes a channel (closes it if it is a DM). Returns the
/// deleted channel.
#[derive(Debug, Clone)]
pub struct DeleteChannel {
    pub channel_id: ChannelId,
    pub reason: Option<String>,
}

impl DeleteChannel {
    #[must_use]
    pub fn new(channel_id: ChannelId) -> Self {
        Self {
            channel_id,
            reason: None,
        }
    }
}

audit_log_reason!(DeleteChannel);

impl Request for DeleteChannel {
    type Response = Channel;

    fn route(&self) -> Route {
        route!(DELETE "/channels/{channel_id}", channel_id = self.channel_id)
    }

    fn audit_log_reason(&self) -> Option<&str> {
        self.reason.as_deref()
    }
}

/// `GET /guilds/{guild_id}/channels`: Lists the guild's channels (threads are not included).
#[derive(Debug, Clone, Copy)]
pub struct ListGuildChannels {
    pub guild_id: GuildId,
}

impl ListGuildChannels {
    #[must_use]
    pub fn new(guild_id: GuildId) -> Self {
        Self { guild_id }
    }
}

impl Request for ListGuildChannels {
    type Response = Vec<Channel>;

    fn route(&self) -> Route {
        route!(GET "/guilds/{guild_id}/channels", guild_id = self.guild_id)
    }
}

/// `POST /guilds/{guild_id}/channels`: Creates a channel in the guild (requires `MANAGE_CHANNELS`).
#[derive(Debug, Clone)]
pub struct CreateGuildChannel {
    pub guild_id: GuildId,
    pub body: model::CreateGuildChannel,
    pub reason: Option<String>,
}

impl CreateGuildChannel {
    #[must_use]
    pub fn new(guild_id: GuildId, body: model::CreateGuildChannel) -> Self {
        Self {
            guild_id,
            body,
            reason: None,
        }
    }
}

audit_log_reason!(CreateGuildChannel);

impl Request for CreateGuildChannel {
    type Response = Channel;

    fn route(&self) -> Route {
        route!(POST "/guilds/{guild_id}/channels", guild_id = self.guild_id)
    }

    fn body(&self) -> Result<Body, serde_json::Error> {
        Body::json(&self.body)
    }

    fn audit_log_reason(&self) -> Option<&str> {
        self.reason.as_deref()
    }
}

/// `PATCH /guilds/{guild_id}/channels`: Updates the order and categories of the guild's channels
/// (requires `MANAGE_CHANNELS`).
#[derive(Debug, Clone)]
pub struct BulkUpdateGuildChannels {
    pub guild_id: GuildId,
    pub body: Vec<ChannelPosition>,
    pub reason: Option<String>,
}

impl BulkUpdateGuildChannels {
    #[must_use]
    pub fn new(guild_id: GuildId, body: Vec<ChannelPosition>) -> Self {
        Self {
            guild_id,
            body,
            reason: None,
        }
    }
}

audit_log_reason!(BulkUpdateGuildChannels);

impl Request for BulkUpdateGuildChannels {
    type Response = ();

    fn route(&self) -> Route {
        route!(PATCH "/guilds/{guild_id}/channels", guild_id = self.guild_id)
    }

    fn body(&self) -> Result<Body, serde_json::Error> {
        Body::json(&self.body)
    }

    fn audit_log_reason(&self) -> Option<&str> {
        self.reason.as_deref()
    }
}

/// `GET /channels/{channel_id}/permissions/member/{user_id}`: Gets a member's permissions in the
/// channel.
#[derive(Debug, Clone, Copy)]
pub struct GetChannelMemberPermissions {
    pub channel_id: ChannelId,
    pub user_id: UserId,
    /// Whether to include implicit permissions (those derived from other permissions).
    pub implicit: Option<bool>,
}

impl GetChannelMemberPermissions {
    #[must_use]
    pub fn new(channel_id: ChannelId, user_id: UserId) -> Self {
        Self {
            channel_id,
            user_id,
            implicit: None,
        }
    }
}

optional_setters!(GetChannelMemberPermissions { implicit: bool });

impl Request for GetChannelMemberPermissions {
    type Response = ComputedPermissions;

    fn route(&self) -> Route {
        route!(
            GET "/channels/{channel_id}/permissions/member/{user_id}",
            channel_id = self.channel_id,
            user_id = self.user_id,
        )
    }

    fn query(&self, query: &mut Query) {
        query.push("implicit", &self.implicit);
    }
}

/// `GET /channels/{channel_id}/permissions/role/{role_id}`: Gets a role's permissions in the
/// channel.
#[derive(Debug, Clone, Copy)]
pub struct GetChannelRolePermissions {
    pub channel_id: ChannelId,
    pub role_id: RoleId,
    /// Whether to include implicit permissions (those derived from other permissions).
    pub implicit: Option<bool>,
}

impl GetChannelRolePermissions {
    #[must_use]
    pub fn new(channel_id: ChannelId, role_id: RoleId) -> Self {
        Self {
            channel_id,
            role_id,
            implicit: None,
        }
    }
}

optional_setters!(GetChannelRolePermissions { implicit: bool });

impl Request for GetChannelRolePermissions {
    type Response = ComputedPermissions;

    fn route(&self) -> Route {
        route!(
            GET "/channels/{channel_id}/permissions/role/{role_id}",
            channel_id = self.channel_id,
            role_id = self.role_id,
        )
    }

    fn query(&self, query: &mut Query) {
        query.push("implicit", &self.implicit);
    }
}

/// `PUT /channels/{channel_id}/permissions/{overwrite_id}`: Creates or updates a permission
/// overwrite
/// (requires `MANAGE_ROLES`). `overwrite_id` is a role or user ID.
#[derive(Debug, Clone)]
pub struct SetChannelPermissionOverwrite {
    pub channel_id: ChannelId,
    pub overwrite_id: GenericId,
    pub body: EditChannelPermissions,
    pub reason: Option<String>,
}

impl SetChannelPermissionOverwrite {
    #[must_use]
    pub fn new(
        channel_id: ChannelId,
        overwrite_id: GenericId,
        body: EditChannelPermissions,
    ) -> Self {
        Self {
            channel_id,
            overwrite_id,
            body,
            reason: None,
        }
    }
}

audit_log_reason!(SetChannelPermissionOverwrite);

impl Request for SetChannelPermissionOverwrite {
    type Response = ();

    fn route(&self) -> Route {
        route!(
            PUT "/channels/{channel_id}/permissions/{overwrite_id}",
            channel_id = self.channel_id,
            overwrite_id = self.overwrite_id,
        )
    }

    fn body(&self) -> Result<Body, serde_json::Error> {
        Body::json(&self.body)
    }

    fn audit_log_reason(&self) -> Option<&str> {
        self.reason.as_deref()
    }
}

/// `DELETE /channels/{channel_id}/permissions/{overwrite_id}`: Deletes a permission overwrite
/// (requires `MANAGE_ROLES`).
#[derive(Debug, Clone)]
pub struct DeleteChannelPermissionOverwrite {
    pub channel_id: ChannelId,
    pub overwrite_id: GenericId,
    pub reason: Option<String>,
}

impl DeleteChannelPermissionOverwrite {
    #[must_use]
    pub fn new(channel_id: ChannelId, overwrite_id: GenericId) -> Self {
        Self {
            channel_id,
            overwrite_id,
            reason: None,
        }
    }
}

audit_log_reason!(DeleteChannelPermissionOverwrite);

impl Request for DeleteChannelPermissionOverwrite {
    type Response = ();

    fn route(&self) -> Route {
        route!(
            DELETE "/channels/{channel_id}/permissions/{overwrite_id}",
            channel_id = self.channel_id,
            overwrite_id = self.overwrite_id,
        )
    }

    fn audit_log_reason(&self) -> Option<&str> {
        self.reason.as_deref()
    }
}

/// `POST /channels/{channel_id}/followers`: Follows an announcement channel, crossposting to
/// another channel (requires `MANAGE_WEBHOOKS` in the target channel).
#[derive(Debug, Clone)]
pub struct FollowChannel {
    pub channel_id: ChannelId,
    pub body: model::FollowChannel,
    pub reason: Option<String>,
}

impl FollowChannel {
    #[must_use]
    pub fn new(channel_id: ChannelId, body: model::FollowChannel) -> Self {
        Self {
            channel_id,
            body,
            reason: None,
        }
    }
}

audit_log_reason!(FollowChannel);

impl Request for FollowChannel {
    type Response = FollowedChannel;

    fn route(&self) -> Route {
        route!(POST "/channels/{channel_id}/followers", channel_id = self.channel_id)
    }

    fn body(&self) -> Result<Body, serde_json::Error> {
        Body::json(&self.body)
    }

    fn audit_log_reason(&self) -> Option<&str> {
        self.reason.as_deref()
    }
}

/// `POST /channels/{channel_id}/typing`: Shows the typing indicator (for about 10 seconds, or
/// until a message is sent).
///
/// The response body is empty (204, or JSON with no fields), so it is discarded.
#[derive(Debug, Clone, Copy)]
pub struct TriggerTypingIndicator {
    pub channel_id: ChannelId,
}

impl TriggerTypingIndicator {
    #[must_use]
    pub fn new(channel_id: ChannelId) -> Self {
        Self { channel_id }
    }
}

impl Request for TriggerTypingIndicator {
    type Response = IgnoredAny;

    fn route(&self) -> Route {
        route!(POST "/channels/{channel_id}/typing", channel_id = self.channel_id)
    }
}

/// `PUT /channels/{channel_id}/recipients/{user_id}`: Adds a user to a group DM.
///
/// Returns `Some(channel)` if the user was added, or `None` (204) if they were already in it.
#[derive(Debug, Clone)]
pub struct AddGroupDmUser {
    pub channel_id: ChannelId,
    pub user_id: UserId,
    pub body: AddGroupDmRecipient,
}

impl AddGroupDmUser {
    #[must_use]
    pub fn new(channel_id: ChannelId, user_id: UserId, body: AddGroupDmRecipient) -> Self {
        Self {
            channel_id,
            user_id,
            body,
        }
    }
}

impl Request for AddGroupDmUser {
    type Response = Option<Channel>;

    fn route(&self) -> Route {
        route!(
            PUT "/channels/{channel_id}/recipients/{user_id}",
            channel_id = self.channel_id,
            user_id = self.user_id,
        )
    }

    fn body(&self) -> Result<Body, serde_json::Error> {
        Body::json(&self.body)
    }
}

/// `DELETE /channels/{channel_id}/recipients/{user_id}`: Removes a user from a group DM.
#[derive(Debug, Clone, Copy)]
pub struct DeleteGroupDmUser {
    pub channel_id: ChannelId,
    pub user_id: UserId,
}

impl DeleteGroupDmUser {
    #[must_use]
    pub fn new(channel_id: ChannelId, user_id: UserId) -> Self {
        Self {
            channel_id,
            user_id,
        }
    }
}

impl Request for DeleteGroupDmUser {
    type Response = ();

    fn route(&self) -> Route {
        route!(
            DELETE "/channels/{channel_id}/recipients/{user_id}",
            channel_id = self.channel_id,
            user_id = self.user_id,
        )
    }
}

/// `PUT /channels/{channel_id}/voice-status`: Sets the status text of a voice channel.
#[derive(Debug, Clone)]
pub struct UpdateVoiceChannelStatus {
    pub channel_id: ChannelId,
    pub body: EditVoiceChannelStatus,
    pub reason: Option<String>,
}

impl UpdateVoiceChannelStatus {
    #[must_use]
    pub fn new(channel_id: ChannelId, body: EditVoiceChannelStatus) -> Self {
        Self {
            channel_id,
            body,
            reason: None,
        }
    }
}

audit_log_reason!(UpdateVoiceChannelStatus);

impl Request for UpdateVoiceChannelStatus {
    type Response = ();

    fn route(&self) -> Route {
        route!(PUT "/channels/{channel_id}/voice-status", channel_id = self.channel_id)
    }

    fn body(&self) -> Result<Body, serde_json::Error> {
        Body::json(&self.body)
    }

    fn audit_log_reason(&self) -> Option<&str> {
        self.reason.as_deref()
    }
}
