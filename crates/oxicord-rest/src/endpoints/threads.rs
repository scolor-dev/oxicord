//! Threads and their members.

use oxicord_model::{
    self as model, Channel, ChannelId, GuildId, MessageId, SearchResult, SortingOrder, ThreadList,
    ThreadMember, ThreadSearchTagSetting, ThreadSearchTags, ThreadSortingMode, Timestamp, UserId,
};

use crate::route::route;
use crate::{Body, File, Query, Request, Route};

/// `POST /channels/{channel_id}/messages/{message_id}/threads`: Creates a thread from a message.
#[derive(Debug, Clone)]
pub struct CreateThreadFromMessage {
    pub channel_id: ChannelId,
    pub message_id: MessageId,
    pub body: model::CreateThread,
    pub reason: Option<String>,
}

impl CreateThreadFromMessage {
    #[must_use]
    pub fn new(channel_id: ChannelId, message_id: MessageId, body: model::CreateThread) -> Self {
        Self {
            channel_id,
            message_id,
            body,
            reason: None,
        }
    }
}

audit_log_reason!(CreateThreadFromMessage);

impl Request for CreateThreadFromMessage {
    type Response = Channel;

    fn route(&self) -> Route {
        route!(
            POST "/channels/{channel_id}/messages/{message_id}/threads",
            channel_id = self.channel_id,
            message_id = self.message_id,
        )
    }

    fn body(&self) -> Result<Body, serde_json::Error> {
        Body::json(&self.body)
    }

    fn audit_log_reason(&self) -> Option<&str> {
        self.reason.as_deref()
    }
}

/// `POST /channels/{channel_id}/threads`: Creates a thread without a message. In forum and
/// media channels, creates a post together with its first message (`message`).
///
/// Put files for the first message in `files` (sent as `files[n]`).
#[derive(Debug, Clone)]
pub struct CreateThread {
    pub channel_id: ChannelId,
    pub body: model::CreateThread,
    pub files: Vec<File>,
    pub reason: Option<String>,
}

impl CreateThread {
    #[must_use]
    pub fn new(channel_id: ChannelId, body: model::CreateThread) -> Self {
        Self {
            channel_id,
            body,
            files: Vec::new(),
            reason: None,
        }
    }

    /// Files to attach to the first message.
    #[must_use]
    pub fn files(mut self, files: Vec<File>) -> Self {
        self.files = files;
        self
    }
}

audit_log_reason!(CreateThread);

impl Request for CreateThread {
    type Response = Channel;

    fn route(&self) -> Route {
        route!(POST "/channels/{channel_id}/threads", channel_id = self.channel_id)
    }

    fn body(&self) -> Result<Body, serde_json::Error> {
        Body::json_with_files(&self.body, &self.files)
    }

    fn audit_log_reason(&self) -> Option<&str> {
        self.reason.as_deref()
    }
}

/// `PUT /channels/{channel_id}/thread-members/@me`: Joins a thread.
#[derive(Debug, Clone, Copy)]
pub struct JoinThread {
    pub channel_id: ChannelId,
}

impl JoinThread {
    #[must_use]
    pub fn new(channel_id: ChannelId) -> Self {
        Self { channel_id }
    }
}

impl Request for JoinThread {
    type Response = ();

    fn route(&self) -> Route {
        route!(PUT "/channels/{channel_id}/thread-members/@me", channel_id = self.channel_id)
    }
}

/// `DELETE /channels/{channel_id}/thread-members/@me`: Leaves a thread.
#[derive(Debug, Clone, Copy)]
pub struct LeaveThread {
    pub channel_id: ChannelId,
}

impl LeaveThread {
    #[must_use]
    pub fn new(channel_id: ChannelId) -> Self {
        Self { channel_id }
    }
}

impl Request for LeaveThread {
    type Response = ();

    fn route(&self) -> Route {
        route!(DELETE "/channels/{channel_id}/thread-members/@me", channel_id = self.channel_id)
    }
}

/// `PUT /channels/{channel_id}/thread-members/{user_id}`: Adds another user to a thread.
#[derive(Debug, Clone, Copy)]
pub struct AddThreadMember {
    pub channel_id: ChannelId,
    pub user_id: UserId,
}

impl AddThreadMember {
    #[must_use]
    pub fn new(channel_id: ChannelId, user_id: UserId) -> Self {
        Self {
            channel_id,
            user_id,
        }
    }
}

impl Request for AddThreadMember {
    type Response = ();

    fn route(&self) -> Route {
        route!(
            PUT "/channels/{channel_id}/thread-members/{user_id}",
            channel_id = self.channel_id,
            user_id = self.user_id,
        )
    }
}

