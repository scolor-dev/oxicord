//! Webhooks, and executing them and their messages (including interaction followups).

use oxicord_model::{
    self as model, ChannelId, EditMessage, EditWebhook, GithubWebhook, GuildId, Message, MessageId,
    SlackWebhook, Webhook, WebhookId, WebhookToken,
};
use serde::de::IgnoredAny;

use crate::route::route;
use crate::{Auth, Body, File, Query, RawResponse, Request, Route};

/// `GET /channels/{channel_id}/webhooks`: Lists the channel's webhooks (requires
/// `MANAGE_WEBHOOKS`).
#[derive(Debug, Clone, Copy)]
pub struct ListChannelWebhooks {
    pub channel_id: ChannelId,
}

impl ListChannelWebhooks {
    #[must_use]
    pub fn new(channel_id: ChannelId) -> Self {
        Self { channel_id }
    }
}

impl Request for ListChannelWebhooks {
    type Response = Vec<Webhook>;

    fn route(&self) -> Route {
        route!(GET "/channels/{channel_id}/webhooks", channel_id = self.channel_id)
    }
}

/// `POST /channels/{channel_id}/webhooks`: Creates a webhook (requires `MANAGE_WEBHOOKS`).
#[derive(Debug, Clone)]
pub struct CreateWebhook {
    pub channel_id: ChannelId,
    pub body: model::CreateWebhook,
    pub reason: Option<String>,
}

impl CreateWebhook {
    #[must_use]
    pub fn new(channel_id: ChannelId, body: model::CreateWebhook) -> Self {
        Self {
            channel_id,
            body,
            reason: None,
        }
    }
}

audit_log_reason!(CreateWebhook);

impl Request for CreateWebhook {
    type Response = Webhook;

    fn route(&self) -> Route {
        route!(POST "/channels/{channel_id}/webhooks", channel_id = self.channel_id)
    }

    fn body(&self) -> Result<Body, serde_json::Error> {
        Body::json(&self.body)
    }

    fn audit_log_reason(&self) -> Option<&str> {
        self.reason.as_deref()
    }
}

/// `GET /guilds/{guild_id}/webhooks`: Lists the guild's webhooks (requires `MANAGE_WEBHOOKS`).
#[derive(Debug, Clone, Copy)]
pub struct GetGuildWebhooks {
    pub guild_id: GuildId,
}

impl GetGuildWebhooks {
    #[must_use]
    pub fn new(guild_id: GuildId) -> Self {
        Self { guild_id }
    }
}

impl Request for GetGuildWebhooks {
    type Response = Vec<Webhook>;

    fn route(&self) -> Route {
        route!(GET "/guilds/{guild_id}/webhooks", guild_id = self.guild_id)
    }
}

/// `GET /webhooks/{webhook_id}`: Gets a webhook.
#[derive(Debug, Clone, Copy)]
pub struct GetWebhook {
    pub webhook_id: WebhookId,
}

impl GetWebhook {
    #[must_use]
    pub fn new(webhook_id: WebhookId) -> Self {
        Self { webhook_id }
    }
}

impl Request for GetWebhook {
    type Response = Webhook;

    fn route(&self) -> Route {
        route!(GET "/webhooks/{webhook_id}", webhook_id = self.webhook_id)
    }
}

/// `PATCH /webhooks/{webhook_id}`: Updates a webhook (requires `MANAGE_WEBHOOKS`).
#[derive(Debug, Clone)]
pub struct UpdateWebhook {
    pub webhook_id: WebhookId,
    pub body: EditWebhook,
    pub reason: Option<String>,
}

impl UpdateWebhook {
    #[must_use]
    pub fn new(webhook_id: WebhookId, body: EditWebhook) -> Self {
        Self {
            webhook_id,
            body,
            reason: None,
        }
    }
}

audit_log_reason!(UpdateWebhook);

impl Request for UpdateWebhook {
    type Response = Webhook;

    fn route(&self) -> Route {
        route!(PATCH "/webhooks/{webhook_id}", webhook_id = self.webhook_id)
    }

    fn body(&self) -> Result<Body, serde_json::Error> {
        Body::json(&self.body)
    }

    fn audit_log_reason(&self) -> Option<&str> {
        self.reason.as_deref()
    }
}

/// `DELETE /webhooks/{webhook_id}`: Deletes a webhook (requires `MANAGE_WEBHOOKS`).
#[derive(Debug, Clone)]
pub struct DeleteWebhook {
    pub webhook_id: WebhookId,
    pub reason: Option<String>,
}

