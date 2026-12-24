//! Messages and pins.

use oxicord_model::{
    self as model, AuthorType, BulkDeleteMessageIds, ChannelId, EditMessage, GuildId, Message,
    MessageId, MessageSearchResults, PinnedMessages, RoleId, SearchEmbedType, SearchHas,
    SearchResult, SortingMode, SortingOrder, Timestamp, UserId,
};

use crate::route::route;
use crate::{Body, File, Query, Request, Route};

/// `GET /channels/{channel_id}/messages`: Lists the channel's messages (newest first).
///
/// Only one of `around` / `before` / `after` may be used. The `OpenAPI` spec says the
/// response may be null, so this returns an `Option`.
#[derive(Debug, Clone, Copy)]
pub struct ListMessages {
    pub channel_id: ChannelId,
    /// Messages around this message.
    pub around: Option<MessageId>,
    /// Messages before this message.
    pub before: Option<MessageId>,
    /// Messages after this message.
    pub after: Option<MessageId>,
    /// Number of results (1-100, default 50).
    pub limit: Option<u32>,
}

impl ListMessages {
    #[must_use]
    pub fn new(channel_id: ChannelId) -> Self {
        Self {
            channel_id,
            around: None,
            before: None,
            after: None,
            limit: None,
        }
    }
}

optional_setters!(ListMessages {
    around: MessageId,
    before: MessageId,
    after: MessageId,
    limit: u32,
});

impl Request for ListMessages {
    type Response = Option<Vec<Message>>;

    fn route(&self) -> Route {
        route!(GET "/channels/{channel_id}/messages", channel_id = self.channel_id)
    }

    fn query(&self, query: &mut Query) {
        query.push("around", &self.around);
        query.push("before", &self.before);
        query.push("after", &self.after);
        query.push("limit", &self.limit);
    }
}

/// `POST /channels/{channel_id}/messages`: Sends a message.
///
/// Put files in `files` (sent as `files[n]`). Set the `id` in the body's `attachments` to the
/// index in `files`.
#[derive(Debug, Clone)]
pub struct CreateMessage {
    pub channel_id: ChannelId,
    pub body: model::CreateMessage,
    pub files: Vec<File>,
}

impl CreateMessage {
    #[must_use]
    pub fn new(channel_id: ChannelId, body: model::CreateMessage) -> Self {
        Self {
            channel_id,
            body,
            files: Vec::new(),
        }
    }

    /// Files to send.
    #[must_use]
    pub fn files(mut self, files: Vec<File>) -> Self {
        self.files = files;
        self
    }
}

impl Request for CreateMessage {
    type Response = Message;

    fn route(&self) -> Route {
        route!(POST "/channels/{channel_id}/messages", channel_id = self.channel_id)
    }

    fn body(&self) -> Result<Body, serde_json::Error> {
        Body::json_with_files(&self.body, &self.files)
    }
}

/// `GET /channels/{channel_id}/messages/{message_id}`: Gets a single message.
#[derive(Debug, Clone, Copy)]
pub struct GetMessage {
    pub channel_id: ChannelId,
    pub message_id: MessageId,
}

impl GetMessage {
    #[must_use]
    pub fn new(channel_id: ChannelId, message_id: MessageId) -> Self {
        Self {
            channel_id,
            message_id,
        }
    }
}

impl Request for GetMessage {
    type Response = Message;

    fn route(&self) -> Route {
        route!(
            GET "/channels/{channel_id}/messages/{message_id}",
            channel_id = self.channel_id,
            message_id = self.message_id,
        )
    }
}

/// `PATCH /channels/{channel_id}/messages/{message_id}`: Edits a message.
///
/// Put new files in `files`. The body's `attachments` must list all attachments, both the
/// ones to keep and the new ones.
#[derive(Debug, Clone)]
pub struct UpdateMessage {
    pub channel_id: ChannelId,
    pub message_id: MessageId,
    pub body: EditMessage,
    pub files: Vec<File>,
}

impl UpdateMessage {
    #[must_use]
    pub fn new(channel_id: ChannelId, message_id: MessageId, body: EditMessage) -> Self {
        Self {
            channel_id,
            message_id,
            body,
            files: Vec::new(),
        }
    }

    /// New files to send.
    #[must_use]
    pub fn files(mut self, files: Vec<File>) -> Self {
        self.files = files;
        self
    }
}

impl Request for UpdateMessage {
    type Response = Message;