/// `DELETE /channels/{channel_id}/thread-members/{user_id}`: Removes another user from a thread.
#[derive(Debug, Clone, Copy)]
pub struct DeleteThreadMember {
    pub channel_id: ChannelId,
    pub user_id: UserId,
}

impl DeleteThreadMember {
    #[must_use]
    pub fn new(channel_id: ChannelId, user_id: UserId) -> Self {
        Self {
            channel_id,
            user_id,
        }
    }
}

impl Request for DeleteThreadMember {
    type Response = ();

    fn route(&self) -> Route {
        route!(
            DELETE "/channels/{channel_id}/thread-members/{user_id}",
            channel_id = self.channel_id,
            user_id = self.user_id,
        )
    }
}

/// `GET /channels/{channel_id}/thread-members/{user_id}`: Gets one thread member.
#[derive(Debug, Clone, Copy)]
pub struct GetThreadMember {
    pub channel_id: ChannelId,
    pub user_id: UserId,
    /// Whether to also include member information (`member`).
    pub with_member: Option<bool>,
}

impl GetThreadMember {
    #[must_use]
    pub fn new(channel_id: ChannelId, user_id: UserId) -> Self {
        Self {
            channel_id,
            user_id,
            with_member: None,
        }
    }
}

optional_setters!(GetThreadMember { with_member: bool });

impl Request for GetThreadMember {
    type Response = ThreadMember;

    fn route(&self) -> Route {
        route!(
            GET "/channels/{channel_id}/thread-members/{user_id}",
            channel_id = self.channel_id,
            user_id = self.user_id,
        )
    }

    fn query(&self, query: &mut Query) {
        query.push("with_member", &self.with_member);
    }
}

/// `GET /channels/{channel_id}/thread-members`: Lists the thread's members
/// (requires the `GUILD_MEMBERS` intent).
#[derive(Debug, Clone, Copy)]
pub struct ListThreadMembers {
    pub channel_id: ChannelId,
    /// Whether to also include member information (`member`). If true, results are paginated with
    /// `limit` and `after`.
    pub with_member: Option<bool>,
    /// Number of results (1-100, default 100).
    pub limit: Option<u32>,
    /// Users after this user.
    pub after: Option<UserId>,
}

impl ListThreadMembers {
    #[must_use]
    pub fn new(channel_id: ChannelId) -> Self {
        Self {
            channel_id,
            with_member: None,
            limit: None,
            after: None,
        }
    }
}

optional_setters!(ListThreadMembers {
    with_member: bool,
    limit: u32,
    after: UserId,
});

impl Request for ListThreadMembers {
    type Response = Vec<ThreadMember>;

    fn route(&self) -> Route {
        route!(GET "/channels/{channel_id}/thread-members", channel_id = self.channel_id)
    }

    fn query(&self, query: &mut Query) {
        query.push("with_member", &self.with_member);
        query.push("limit", &self.limit);
        query.push("after", &self.after);
    }
}

/// `GET /channels/{channel_id}/threads/archived/public`: Lists archived public threads
/// (most recently archived first).
#[derive(Debug, Clone, Copy)]
pub struct ListPublicArchivedThreads {
    pub channel_id: ChannelId,
    /// Threads archived before this time.
    pub before: Option<Timestamp>,
    /// Number of results (2-100).
    pub limit: Option<u32>,
}

impl ListPublicArchivedThreads {
    #[must_use]
    pub fn new(channel_id: ChannelId) -> Self {
        Self {
            channel_id,
            before: None,
            limit: None,
        }
    }
}

optional_setters!(ListPublicArchivedThreads {
    before: Timestamp,
    limit: u32,
});

impl Request for ListPublicArchivedThreads {
    type Response = ThreadList;

    fn route(&self) -> Route {
        route!(GET "/channels/{channel_id}/threads/archived/public", channel_id = self.channel_id)
    }

    fn query(&self, query: &mut Query) {
        query.push("before", &self.before);
        query.push("limit", &self.limit);
    }
}

/// `GET /channels/{channel_id}/threads/archived/private`: Lists archived private threads
/// (requires `MANAGE_THREADS`; most recently archived first).
#[derive(Debug, Clone, Copy)]
pub struct ListPrivateArchivedThreads {
    pub channel_id: ChannelId,
    /// Threads archived before this time.
    pub before: Option<Timestamp>,
    /// Number of results (2-100).
    pub limit: Option<u32>,
}

impl ListPrivateArchivedThreads {
    #[must_use]
    pub fn new(channel_id: ChannelId) -> Self {
        Self {
            channel_id,
            before: None,
            limit: None,
        }
    }
}

optional_setters!(ListPrivateArchivedThreads {
    before: Timestamp,
    limit: u32,
});

impl Request for ListPrivateArchivedThreads {
    type Response = ThreadList;