impl DeleteWebhook {
    #[must_use]
    pub fn new(webhook_id: WebhookId) -> Self {
        Self {
            webhook_id,
            reason: None,
        }
    }
}

audit_log_reason!(DeleteWebhook);

impl Request for DeleteWebhook {
    type Response = ();

    fn route(&self) -> Route {
        route!(DELETE "/webhooks/{webhook_id}", webhook_id = self.webhook_id)
    }

    fn audit_log_reason(&self) -> Option<&str> {
        self.reason.as_deref()
    }
}

/// `GET /webhooks/{webhook_id}/{webhook_token}`: Gets a webhook (with the token; `user` is not
/// included).
#[derive(Debug, Clone)]
pub struct GetWebhookByToken {
    pub webhook_id: WebhookId,
    pub webhook_token: WebhookToken,
}

impl GetWebhookByToken {
    #[must_use]
    pub fn new(webhook_id: WebhookId, webhook_token: WebhookToken) -> Self {
        Self {
            webhook_id,
            webhook_token,
        }
    }
}

impl Request for GetWebhookByToken {
    type Response = Webhook;

    fn route(&self) -> Route {
        route!(
            GET "/webhooks/{webhook_id}/{webhook_token}",
            webhook_id = self.webhook_id,
            webhook_token = self.webhook_token.expose(),
        )
    }

    fn auth(&self) -> Auth<'_> {
        Auth::None
    }
}

/// `PATCH /webhooks/{webhook_id}/{webhook_token}`: Updates a webhook (with the token; `channel_id`
/// is not allowed).
#[derive(Debug, Clone)]
pub struct UpdateWebhookByToken {
    pub webhook_id: WebhookId,
    pub webhook_token: WebhookToken,
    pub body: EditWebhook,
}

impl UpdateWebhookByToken {
    #[must_use]
    pub fn new(webhook_id: WebhookId, webhook_token: WebhookToken, body: EditWebhook) -> Self {
        Self {
            webhook_id,
            webhook_token,
            body,
        }
    }
}

impl Request for UpdateWebhookByToken {
    type Response = Webhook;

    fn route(&self) -> Route {
        route!(
            PATCH "/webhooks/{webhook_id}/{webhook_token}",
            webhook_id = self.webhook_id,
            webhook_token = self.webhook_token.expose(),
        )
    }

    fn body(&self) -> Result<Body, serde_json::Error> {
        Body::json(&self.body)
    }

    fn auth(&self) -> Auth<'_> {
        Auth::None
    }
}

/// `DELETE /webhooks/{webhook_id}/{webhook_token}`: Deletes a webhook (with the token).
#[derive(Debug, Clone)]
pub struct DeleteWebhookByToken {
    pub webhook_id: WebhookId,
    pub webhook_token: WebhookToken,
}

impl DeleteWebhookByToken {
    #[must_use]
    pub fn new(webhook_id: WebhookId, webhook_token: WebhookToken) -> Self {
        Self {
            webhook_id,
            webhook_token,
        }
    }
}

impl Request for DeleteWebhookByToken {
    type Response = ();

    fn route(&self) -> Route {
        route!(
            DELETE "/webhooks/{webhook_id}/{webhook_token}",
            webhook_id = self.webhook_id,
            webhook_token = self.webhook_token.expose(),
        )
    }

    fn auth(&self) -> Auth<'_> {
        Auth::None
    }
}

/// `POST /webhooks/{webhook_id}/{webhook_token}`: Sends a message with a webhook.
///
/// Interaction followups are also sent with this (the application ID as `webhook_id`
/// (`application_id.cast()`), and the interaction token as `webhook_token`
/// (`WebhookToken::from(&token)`)). Returns the sent message only when `wait=true`.
#[derive(Debug, Clone)]
pub struct ExecuteWebhook {
    pub webhook_id: WebhookId,
    pub webhook_token: WebhookToken,
    pub body: model::ExecuteWebhook,
    /// Files to attach. The `id` in the body's `attachments` is the index.
    pub files: Vec<File>,
    /// Whether to return the sent message (if false, 204, which becomes `None`; default false).
    pub wait: Option<bool>,
    /// The thread, if the message is in a thread.
    pub thread_id: Option<ChannelId>,
    /// Whether to allow `components` (non-interactive components) even for webhooks not owned by an
    /// application.
    pub with_components: Option<bool>,
}

impl ExecuteWebhook {
    #[must_use]
    pub fn new(
        webhook_id: WebhookId,
        webhook_token: WebhookToken,
        body: model::ExecuteWebhook,
    ) -> Self {
        Self {
            webhook_id,
            webhook_token,
            body,
            files: Vec::new(),
            wait: None,
            thread_id: None,
            with_components: None,
        }
    }

