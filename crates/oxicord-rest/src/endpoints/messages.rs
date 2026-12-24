//! メッセージとピン留め。

use oxicord_model::{
    self as model, AuthorType, BulkDeleteMessageIds, ChannelId, EditMessage, GuildId, Message,
    MessageId, MessageSearchResults, PinnedMessages, RoleId, SearchEmbedType, SearchHas,
    SearchResult, SortingMode, SortingOrder, Timestamp, UserId,
};

use crate::route::route;
use crate::{Body, File, Query, Request, Route};

/// `GET /channels/{channel_id}/messages`: チャンネルのメッセージ (新しい順)。
///
/// `around` / `before` / `after` はどれか 1 つだけ使える。
/// 仕様では応答が null のこともあるので、`Option` で返す。
#[derive(Debug, Clone, Copy)]
pub struct ListMessages {
    pub channel_id: ChannelId,
    /// このメッセージの前後。
    pub around: Option<MessageId>,
    /// このメッセージより前。
    pub before: Option<MessageId>,
    /// このメッセージより後。
    pub after: Option<MessageId>,
    /// 数 (1-100。既定は 50)。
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

/// `POST /channels/{channel_id}/messages`: メッセージを送る。
///
/// ファイルは `files` に入れる (`files[n]` で送る)。本文の `attachments` の `id` には
/// `files` の中の位置を入れる。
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

    /// 送るファイル。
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

/// `GET /channels/{channel_id}/messages/{message_id}`: メッセージ 1 つ。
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

/// `PATCH /channels/{channel_id}/messages/{message_id}`: メッセージを編集する。
///
/// 新しいファイルは `files` に入れる。本文の `attachments` には、残すものと新しいものを
/// すべて入れる。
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

    /// 新しく送るファイル。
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

/// `DELETE /channels/{channel_id}/messages/{message_id}`: メッセージを消す
/// (ほかの人のものは `MANAGE_MESSAGES`)。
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

/// `POST /channels/{channel_id}/messages/bulk-delete`: メッセージをまとめて消す
/// (`MANAGE_MESSAGES`。2-100 個、14 日以内のもの)。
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

/// `POST /channels/{channel_id}/messages/{message_id}/crosspost`: アナウンスチャンネルの
/// メッセージを、フォローしているチャンネルに配る。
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

/// `GET /channels/{channel_id}/messages/pins`: ピン留めされたメッセージ (新しい順)。
#[derive(Debug, Clone, Copy)]
pub struct ListPins {
    pub channel_id: ChannelId,
    /// この時刻より前にピン留めされたもの。
    pub before: Option<Timestamp>,
    /// 数 (1-50。既定は 50)。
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

/// `PUT /channels/{channel_id}/messages/pins/{message_id}`: メッセージをピン留めする
/// (`PIN_MESSAGES`)。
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

/// `DELETE /channels/{channel_id}/messages/pins/{message_id}`: ピン留めを外す
/// (`PIN_MESSAGES`)。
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

/// `GET /channels/{channel_id}/pins`: ピン留めされたメッセージ (古い形。[`ListPins`] を使う)。
///
/// 仕様では応答が null のこともあるので、`Option` で返す。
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

/// `PUT /channels/{channel_id}/pins/{message_id}`: メッセージをピン留めする
/// (古い形。[`CreatePin`] を使う)。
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

/// `DELETE /channels/{channel_id}/pins/{message_id}`: ピン留めを外す
/// (古い形。[`DeletePin`] を使う)。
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

/// `GET /guilds/{guild_id}/messages/search`: サーバーのメッセージを検索する
/// (`READ_MESSAGE_HISTORY`)。
///
/// 索引ができていなければ [`SearchResult::IndexNotReady`] (202) が返る。
/// 配列の条件は同じ名前を繰り返して送る (`?author_id=1&author_id=2`)。
#[derive(Debug, Clone)]
pub struct GuildSearch {
    pub guild_id: GuildId,
    /// 並べ方 (既定は新しい順)。
    pub sort_by: Option<SortingMode>,
    /// 昇順か降順か。
    pub sort_order: Option<SortingOrder>,
    /// 本文に含む語 (1024 文字まで)。
    pub content: Option<String>,
    /// 語と語の間にはさまってよい語の数 (0-100)。
    pub slop: Option<u32>,
    /// 送った人。
    pub author_id: Option<Vec<UserId>>,
    /// 送った人の種類。
    pub author_type: Option<Vec<AuthorType>>,
    /// メンションされたユーザー。
    pub mentions: Option<Vec<UserId>>,
    /// メンションされたロール。
    pub mentions_role_id: Option<Vec<RoleId>>,
    /// 返信先の送り主。
    pub replied_to_user_id: Option<Vec<UserId>>,
    /// 返信先のメッセージ。
    pub replied_to_message_id: Option<Vec<MessageId>>,
    /// @everyone を含むか。
    pub mention_everyone: Option<bool>,
    /// このメッセージより後。
    pub min_id: Option<MessageId>,
    /// このメッセージより前。
    pub max_id: Option<MessageId>,
    /// 数 (1-25。既定は 25)。
    pub limit: Option<u32>,
    /// 飛ばす数 (0-9975)。
    pub offset: Option<u32>,
    /// メッセージにあるもの。
    pub has: Option<Vec<SearchHas>>,
    /// リンクのホスト名。
    pub link_hostname: Option<Vec<String>>,
    /// 埋め込みの提供元。
    pub embed_provider: Option<Vec<String>>,
    /// 埋め込みの種類。
    pub embed_type: Option<Vec<SearchEmbedType>>,
    /// 添付ファイルの拡張子。
    pub attachment_extension: Option<Vec<String>>,
    /// 添付ファイルの名前。
    pub attachment_filename: Option<Vec<String>>,
    /// ピン留めされているか。
    pub pinned: Option<bool>,
    /// 年齢制限のあるチャンネルも入れるか。
    pub include_nsfw: Option<bool>,
    /// 探すチャンネル (500 個まで)。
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
