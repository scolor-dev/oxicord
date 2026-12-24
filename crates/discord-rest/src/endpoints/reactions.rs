//! メッセージのリアクション。

use std::fmt;

use discord_model::{ChannelId, EmojiId, MessageId, PartialEmoji, ReactionType, User, UserId};
use serde::Deserialize;

use crate::request::percent_encode;
use crate::route::route;
use crate::{Query, Request, Route};

/// リアクションの絵文字 (パスの `{emoji_name}`)。パスに入れるときに URL エンコードする。
///
/// 文字列から作ると、`name:id` の形ならカスタム絵文字、それ以外は Unicode の絵文字になる
/// (Deserialize も同じ。パスの値を文字列で受け取るときのため)。
#[derive(Debug, Clone, PartialEq, Eq, Hash, Deserialize)]
#[serde(from = "String")]
#[non_exhaustive]
pub enum ReactionEmoji {
    /// Unicode の絵文字 (`👍` など)。
    Unicode(String),
    /// カスタム絵文字。
    Custom {
        /// 絵文字の名前。
        name: String,
        /// 絵文字の ID。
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

/// リアクションやメッセージの絵文字から作る。名前も ID もなければ None。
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

/// パスに入れる形 (URL エンコードしたもの)。
impl fmt::Display for ReactionEmoji {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Unicode(emoji) => f.write_str(&percent_encode(emoji)),
            Self::Custom { name, id } => f.write_str(&percent_encode(&format!("{name}:{id}"))),
        }
    }
}

/// `GET /channels/{channel_id}/messages/{message_id}/reactions/{emoji_name}`:
/// その絵文字でリアクションした人。
#[derive(Debug, Clone)]
pub struct ListMessageReactionsByEmoji {
    pub channel_id: ChannelId,
    pub message_id: MessageId,
    pub emoji_name: ReactionEmoji,
    /// このユーザーより後。
    pub after: Option<UserId>,
    /// 数 (1-100。既定は 25)。
    pub limit: Option<u32>,
    /// 通常のリアクションか、スーパーリアクションか (`type`。既定は通常)。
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
/// 自分のリアクションを付ける。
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
/// 自分のリアクションを外す。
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
/// ほかの人のリアクションを外す (`MANAGE_MESSAGES`)。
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
/// その絵文字のリアクションをすべて外す (`MANAGE_MESSAGES`)。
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

/// `DELETE /channels/{channel_id}/messages/{message_id}/reactions`: リアクションをすべて外す
/// (`MANAGE_MESSAGES`)。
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