    /// Files to attach.
    #[must_use]
    pub fn files(mut self, files: Vec<File>) -> Self {
        self.files = files;
        self
    }
}

optional_setters!(ExecuteWebhook {
    wait: bool,
    thread_id: ChannelId,
    with_components: bool,
});

impl Request for ExecuteWebhook {
    type Response = Option<Message>;

    fn route(&self) -> Route {
        route!(
            POST "/webhooks/{webhook_id}/{webhook_token}",
            webhook_id = self.webhook_id,
            webhook_token = self.webhook_token.expose(),
        )
    }

    fn query(&self, query: &mut Query) {
        query.push("wait", &self.wait);
        query.push("thread_id", &self.thread_id);
        query.push("with_components", &self.with_components);
    }

    fn body(&self) -> Result<Body, serde_json::Error> {
        Body::json_with_files(&self.body, &self.files)
    }

    fn auth(&self) -> Auth<'_> {
        Auth::None
    }
}

/// `POST /webhooks/{webhook_id}/{webhook_token}/slack`: Sends to a webhook with a Slack-compatible
/// body.
///
/// The `OpenAPI` spec says the response is a JSON string (or null), but Discord reportedly
/// sometimes returns `ok` in a non-JSON form (`text/html` and so on; not verified). To read either,
/// the body is taken as is.
#[derive(Debug, Clone)]
pub struct ExecuteSlackCompatibleWebhook {
    pub webhook_id: WebhookId,
    pub webhook_token: WebhookToken,
    pub body: SlackWebhook,
    /// Whether to wait until the message is sent (default true).
    pub wait: Option<bool>,
    /// The thread, if the message is in a thread.
    pub thread_id: Option<ChannelId>,
}

impl ExecuteSlackCompatibleWebhook {
    #[must_use]
    pub fn new(webhook_id: WebhookId, webhook_token: WebhookToken, body: SlackWebhook) -> Self {
        Self {
            webhook_id,
            webhook_token,
            body,
            wait: None,
            thread_id: None,
        }
    }
}

optional_setters!(ExecuteSlackCompatibleWebhook {
    wait: bool,
    thread_id: ChannelId,
});

impl Request for ExecuteSlackCompatibleWebhook {
    type Response = RawResponse;

    fn route(&self) -> Route {
        route!(
            POST "/webhooks/{webhook_id}/{webhook_token}/slack",
            webhook_id = self.webhook_id,
            webhook_token = self.webhook_token.expose(),
        )
    }

    fn query(&self, query: &mut Query) {
        query.push("wait", &self.wait);
        query.push("thread_id", &self.thread_id);
    }

    fn body(&self) -> Result<Body, serde_json::Error> {
        Body::json(&self.body)
    }

    fn auth(&self) -> Auth<'_> {
        Auth::None
    }
}

/// `POST /webhooks/{webhook_id}/{webhook_token}/github`: Sends to a webhook with a
/// GitHub-compatible webhook body (the response body is discarded).
#[derive(Debug, Clone)]
pub struct ExecuteGithubCompatibleWebhook {
    pub webhook_id: WebhookId,
    pub webhook_token: WebhookToken,
    pub body: GithubWebhook,
    /// Whether to wait until the message is sent (default true).
    pub wait: Option<bool>,
    /// The thread, if the message is in a thread.
    pub thread_id: Option<ChannelId>,
}

impl ExecuteGithubCompatibleWebhook {
    #[must_use]
    pub fn new(webhook_id: WebhookId, webhook_token: WebhookToken, body: GithubWebhook) -> Self {
        Self {
            webhook_id,
            webhook_token,
            body,
            wait: None,
            thread_id: None,
        }
    }
}

optional_setters!(ExecuteGithubCompatibleWebhook {
    wait: bool,
    thread_id: ChannelId,
});

impl Request for ExecuteGithubCompatibleWebhook {
    type Response = IgnoredAny;

    fn route(&self) -> Route {
        route!(
            POST "/webhooks/{webhook_id}/{webhook_token}/github",
            webhook_id = self.webhook_id,
            webhook_token = self.webhook_token.expose(),
        )
    }

    fn query(&self, query: &mut Query) {
        query.push("wait", &self.wait);
        query.push("thread_id", &self.thread_id);
    }

    fn body(&self) -> Result<Body, serde_json::Error> {
        Body::json(&self.body)
    }

    fn auth(&self) -> Auth<'_> {
        Auth::None
    }
}

