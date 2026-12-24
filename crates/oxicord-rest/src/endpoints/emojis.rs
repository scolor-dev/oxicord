//! Guild emojis.

use oxicord_model::{CreateEmoji, EditEmoji, Emoji, EmojiId, GuildId};

use crate::route::route;
use crate::{Body, Request, Route};

/// `GET /guilds/{guild_id}/emojis`: Lists the guild's emojis.
#[derive(Debug, Clone, Copy)]
pub struct ListGuildEmojis {
    pub guild_id: GuildId,
}

impl ListGuildEmojis {
    #[must_use]
    pub fn new(guild_id: GuildId) -> Self {
        Self { guild_id }
    }
}

impl Request for ListGuildEmojis {
    type Response = Vec<Emoji>;

    fn route(&self) -> Route {
        route!(GET "/guilds/{guild_id}/emojis", guild_id = self.guild_id)
    }
}

/// `POST /guilds/{guild_id}/emojis`: Creates an emoji (requires `CREATE_GUILD_EXPRESSIONS`).
#[derive(Debug, Clone)]
pub struct CreateGuildEmoji {
    pub guild_id: GuildId,
    pub body: CreateEmoji,
    pub reason: Option<String>,
}

impl CreateGuildEmoji {
    #[must_use]
    pub fn new(guild_id: GuildId, body: CreateEmoji) -> Self {
        Self {
            guild_id,
            body,
            reason: None,
        }
    }
}

audit_log_reason!(CreateGuildEmoji);

impl Request for CreateGuildEmoji {
    type Response = Emoji;

    fn route(&self) -> Route {
        route!(POST "/guilds/{guild_id}/emojis", guild_id = self.guild_id)
    }

    fn body(&self) -> Result<Body, serde_json::Error> {
        Body::json(&self.body)
    }

    fn audit_log_reason(&self) -> Option<&str> {
        self.reason.as_deref()
    }
}

/// `GET /guilds/{guild_id}/emojis/{emoji_id}`: Gets an emoji.
#[derive(Debug, Clone, Copy)]
pub struct GetGuildEmoji {
    pub guild_id: GuildId,
    pub emoji_id: EmojiId,
}

impl GetGuildEmoji {
    #[must_use]
    pub fn new(guild_id: GuildId, emoji_id: EmojiId) -> Self {
        Self { guild_id, emoji_id }
    }
}

impl Request for GetGuildEmoji {
    type Response = Emoji;

    fn route(&self) -> Route {
        route!(
            GET "/guilds/{guild_id}/emojis/{emoji_id}",
            guild_id = self.guild_id,
            emoji_id = self.emoji_id,
        )
    }
}

/// `PATCH /guilds/{guild_id}/emojis/{emoji_id}`: Updates an emoji's name and allowed roles.
#[derive(Debug, Clone)]
pub struct UpdateGuildEmoji {
    pub guild_id: GuildId,
    pub emoji_id: EmojiId,
    pub body: EditEmoji,
    pub reason: Option<String>,
}

impl UpdateGuildEmoji {
    #[must_use]
    pub fn new(guild_id: GuildId, emoji_id: EmojiId, body: EditEmoji) -> Self {
        Self {
            guild_id,
            emoji_id,
            body,
            reason: None,
        }
    }
}

audit_log_reason!(UpdateGuildEmoji);

impl Request for UpdateGuildEmoji {
    type Response = Emoji;

    fn route(&self) -> Route {
        route!(
            PATCH "/guilds/{guild_id}/emojis/{emoji_id}",
            guild_id = self.guild_id,
            emoji_id = self.emoji_id,
        )
    }

    fn body(&self) -> Result<Body, serde_json::Error> {
        Body::json(&self.body)
    }

    fn audit_log_reason(&self) -> Option<&str> {
        self.reason.as_deref()
    }
}

/// `DELETE /guilds/{guild_id}/emojis/{emoji_id}`: Deletes an emoji.
#[derive(Debug, Clone)]
pub struct DeleteGuildEmoji {
    pub guild_id: GuildId,
    pub emoji_id: EmojiId,
    pub reason: Option<String>,
}

impl DeleteGuildEmoji {
    #[must_use]
    pub fn new(guild_id: GuildId, emoji_id: EmojiId) -> Self {
        Self {
            guild_id,
            emoji_id,
            reason: None,
        }
    }
}

audit_log_reason!(DeleteGuildEmoji);

impl Request for DeleteGuildEmoji {
    type Response = ();

    fn route(&self) -> Route {
        route!(
            DELETE "/guilds/{guild_id}/emojis/{emoji_id}",
            guild_id = self.guild_id,
            emoji_id = self.emoji_id,
        )
    }

    fn audit_log_reason(&self) -> Option<&str> {
        self.reason.as_deref()
    }
}
