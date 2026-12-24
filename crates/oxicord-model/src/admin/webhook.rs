//! Webhooks (developers/resources/webhook.mdx).
//!
//! Anyone who has a webhook token (or a URL containing the token) can send messages.
//! To keep them out of logs, Debug is redacted.

use serde::{Deserialize, Serialize};

use crate::{
    ApplicationId, ChannelId, CreateMessage, ForumTagId, GuildId, InteractionToken, Nullable, User,
    WebhookId,
};

/// A webhook.
///
/// Delivered by `GET /webhooks/{id}` and similar endpoints, the audit log's `webhooks`, and an `OAuth2` token response
/// (with the `webhook.incoming` scope). The spec has separate types per kind (incoming, channel follower,
/// application), but they are combined into one type. Fields that do not apply to a kind are `None`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Webhook {
    pub id: WebhookId,
    #[serde(rename = "type")]
    pub kind: WebhookType,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub guild_id: Option<GuildId>,
    pub channel_id: Option<ChannelId>,
    /// The creator (absent when fetched with the token).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub user: Option<User>,
    /// The default name.
    pub name: Option<String>,
    /// The hash of the default avatar image.
    pub avatar: Option<String>,
    /// The token (for incoming webhooks).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub token: Option<WebhookToken>,
    /// The application that created it.
    pub application_id: Option<ApplicationId>,
    /// The server of the followed channel (only some fields; for channel followers.
    /// Omitted when the creator can no longer access that server).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source_guild: Option<WebhookSourceGuild>,
    /// The followed channel (only some fields; for channel followers).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source_channel: Option<WebhookSourceChannel>,
    /// The URL to send to (contains the token; when created with `OAuth2`'s `webhook.incoming`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub url: Option<WebhookUrl>,
}

secret_string! {
    /// A webhook token. Debug is redacted.
    pub struct WebhookToken;
}

secret_string! {
    /// A URL for sending to a webhook (contains the token). Debug is redacted.
    pub struct WebhookUrl;
}

/// An interaction token can be used as the token of the application's webhook
/// (when editing a response message or sending a followup through the webhook endpoints).
impl From<InteractionToken> for WebhookToken {
    fn from(token: InteractionToken) -> Self {
        Self(token.expose().to_owned())
    }
}

impl From<&InteractionToken> for WebhookToken {
    fn from(token: &InteractionToken) -> Self {
        Self(token.expose().to_owned())
    }
}

int_enum! {
    /// The type of a webhook.
    pub enum WebhookType: u8 {
        /// Can send messages with a token (an incoming webhook).
        GuildIncoming = 1,
        /// Copies messages from another channel by following it.
        ChannelFollower = 2,
        /// An application webhook used with interactions.
        ApplicationIncoming = 3,
    }
}

/// The server of a followed channel (only some fields).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WebhookSourceGuild {
    pub id: GuildId,
    pub name: String,
    /// The hash of the icon image.
    pub icon: Option<String>,
}

/// A followed channel (only some fields).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WebhookSourceChannel {
    pub id: ChannelId,
    pub name: String,
}

/// Creates a webhook (`POST /channels/{id}/webhooks`; a type without a name in the spec).
///
/// `clyde` and `discord` cannot be used in the name (case-insensitive).
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct CreateWebhook {
    /// The name (1-80 characters).
    pub name: String,
    /// The default avatar (a data URI).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub avatar: Option<String>,
}

/// Edits a webhook (`PATCH /webhooks/{id}`, `PATCH /webhooks/{id}/{token}`; a type without a name in the spec).
///
/// Fields not set stay unchanged. `channel_id` cannot be used when editing with the token.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct EditWebhook {
    /// The name (1-80 characters).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// The default avatar (a data URI; null clears it).
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub avatar: Nullable<String>,
    /// The channel to move it to.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub channel_id: Option<ChannelId>,
}

/// Sends a message with a webhook (`POST /webhooks/{id}/{token}`).
///
/// The message contents are the same as [`CreateMessage`] (usable: `content`, `tts`, `embeds`,
/// `allowed_mentions`, `components`, `attachments`, `flags`, `poll`). The only `flags` allowed are
/// `SUPPRESS_EMBEDS`, `SUPPRESS_NOTIFICATIONS`, and `IS_COMPONENTS_V2`.
/// To edit a sent message
/// (`PATCH /webhooks/{id}/{token}/messages/{id}`), use [`EditMessage`](crate::EditMessage).
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct ExecuteWebhook {
    #[serde(flatten)]
    pub message: CreateMessage,
    /// A name to use instead of the default name (1-80 characters).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub username: Option<String>,
    /// The URL of an image to use instead of the default avatar.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub avatar_url: Option<String>,
    /// The name of the thread to create (for forum and media channels; up to 100 characters).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub thread_name: Option<String>,
    /// The tags to apply to the thread to create (for forum and media channels; up to 5).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub applied_tags: Option<Vec<ForumTagId>>,
}

/// Follows an announcement channel (`POST /channels/{id}/followers`; a type without a name in the spec).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct FollowChannel {
    /// The channel to copy messages to.
    pub webhook_channel_id: ChannelId,
}

/// A followed channel (the response of `POST /channels/{id}/followers`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct FollowedChannel {
    /// The followed channel.
    pub channel_id: ChannelId,
    /// The webhook created in the target channel.
    pub webhook_id: WebhookId,
}