    fn route(&self) -> Route {
        route!(
            PATCH "/channels/{channel_id}/messages/{message_id}",
            channel_id = self.channel_id,
            message_id = self.message_id,
        )
    }

    fn body(&self) -> Result<Body, serde_json::Error> {
        Body::json_with_files(&self.body, &self.files)
    }
}

/// `DELETE /channels/{channel_id}/messages/{message_id}`: Deletes a message
/// (requires `MANAGE_MESSAGES` for other users' messages).
#[derive(Debug, Clone, Copy)]
pub struct DeleteMessage {
    pub channel_id: ChannelId,
    pub message_id: MessageId,
}

impl DeleteMessage {
    #[must_use]
    pub fn new(channel_id: ChannelId, message_id: MessageId) -> Self {
        Self {
            channel_id,
            message_id,
        }
    }
}

impl Request for DeleteMessage {
    type Response = ();

    fn route(&self) -> Route {
        route!(
            DELETE "/channels/{channel_id}/messages/{message_id}",
            channel_id = self.channel_id,
            message_id = self.message_id,
        )
    }
}

/// `POST /channels/{channel_id}/messages/bulk-delete`: Deletes messages in bulk
/// (requires `MANAGE_MESSAGES`; 2-100 messages, no older than 14 days).
#[derive(Debug, Clone)]
pub struct BulkDeleteMessages {
    pub channel_id: ChannelId,
    pub body: BulkDeleteMessageIds,
    pub reason: Option<String>,
}

impl BulkDeleteMessages {
    #[must_use]
    pub fn new(channel_id: ChannelId, body: BulkDeleteMessageIds) -> Self {
        Self {
            channel_id,
            body,
            reason: None,
        }
    }
}

audit_log_reason!(BulkDeleteMessages);

impl Request for BulkDeleteMessages {
    type Response = ();

    fn route(&self) -> Route {
        route!(POST "/channels/{channel_id}/messages/bulk-delete", channel_id = self.channel_id)
    }

    fn body(&self) -> Result<Body, serde_json::Error> {
        Body::json(&self.body)
    }

    fn audit_log_reason(&self) -> Option<&str> {
        self.reason.as_deref()
    }
}

/// `POST /channels/{channel_id}/messages/{message_id}/crosspost`: Crossposts a message in an
/// announcement channel to the following channels.
#[derive(Debug, Clone, Copy)]
pub struct CrosspostMessage {
    pub channel_id: ChannelId,
    pub message_id: MessageId,
}

impl CrosspostMessage {
    #[must_use]
    pub fn new(channel_id: ChannelId, message_id: MessageId) -> Self {
        Self {
            channel_id,
            message_id,
        }
    }
}

impl Request for CrosspostMessage {
    type Response = Message;

    fn route(&self) -> Route {
        route!(
            POST "/channels/{channel_id}/messages/{message_id}/crosspost",
            channel_id = self.channel_id,
            message_id = self.message_id,
        )
    }
}

/// `GET /channels/{channel_id}/messages/pins`: Lists pinned messages (newest first).
#[derive(Debug, Clone, Copy)]
pub struct ListPins {
    pub channel_id: ChannelId,
    /// Messages pinned before this time.
    pub before: Option<Timestamp>,
    /// Number of results (1-50, default 50).
    pub limit: Option<u32>,
}

impl ListPins {
    #[must_use]
    pub fn new(channel_id: ChannelId) -> Self {
        Self {
            channel_id,
            before: None,
            limit: None,
        }
    }
}

optional_setters!(ListPins {
    before: Timestamp,
    limit: u32,
});

impl Request for ListPins {
    type Response = PinnedMessages;

    fn route(&self) -> Route {
        route!(GET "/channels/{channel_id}/messages/pins", channel_id = self.channel_id)
    }

    fn query(&self, query: &mut Query) {
        query.push("before", &self.before);
        query.push("limit", &self.limit);
    }
}

/// `PUT /channels/{channel_id}/messages/pins/{message_id}`: Pins a message
/// (requires `PIN_MESSAGES`).
#[derive(Debug, Clone)]
pub struct CreatePin {
    pub channel_id: ChannelId,
    pub message_id: MessageId,
    pub reason: Option<String>,
}

impl CreatePin {
    #[must_use]
    pub fn new(channel_id: ChannelId, message_id: MessageId) -> Self {
        Self {
            channel_id,
            message_id,
            reason: None,
        }
    }
}

audit_log_reason!(CreatePin);

impl Request for CreatePin {
    type Response = ();