    fn route(&self) -> Route {
        route!(GET "/channels/{channel_id}/threads/archived/private", channel_id = self.channel_id)
    }

    fn query(&self, query: &mut Query) {
        query.push("before", &self.before);
        query.push("limit", &self.limit);
    }
}

/// `GET /channels/{channel_id}/users/@me/threads/archived/private`: Lists archived private
/// threads that the current user has joined (newest ID first).
#[derive(Debug, Clone, Copy)]
pub struct ListMyPrivateArchivedThreads {
    pub channel_id: ChannelId,
    /// Threads before this thread.
    pub before: Option<ChannelId>,
    /// Number of results (2-100).
    pub limit: Option<u32>,
}

impl ListMyPrivateArchivedThreads {
    #[must_use]
    pub fn new(channel_id: ChannelId) -> Self {
        Self {
            channel_id,
            before: None,
            limit: None,
        }
    }
}

optional_setters!(ListMyPrivateArchivedThreads {
    before: ChannelId,
    limit: u32,
});

impl Request for ListMyPrivateArchivedThreads {
    type Response = ThreadList;

    fn route(&self) -> Route {
        route!(
            GET "/channels/{channel_id}/users/@me/threads/archived/private",
            channel_id = self.channel_id,
        )
    }

    fn query(&self, query: &mut Query) {
        query.push("before", &self.before);
        query.push("limit", &self.limit);
    }
}

/// `GET /channels/{channel_id}/threads/search`: Searches the channel's threads.
///
/// Returns [`SearchResult::IndexNotReady`] (202) if the index is not ready yet.
#[derive(Debug, Clone)]
pub struct ThreadSearch {
    pub channel_id: ChannelId,
    /// Words the name contains (up to 100 characters).
    pub name: Option<String>,
    /// Number of words allowed between the search words (0-100).
    pub slop: Option<u32>,
    /// Threads after this thread.
    pub min_id: Option<ChannelId>,
    /// Threads before this thread.
    pub max_id: Option<ChannelId>,
    /// Applied tags (up to 20).
    pub tag: Option<ThreadSearchTags>,
    /// Whether the thread must have all of the tags or any of them.
    pub tag_setting: Option<ThreadSearchTagSetting>,
    /// Whether to search archived threads.
    pub archived: Option<bool>,
    /// Sort order.
    pub sort_by: Option<ThreadSortingMode>,
    /// Ascending or descending.
    pub sort_order: Option<SortingOrder>,
    /// Number of results (1-25).
    pub limit: Option<u32>,
    /// Number of results to skip (0-9975).
    pub offset: Option<u32>,
}

impl ThreadSearch {
    #[must_use]
    pub fn new(channel_id: ChannelId) -> Self {
        Self {
            channel_id,
            name: None,
            slop: None,
            min_id: None,
            max_id: None,
            tag: None,
            tag_setting: None,
            archived: None,
            sort_by: None,
            sort_order: None,
            limit: None,
            offset: None,
        }
    }
}

optional_setters!(ThreadSearch {
    name: into String,
    slop: u32,
    min_id: ChannelId,
    max_id: ChannelId,
    tag: ThreadSearchTags,
    tag_setting: ThreadSearchTagSetting,
    archived: bool,
    sort_by: ThreadSortingMode,
    sort_order: SortingOrder,
    limit: u32,
    offset: u32,
});

impl Request for ThreadSearch {
    type Response = SearchResult<ThreadList>;

    fn route(&self) -> Route {
        route!(GET "/channels/{channel_id}/threads/search", channel_id = self.channel_id)
    }

    fn query(&self, query: &mut Query) {
        query.push("name", &self.name);
        query.push("slop", &self.slop);
        query.push("min_id", &self.min_id);
        query.push("max_id", &self.max_id);
        query.push("tag", &self.tag);
        query.push("tag_setting", &self.tag_setting);
        query.push("archived", &self.archived);
        query.push("sort_by", &self.sort_by);
        query.push("sort_order", &self.sort_order);
        query.push("limit", &self.limit);
        query.push("offset", &self.offset);
    }
}

/// `GET /guilds/{guild_id}/threads/active`: Lists the guild's unarchived threads
/// (both public and private).
#[derive(Debug, Clone, Copy)]
pub struct GetActiveGuildThreads {
    pub guild_id: GuildId,
}

impl GetActiveGuildThreads {
    #[must_use]
    pub fn new(guild_id: GuildId) -> Self {
        Self { guild_id }
    }
}

impl Request for GetActiveGuildThreads {
    type Response = ThreadList;

    fn route(&self) -> Route {
        route!(GET "/guilds/{guild_id}/threads/active", guild_id = self.guild_id)
    }
}
