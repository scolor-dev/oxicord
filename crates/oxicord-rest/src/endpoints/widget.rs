//! Guild widgets.

use oxicord_model::{EditWidgetSettings, GuildId, Widget, WidgetSettings, WidgetStyle};

use crate::route::route;
use crate::{Body, Query, RawResponse, Request, Route};

/// `GET /guilds/{guild_id}/widget`: Gets the widget settings (requires `MANAGE_GUILD`).
#[derive(Debug, Clone, Copy)]
pub struct GetGuildWidgetSettings {
    pub guild_id: GuildId,
}

impl GetGuildWidgetSettings {
    #[must_use]
    pub fn new(guild_id: GuildId) -> Self {
        Self { guild_id }
    }
}

impl Request for GetGuildWidgetSettings {
    type Response = WidgetSettings;

    fn route(&self) -> Route {
        route!(GET "/guilds/{guild_id}/widget", guild_id = self.guild_id)
    }
}

/// `PATCH /guilds/{guild_id}/widget`: Updates the widget settings (requires `MANAGE_GUILD`).
#[derive(Debug, Clone)]
pub struct UpdateGuildWidgetSettings {
    pub guild_id: GuildId,
    pub body: EditWidgetSettings,
    pub reason: Option<String>,
}

impl UpdateGuildWidgetSettings {
    #[must_use]
    pub fn new(guild_id: GuildId, body: EditWidgetSettings) -> Self {
        Self {
            guild_id,
            body,
            reason: None,
        }
    }
}

audit_log_reason!(UpdateGuildWidgetSettings);

impl Request for UpdateGuildWidgetSettings {
    type Response = WidgetSettings;

    fn route(&self) -> Route {
        route!(PATCH "/guilds/{guild_id}/widget", guild_id = self.guild_id)
    }

    fn body(&self) -> Result<Body, serde_json::Error> {
        Body::json(&self.body)
    }

    fn audit_log_reason(&self) -> Option<&str> {
        self.reason.as_deref()
    }
}

/// `GET /guilds/{guild_id}/widget.json`: Gets the widget (available without authentication for
/// guilds with it enabled).
#[derive(Debug, Clone, Copy)]
pub struct GetGuildWidget {
    pub guild_id: GuildId,
}

impl GetGuildWidget {
    #[must_use]
    pub fn new(guild_id: GuildId) -> Self {
        Self { guild_id }
    }
}

impl Request for GetGuildWidget {
    type Response = Widget;

    fn route(&self) -> Route {
        route!(GET "/guilds/{guild_id}/widget.json", guild_id = self.guild_id)
    }
}

/// `GET /guilds/{guild_id}/widget.png`: Gets the widget image (PNG; available without
/// authentication).
#[derive(Debug, Clone)]
pub struct GetGuildWidgetPng {
    pub guild_id: GuildId,
    /// Image style (default `shield`).
    pub style: Option<WidgetStyle>,
}

impl GetGuildWidgetPng {
    #[must_use]
    pub fn new(guild_id: GuildId) -> Self {
        Self {
            guild_id,
            style: None,
        }
    }
}

optional_setters!(GetGuildWidgetPng { style: WidgetStyle });

impl Request for GetGuildWidgetPng {
    type Response = RawResponse;

    fn route(&self) -> Route {
        route!(GET "/guilds/{guild_id}/widget.png", guild_id = self.guild_id)
    }

    fn query(&self, query: &mut Query) {
        query.push("style", &self.style);
    }
}