    fn route(&self) -> Route {
        route!(
            PUT "/channels/{channel_id}/messages/pins/{message_id}",
            channel_id = self.channel_id,
            message_id = self.message_id,
        )
    }

    fn audit_log_reason(&self) -> Option<&str> {
        self.reason.as_deref()
    }
}

/// `DELETE /channels/{channel_id}/messages/pins/{message_id}`: Unpins a message
/// (requires `PIN_MESSAGES`).
#[derive(Debug, Clone)]
pub struct DeletePin {
    pub channel_id: ChannelId,
    pub message_id: MessageId,
    pub reason: Option<String>,
}

impl DeletePin {
    #[must_use]
    pub fn new(channel_id: ChannelId, message_id: MessageId) -> Self {
        Self {
            channel_id,
            message_id,
            reason: None,
        }
    }
}

audit_log_reason!(DeletePin);

impl Request for DeletePin {
    type Response = ();

    fn route(&self) -> Route {
        route!(
            DELETE "/channels/{channel_id}/messages/pins/{message_id}",
            channel_id = self.channel_id,
            message_id = self.message_id,
        )
    }

    fn audit_log_reason(&self) -> Option<&str> {
        self.reason.as_deref()
    }
}

/// `GET /channels/{channel_id}/pins`: Lists pinned messages (legacy form; use [`ListPins`]).
///
/// The `OpenAPI` spec says the response may be null, so this returns an `Option`.
#[derive(Debug, Clone, Copy)]
pub struct DeprecatedListPins {
    pub channel_id: ChannelId,
}

impl DeprecatedListPins {
    #[must_use]
    pub fn new(channel_id: ChannelId) -> Self {
        Self { channel_id }
    }
}

impl Request for DeprecatedListPins {
    type Response = Option<Vec<Message>>;

    fn route(&self) -> Route {
        route!(GET "/channels/{channel_id}/pins", channel_id = self.channel_id)
    }
}

/// `PUT /channels/{channel_id}/pins/{message_id}`: Pins a message
/// (legacy form; use [`CreatePin`]).
#[derive(Debug, Clone, Copy)]
pub struct DeprecatedCreatePin {
    pub channel_id: ChannelId,
    pub message_id: MessageId,
}

impl DeprecatedCreatePin {
    #[must_use]
    pub fn new(channel_id: ChannelId, message_id: MessageId) -> Self {
        Self {
            channel_id,
            message_id,
        }
    }
}

impl Request for DeprecatedCreatePin {
    type Response = ();

    fn route(&self) -> Route {
        route!(
            PUT "/channels/{channel_id}/pins/{message_id}",
            channel_id = self.channel_id,
            message_id = self.message_id,
        )
    }
}

/// `DELETE /channels/{channel_id}/pins/{message_id}`: Unpins a message
/// (legacy form; use [`DeletePin`]).
#[derive(Debug, Clone, Copy)]
pub struct DeprecatedDeletePin {
    pub channel_id: ChannelId,
    pub message_id: MessageId,
}

impl DeprecatedDeletePin {
    #[must_use]
    pub fn new(channel_id: ChannelId, message_id: MessageId) -> Self {
        Self {
            channel_id,
            message_id,
        }
    }
}

impl Request for DeprecatedDeletePin {
    type Response = ();

    fn route(&self) -> Route {
        route!(
            DELETE "/channels/{channel_id}/pins/{message_id}",
            channel_id = self.channel_id,
            message_id = self.message_id,
        )
    }
}

