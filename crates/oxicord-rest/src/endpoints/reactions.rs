//! Message reactions.

use std::fmt;

use oxicord_model::{ChannelId, EmojiId, MessageId, PartialEmoji, ReactionType, User, UserId};
use serde::Deserialize;

use crate::request::percent_encode;
use crate::route::route;
use crate::{Query, Request, Route};

/// The emoji of a reaction (`{emoji_name}` in the path). Percent-encoded when put into the path.
///
/// When built from a string, the `name:id` form becomes a custom emoji and anything else a
/// Unicode emoji (the same for `Deserialize`, for receiving path values as strings).
#[derive(Debug, Clone, PartialEq, Eq, Hash, Deserialize)]
#[serde(from = "String")]
#[non_exhaustive]
pub enum ReactionEmoji {
    /// A Unicode emoji (`👍` and so on).
    Unicode(String),
    /// A custom emoji.
    Custom {
        /// The emoji's name.
        name: String,
        /// The emoji's ID.
        id: EmojiId,
    },
}

impl ReactionEmoji {
    #[must_use]
    pub fn unicode(emoji: impl Into<String>) -> Self {
        Self::Unicode(emoji.into())
    }

    #[must_use]
    pub fn custom(name: impl Into<String>, id: EmojiId) -> Self {
        Self::Custom {
            name: name.into(),
            id,
        }
    }
}

impl From<String> for ReactionEmoji {
    fn from(s: String) -> Self {
        if let Some((name, id)) = s.rsplit_once(':')
            && let Ok(id) = id.parse::<u64>()
        {
            return Self::custom(name, EmojiId::new(id));
        }
        Self::Unicode(s)
    }
}

impl From<&str> for ReactionEmoji {
    fn from(s: &str) -> Self {
        Self::from(s.to_owned())
    }
}

/// Builds it from the emoji of a reaction or message. `None` if there is neither a name nor an ID.
impl TryFrom<&PartialEmoji> for ReactionEmoji {
    type Error = ();

    fn try_from(emoji: &PartialEmoji) -> Result<Self, ()> {
        match (&emoji.name, emoji.id) {
            (name, Some(id)) => Ok(Self::custom(name.clone().unwrap_or_default(), id)),
            (Some(name), None) => Ok(Self::unicode(name.clone())),
            (None, None) => Err(()),
        }
    }
}

/// The form put into the path (percent-encoded).
impl fmt::Display for ReactionEmoji {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Unicode(emoji) => f.write_str(&percent_encode(emoji)),
            Self::Custom { name, id } => f.write_str(&percent_encode(&format!("{name}:{id}"))),
        }
    }
}

/// `GET /channels/{channel_id}/messages/{message_id}/reactions/{emoji_name}`:
/// Lists the users who reacted with the emoji.
#[derive(Debug, Clone)]
pub struct ListMessageReactionsByEmoji {
    pub channel_id: ChannelId,
    pub message_id: MessageId,
    pub emoji_name: ReactionEmoji,
    /// Users after this user.
    pub after: Option<UserId>,
    /// Number of results (1-100, default 25).
    pub limit: Option<u32>,
    /// Normal reactions or super reactions (`type`; default normal).
    pub kind: Option<ReactionType>,
}

impl ListMessageReactionsByEmoji {
    #[must_use]
    pub fn new(channel_id: ChannelId, message_id: MessageId, emoji_name: ReactionEmoji) -> Self {
        Self {
            channel_id,
            message_id,
            emoji_name,
            after: None,
            limit: None,
            kind: None,
        }
    }
}

optional_setters!(ListMessageReactionsByEmoji {
    after: UserId,
    limit: u32,
    kind: ReactionType,
});

impl Request for ListMessageReactionsByEmoji {
    type Response = Vec<User>;

    fn route(&self) -> Route {
        route!(
            GET "/channels/{channel_id}/messages/{message_id}/reactions/{emoji_name}",
            channel_id = self.channel_id,
            message_id = self.message_id,
            emoji_name = self.emoji_name,
        )
    }

    fn query(&self, query: &mut Query) {
        query.push("after", &self.after);
        query.push("limit", &self.limit);
        query.push("type", &self.kind);
    }
}

/// `PUT /channels/{channel_id}/messages/{message_id}/reactions/{emoji_name}/@me`:
/// Adds a reaction as the current user.
#[derive(Debug, Clone)]
pub struct AddMyMessageReaction {
    pub channel_id: ChannelId,
    pub message_id: MessageId,
    pub emoji_name: ReactionEmoji,
}