/// `GET /webhooks/{webhook_id}/{webhook_token}/messages/@original`: Gets the initial interaction
/// response message.
#[derive(Debug, Clone)]
pub struct GetOriginalWebhookMessage {
    pub webhook_id: WebhookId,
    pub webhook_token: WebhookToken,
    /// The thread, if the message is in a thread.
    pub thread_id: Option<ChannelId>,
}

impl GetOriginalWebhookMessage {
    #[must_use]
    pub fn new(webhook_id: WebhookId, webhook_token: WebhookToken) -> Self {
        Self {
            webhook_id,
            webhook_token,
            thread_id: None,
        }
    }
}

optional_setters!(GetOriginalWebhookMessage {
    thread_id: ChannelId,
});

impl Request for GetOriginalWebhookMessage {
    type Response = Message;

    fn route(&self) -> Route {
        route!(
            GET "/webhooks/{webhook_id}/{webhook_token}/messages/@original",
            webhook_id = self.webhook_id,
            webhook_token = self.webhook_token.expose(),
        )
    }

    fn query(&self, query: &mut Query) {
        query.push("thread_id", &self.thread_id);
    }

    fn auth(&self) -> Auth<'_> {
        Auth::None
    }
}

/// `PATCH /webhooks/{webhook_id}/{webhook_token}/messages/@original`: Edits the initial interaction
/// response message.
#[derive(Debug, Clone)]
pub struct UpdateOriginalWebhookMessage {
    pub webhook_id: WebhookId,
    pub webhook_token: WebhookToken,
    pub body: EditMessage,
    /// Files to attach. The `id` in the body's `attachments` is the index.
    pub files: Vec<File>,
    /// The thread, if the message is in a thread.
    pub thread_id: Option<ChannelId>,
    /// Whether to allow `components` (non-interactive components) even for webhooks not owned by an
    /// application.
    pub with_components: Option<bool>,
}

impl UpdateOriginalWebhookMessage {
    #[must_use]
    pub fn new(webhook_id: WebhookId, webhook_token: WebhookToken, body: EditMessage) -> Self {
        Self {
            webhook_id,
            webhook_token,
            body,
            files: Vec::new(),
            thread_id: None,
            with_components: None,
        }
    }

    /// Files to attach.
    #[must_use]
    pub fn files(mut self, files: Vec<File>) -> Self {
        self.files = files;
        self
    }
}

optional_setters!(UpdateOriginalWebhookMessage {
    thread_id: ChannelId,
    with_components: bool,
});

impl Request for UpdateOriginalWebhookMessage {
    type Response = Message;

    fn route(&self) -> Route {
        route!(
            PATCH "/webhooks/{webhook_id}/{webhook_token}/messages/@original",
            webhook_id = self.webhook_id,
            webhook_token = self.webhook_token.expose(),
        )
    }

    fn query(&self, query: &mut Query) {
        query.push("thread_id", &self.thread_id);
        query.push("with_components", &self.with_components);
    }

    fn body(&self) -> Result<Body, serde_json::Error> {
        Body::json_with_files(&self.body, &self.files)
    }

    fn auth(&self) -> Auth<'_> {
        Auth::None
    }
}

/// `DELETE /webhooks/{webhook_id}/{webhook_token}/messages/@original`: Deletes the initial
/// interaction response message.
#[derive(Debug, Clone)]
pub struct DeleteOriginalWebhookMessage {
    pub webhook_id: WebhookId,
    pub webhook_token: WebhookToken,
    /// The thread, if the message is in a thread.
    pub thread_id: Option<ChannelId>,
}

impl DeleteOriginalWebhookMessage {
    #[must_use]
    pub fn new(webhook_id: WebhookId, webhook_token: WebhookToken) -> Self {
        Self {
            webhook_id,
            webhook_token,
            thread_id: None,
        }
    }
}

optional_setters!(DeleteOriginalWebhookMessage {
    thread_id: ChannelId,
});

impl Request for DeleteOriginalWebhookMessage {
    type Response = ();

    fn route(&self) -> Route {
        route!(
            DELETE "/webhooks/{webhook_id}/{webhook_token}/messages/@original",
            webhook_id = self.webhook_id,
            webhook_token = self.webhook_token.expose(),
        )
    }

    fn query(&self, query: &mut Query) {
        query.push("thread_id", &self.thread_id);
    }

    fn auth(&self) -> Auth<'_> {
        Auth::None
    }
}