/// `GET /guilds/{guild_id}/messages/search`: Searches the guild's messages
/// (requires `READ_MESSAGE_HISTORY`).
///
/// Returns [`SearchResult::IndexNotReady`] (202) if the index is not ready yet. Array
/// filters are sent by repeating the same name (`?author_id=1&author_id=2`).
#[derive(Debug, Clone)]
pub struct GuildSearch {
    pub guild_id: GuildId,
    /// Sort order (default newest first).
    pub sort_by: Option<SortingMode>,
    /// Ascending or descending.
    pub sort_order: Option<SortingOrder>,
    /// Words the content contains (up to 1024 characters).
    pub content: Option<String>,
    /// Number of words allowed between the search words (0-100).
    pub slop: Option<u32>,
    /// Message authors.
    pub author_id: Option<Vec<UserId>>,
    /// Types of message authors.
    pub author_type: Option<Vec<AuthorType>>,
    /// Mentioned users.
    pub mentions: Option<Vec<UserId>>,
    /// Mentioned roles.
    pub mentions_role_id: Option<Vec<RoleId>>,
    /// Authors of the replied-to messages.
    pub replied_to_user_id: Option<Vec<UserId>>,
    /// Replied-to messages.
    pub replied_to_message_id: Option<Vec<MessageId>>,
    /// Whether the message mentions @everyone.
    pub mention_everyone: Option<bool>,
    /// Messages after this message.
    pub min_id: Option<MessageId>,
    /// Messages before this message.
    pub max_id: Option<MessageId>,
    /// Number of results (1-25, default 25).
    pub limit: Option<u32>,
    /// Number of results to skip (0-9975).
    pub offset: Option<u32>,
    /// Things the message has.
    pub has: Option<Vec<SearchHas>>,
    /// Host names of links.
    pub link_hostname: Option<Vec<String>>,
    /// Providers of embeds.
    pub embed_provider: Option<Vec<String>>,
    /// Types of embeds.
    pub embed_type: Option<Vec<SearchEmbedType>>,
    /// File extensions of attachments.
    pub attachment_extension: Option<Vec<String>>,
    /// File names of attachments.
    pub attachment_filename: Option<Vec<String>>,
    /// Whether the message is pinned.
    pub pinned: Option<bool>,
    /// Whether to include age-restricted channels.
    pub include_nsfw: Option<bool>,
    /// Channels to search (up to 500).
    pub channel_id: Option<Vec<ChannelId>>,
}

impl GuildSearch {
    #[must_use]
    pub fn new(guild_id: GuildId) -> Self {
        Self {
            guild_id,
            sort_by: None,
            sort_order: None,
            content: None,
            slop: None,
            author_id: None,
            author_type: None,
            mentions: None,
            mentions_role_id: None,
            replied_to_user_id: None,
            replied_to_message_id: None,
            mention_everyone: None,
            min_id: None,
            max_id: None,
            limit: None,
            offset: None,
            has: None,
            link_hostname: None,
            embed_provider: None,
            embed_type: None,
            attachment_extension: None,
            attachment_filename: None,
            pinned: None,
            include_nsfw: None,
            channel_id: None,
        }
    }
}

optional_setters!(GuildSearch {
    sort_by: SortingMode,
    sort_order: SortingOrder,
    content: into String,
    slop: u32,
    author_id: Vec<UserId>,
    author_type: Vec<AuthorType>,
    mentions: Vec<UserId>,
    mentions_role_id: Vec<RoleId>,
    replied_to_user_id: Vec<UserId>,
    replied_to_message_id: Vec<MessageId>,
    mention_everyone: bool,
    min_id: MessageId,
    max_id: MessageId,
    limit: u32,
    offset: u32,
    has: Vec<SearchHas>,
    link_hostname: Vec<String>,
    embed_provider: Vec<String>,
    embed_type: Vec<SearchEmbedType>,
    attachment_extension: Vec<String>,
    attachment_filename: Vec<String>,
    pinned: bool,
    include_nsfw: bool,
    channel_id: Vec<ChannelId>,
});

impl Request for GuildSearch {
    type Response = SearchResult<MessageSearchResults>;

    fn route(&self) -> Route {
        route!(GET "/guilds/{guild_id}/messages/search", guild_id = self.guild_id)
    }

    fn query(&self, query: &mut Query) {
        query.push("sort_by", &self.sort_by);
        query.push("sort_order", &self.sort_order);
        query.push("content", &self.content);
        query.push("slop", &self.slop);
        query.push("author_id", &self.author_id);
        query.push("author_type", &self.author_type);
        query.push("mentions", &self.mentions);
        query.push("mentions_role_id", &self.mentions_role_id);
        query.push("replied_to_user_id", &self.replied_to_user_id);
        query.push("replied_to_message_id", &self.replied_to_message_id);
        query.push("mention_everyone", &self.mention_everyone);
        query.push("min_id", &self.min_id);
        query.push("max_id", &self.max_id);
        query.push("limit", &self.limit);
        query.push("offset", &self.offset);
        query.push("has", &self.has);
        query.push("link_hostname", &self.link_hostname);
        query.push("embed_provider", &self.embed_provider);
        query.push("embed_type", &self.embed_type);
        query.push("attachment_extension", &self.attachment_extension);
        query.push("attachment_filename", &self.attachment_filename);
        query.push("pinned", &self.pinned);
        query.push("include_nsfw", &self.include_nsfw);
        query.push("channel_id", &self.channel_id);
    }
}
