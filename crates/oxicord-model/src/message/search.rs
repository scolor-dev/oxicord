//! Searching and listing messages and threads.

use serde::{Deserialize, Serialize};

use crate::{Channel, ForumTagId, Message, ThreadMember};

/// The result of a guild message search (`GET /guilds/{id}/messages/search`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MessageSearchResults {
    /// The matched messages. Nested because surrounding messages used to be included
    /// (now one per inner list).
    pub messages: Vec<Vec<Message>>,
    /// Whether the guild's older messages are still being indexed.
    pub doing_deep_historical_index: bool,
    /// The total number of matching messages (not exact while messages are being added or removed).
    pub total_results: u32,
    /// Threads containing matched messages.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub threads: Vec<Channel>,
    /// The members of `threads` you have joined.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub members: Vec<ThreadMember>,
    /// The number of messages indexed by the current indexing.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub documents_indexed: Option<u32>,
}

/// The search index is not ready yet (the 202 body). Retry after `retry_after` seconds
/// (wait a little if 0).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SearchIndexNotReady {
    pub message: String,
    /// The error code (110000).
    pub code: u32,
    /// The number of messages indexed.
    pub documents_indexed: u32,
    /// Seconds to wait.
    pub retry_after: u32,
}

/// A search response. The result (200) if the index is ready, otherwise [`SearchIndexNotReady`] (202).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
#[non_exhaustive]
pub enum SearchResult<T> {
    Done(T),
    IndexNotReady(SearchIndexNotReady),
}

/// A tag to filter a thread search by (`tag`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(untagged)]
#[non_exhaustive]
pub enum ThreadSearchTags {
    /// Tag IDs (up to 20; sent as `?tag=1&tag=2`).
    Ids(Vec<ForumTagId>),
    /// Sent as a raw string (the shape in the `OpenAPI` spec; the rules for its contents are not public).
    Raw(String),
}

/// A list of threads (the list of archived threads, and the result of a thread search).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ThreadList {
    pub threads: Vec<Channel>,
    /// The members of `threads` you have joined.
    pub members: Vec<ThreadMember>,
    /// Whether there are more.
    #[serde(default)]
    pub has_more: bool,
    /// The first messages of the threads.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub first_messages: Vec<Message>,
    /// The total number of matching threads (search results only).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub total_results: Option<u32>,
}

str_enum! {
    /// The kind of author to filter a message search by. Ones starting with `No` exclude that kind.
    pub enum AuthorType {
        /// A user account.
        User = "user",
        /// A bot account.
        Bot = "bot",
        /// A webhook.
        Webhook = "webhook",
        NoUser = "-user",
        NoBot = "-bot",
        NoWebhook = "-webhook",
    }
}

str_enum! {
    /// What a message contains, to filter a message search by. Ones starting with `No` match messages without it.
    pub enum SearchHas {
        /// A link.
        Link = "link",
        /// An embed.
        Embed = "embed",
        /// An attachment.
        File = "file",
        /// An image.
        Image = "image",
        /// A video.
        Video = "video",
        /// An audio attachment.
        Sound = "sound",
        /// A sticker.
        Sticker = "sticker",
        /// A poll.
        Poll = "poll",
        /// A forwarded message.
        Snapshot = "snapshot",
        NoLink = "-link",
        NoEmbed = "-embed",
        NoFile = "-file",
        NoImage = "-image",
        NoVideo = "-video",
        NoSound = "-sound",
        NoSticker = "-sticker",
        NoPoll = "-poll",
        NoSnapshot = "-snapshot",
    }
}

str_enum! {
    /// An embed type to filter a message search by (not one-to-one with embed types).
    pub enum SearchEmbedType {
        Image = "image",
        Video = "video",
        /// A GIF (a `gifv` embed).
        Gif = "gif",
        Sound = "sound",
        Article = "article",
    }
}