/// `GET /webhooks/{webhook_id}/{webhook_token}/messages/{message_id}`: Gets a message sent by the
/// webhook.
#[derive(Debug, Clone)]
pub struct GetWebhookMessage {
    pub webhook_id: WebhookId,
    pub webhook_token: WebhookToken,
    pub message_id: MessageId,
    /// The thread, if the message is in a thread.
    pub thread_id: Option<ChannelId>,
}

impl GetWebhookMessage {
    #[must_use]
    pub fn new(webhook_id: WebhookId, webhook_token: WebhookToken, message_id: MessageId) -> Self {
        Self {
            webhook_id,
            webhook_token,
            message_id,
            thread_id: None,
        }
    }
}

optional_setters!(GetWebhookMessage {
    thread_id: ChannelId,
});

impl Request for GetWebhookMessage {
    type Response = Message;

    fn route(&self) -> Route {
        route!(
            GET "/webhooks/{webhook_id}/{webhook_token}/messages/{message_id}",
            webhook_id = self.webhook_id,
            webhook_token = self.webhook_token.expose(),
            message_id = self.message_id,
        )
    }

    fn query(&self, query: &mut Query) {
        query.push("thread_id", &self.thread_id);
    }

    fn auth(&self) -> Auth<'_> {
        Auth::None
    }
}

/// `PATCH /webhooks/{webhook_id}/{webhook_token}/messages/{message_id}`: Edits a message sent by
/// the webhook.
#[derive(Debug, Clone)]
pub struct UpdateWebhookMessage {
    pub webhook_id: WebhookId,
    pub webhook_token: WebhookToken,
    pub message_id: MessageId,
    pub body: EditMessage,
    /// Files to attach. The `id` in the body's `attachments` is the index.
    pub files: Vec<File>,
    /// The thread, if the message is in a thread.
    pub thread_id: Option<ChannelId>,
    /// Whether to allow `components` (non-interactive components) even for webhooks not owned by an
    /// application.
    pub with_components: Option<bool>,
}

impl UpdateWebhookMessage {
    #[must_use]
    pub fn new(
        webhook_id: WebhookId,
        webhook_token: WebhookToken,
        message_id: MessageId,
        body: EditMessage,
    ) -> Self {
        Self {
            webhook_id,
            webhook_token,
            message_id,
            body,
            files: Vec::new(),
            thread_id: None,
            with_components: None,
        }
    }

    /// Files to attach.
    #[must_use]
    pub fn files(mut self, files: Vec<File>) -> Self {
        self.files = files;
        self
    }
}

optional_setters!(UpdateWebhookMessage {
    thread_id: ChannelId,
    with_components: bool,
});

impl Request for UpdateWebhookMessage {
    type Response = Message;

    fn route(&self) -> Route {
        route!(
            PATCH "/webhooks/{webhook_id}/{webhook_token}/messages/{message_id}",
            webhook_id = self.webhook_id,
            webhook_token = self.webhook_token.expose(),
            message_id = self.message_id,
        )
    }

    fn query(&self, query: &mut Query) {
        query.push("thread_id", &self.thread_id);
        query.push("with_components", &self.with_components);
    }

    fn body(&self) -> Result<Body, serde_json::Error> {
        Body::json_with_files(&self.body, &self.files)
    }

    fn auth(&self) -> Auth<'_> {
        Auth::None
    }
}

/// `DELETE /webhooks/{webhook_id}/{webhook_token}/messages/{message_id}`: Deletes a message sent by
/// the webhook.
#[derive(Debug, Clone)]
pub struct DeleteWebhookMessage {
    pub webhook_id: WebhookId,
    pub webhook_token: WebhookToken,
    pub message_id: MessageId,
    /// The thread, if the message is in a thread.
    pub thread_id: Option<ChannelId>,
}

impl DeleteWebhookMessage {
    #[must_use]
    pub fn new(webhook_id: WebhookId, webhook_token: WebhookToken, message_id: MessageId) -> Self {
        Self {
            webhook_id,
            webhook_token,
            message_id,
            thread_id: None,
        }
    }
}

optional_setters!(DeleteWebhookMessage {
    thread_id: ChannelId,
});

impl Request for DeleteWebhookMessage {
    type Response = ();

    fn route(&self) -> Route {
        route!(
            DELETE "/webhooks/{webhook_id}/{webhook_token}/messages/{message_id}",
            webhook_id = self.webhook_id,
            webhook_token = self.webhook_token.expose(),
            message_id = self.message_id,
        )
    }

    fn query(&self, query: &mut Query) {
        query.push("thread_id", &self.thread_id);
    }

    fn auth(&self) -> Auth<'_> {
        Auth::None
    }
}
