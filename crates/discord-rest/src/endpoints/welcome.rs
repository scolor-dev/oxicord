//! ようこそ画面・新しいメンバー向けのホーム・バニティ URL。

use discord_model::{EditWelcomeScreen, GuildHomeSettings, GuildId, VanityUrl, WelcomeScreen};

use crate::route::route;
use crate::{Body, Request, Route};

/// `GET /guilds/{guild_id}/welcome-screen`: ようこそ画面
/// (有効でなければ `MANAGE_GUILD` が要る)。
#[derive(Debug, Clone, Copy)]
pub struct GetGuildWelcomeScreen {
    pub guild_id: GuildId,
}

impl GetGuildWelcomeScreen {
    #[must_use]
    pub fn new(guild_id: GuildId) -> Self {
        Self { guild_id }
    }
}

impl Request for GetGuildWelcomeScreen {
    type Response = WelcomeScreen;

    fn route(&self) -> Route {
        route!(GET "/guilds/{guild_id}/welcome-screen", guild_id = self.guild_id)
    }
}

/// `PATCH /guilds/{guild_id}/welcome-screen`: ようこそ画面を変える (`MANAGE_GUILD`)。
#[derive(Debug, Clone)]
pub struct UpdateGuildWelcomeScreen {
    pub guild_id: GuildId,
    pub body: EditWelcomeScreen,
    pub reason: Option<String>,
}

impl UpdateGuildWelcomeScreen {
    #[must_use]
    pub fn new(guild_id: GuildId, body: EditWelcomeScreen) -> Self {
        Self {
            guild_id,
            body,
            reason: None,
        }
    }
}

audit_log_reason!(UpdateGuildWelcomeScreen);

impl Request for UpdateGuildWelcomeScreen {
    type Response = WelcomeScreen;

    fn route(&self) -> Route {
        route!(PATCH "/guilds/{guild_id}/welcome-screen", guild_id = self.guild_id)
    }

    fn body(&self) -> Result<Body, serde_json::Error> {
        Body::json(&self.body)
    }

    fn audit_log_reason(&self) -> Option<&str> {
        self.reason.as_deref()
    }
}

/// `GET /guilds/{guild_id}/new-member-welcome`: 新しいメンバー向けのホームの設定
/// (仕様にだけある)。設定がなければ None (204)。
#[derive(Debug, Clone, Copy)]
pub struct GetGuildNewMemberWelcome {
    pub guild_id: GuildId,
}

impl GetGuildNewMemberWelcome {
    #[must_use]
    pub fn new(guild_id: GuildId) -> Self {
        Self { guild_id }
    }
}

impl Request for GetGuildNewMemberWelcome {
    type Response = Option<GuildHomeSettings>;

    fn route(&self) -> Route {
        route!(GET "/guilds/{guild_id}/new-member-welcome", guild_id = self.guild_id)
    }
}

/// `GET /guilds/{guild_id}/vanity-url`: バニティ URL (`MANAGE_GUILD`)。
#[derive(Debug, Clone, Copy)]
pub struct GetGuildVanityUrl {
    pub guild_id: GuildId,
}

impl GetGuildVanityUrl {
    #[must_use]
    pub fn new(guild_id: GuildId) -> Self {
        Self { guild_id }
    }
}

impl Request for GetGuildVanityUrl {
    type Response = VanityUrl;

    fn route(&self) -> Route {
        route!(GET "/guilds/{guild_id}/vanity-url", guild_id = self.guild_id)
    }
}