impl AddMyMessageReaction {
    #[must_use]
    pub fn new(channel_id: ChannelId, message_id: MessageId, emoji_name: ReactionEmoji) -> Self {
        Self {
            channel_id,
            message_id,
            emoji_name,
        }
    }
}

impl Request for AddMyMessageReaction {
    type Response = ();

    fn route(&self) -> Route {
        route!(
            PUT "/channels/{channel_id}/messages/{message_id}/reactions/{emoji_name}/@me",
            channel_id = self.channel_id,
            message_id = self.message_id,
            emoji_name = self.emoji_name,
        )
    }
}

/// `DELETE /channels/{channel_id}/messages/{message_id}/reactions/{emoji_name}/@me`:
/// Removes the current user's reaction.
#[derive(Debug, Clone)]
pub struct DeleteMyMessageReaction {
    pub channel_id: ChannelId,
    pub message_id: MessageId,
    pub emoji_name: ReactionEmoji,
}

impl DeleteMyMessageReaction {
    #[must_use]
    pub fn new(channel_id: ChannelId, message_id: MessageId, emoji_name: ReactionEmoji) -> Self {
        Self {
            channel_id,
            message_id,
            emoji_name,
        }
    }
}

impl Request for DeleteMyMessageReaction {
    type Response = ();

    fn route(&self) -> Route {
        route!(
            DELETE "/channels/{channel_id}/messages/{message_id}/reactions/{emoji_name}/@me",
            channel_id = self.channel_id,
            message_id = self.message_id,
            emoji_name = self.emoji_name,
        )
    }
}

/// `DELETE /channels/{channel_id}/messages/{message_id}/reactions/{emoji_name}/{user_id}`:
/// Removes another user's reaction (requires `MANAGE_MESSAGES`).
#[derive(Debug, Clone)]
pub struct DeleteUserMessageReaction {
    pub channel_id: ChannelId,
    pub message_id: MessageId,
    pub emoji_name: ReactionEmoji,
    pub user_id: UserId,
}

impl DeleteUserMessageReaction {
    #[must_use]
    pub fn new(
        channel_id: ChannelId,
        message_id: MessageId,
        emoji_name: ReactionEmoji,
        user_id: UserId,
    ) -> Self {
        Self {
            channel_id,
            message_id,
            emoji_name,
            user_id,
        }
    }
}

impl Request for DeleteUserMessageReaction {
    type Response = ();

    fn route(&self) -> Route {
        route!(
            DELETE "/channels/{channel_id}/messages/{message_id}/reactions/{emoji_name}/{user_id}",
            channel_id = self.channel_id,
            message_id = self.message_id,
            emoji_name = self.emoji_name,
            user_id = self.user_id,
        )
    }
}

/// `DELETE /channels/{channel_id}/messages/{message_id}/reactions/{emoji_name}`:
/// Removes all reactions with the emoji (requires `MANAGE_MESSAGES`).
#[derive(Debug, Clone)]
pub struct DeleteAllMessageReactionsByEmoji {
    pub channel_id: ChannelId,
    pub message_id: MessageId,
    pub emoji_name: ReactionEmoji,
}

impl DeleteAllMessageReactionsByEmoji {
    #[must_use]
    pub fn new(channel_id: ChannelId, message_id: MessageId, emoji_name: ReactionEmoji) -> Self {
        Self {
            channel_id,
            message_id,
            emoji_name,
        }
    }
}

impl Request for DeleteAllMessageReactionsByEmoji {
    type Response = ();

    fn route(&self) -> Route {
        route!(
            DELETE "/channels/{channel_id}/messages/{message_id}/reactions/{emoji_name}",
            channel_id = self.channel_id,
            message_id = self.message_id,
            emoji_name = self.emoji_name,
        )
    }
}

/// `DELETE /channels/{channel_id}/messages/{message_id}/reactions`: Removes all reactions
/// (requires `MANAGE_MESSAGES`).
#[derive(Debug, Clone, Copy)]
pub struct DeleteAllMessageReactions {
    pub channel_id: ChannelId,
    pub message_id: MessageId,
}

impl DeleteAllMessageReactions {
    #[must_use]
    pub fn new(channel_id: ChannelId, message_id: MessageId) -> Self {
        Self {
            channel_id,
            message_id,
        }
    }
}

impl Request for DeleteAllMessageReactions {
    type Response = ();

    fn route(&self) -> Route {
        route!(
            DELETE "/channels/{channel_id}/messages/{message_id}/reactions",
            channel_id = self.channel_id,
            message_id = self.message_id,
        )
    }
}
