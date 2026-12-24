//! Application commands and their permissions.

use oxicord_model::{
    ApplicationCommand, ApplicationId, CommandId, EditCommand, EditCommandPermissions,
    GuildCommandPermissions, GuildId,
};

use crate::route::route;
use crate::{Auth, BearerToken, Body, Query, Request, Route};

/// `GET /applications/{application_id}/commands`: Lists global commands.
#[derive(Debug, Clone, Copy)]
pub struct ListApplicationCommands {
    pub application_id: ApplicationId,
    /// Whether to include the full localization dictionaries for names and descriptions.
    pub with_localizations: Option<bool>,
}

impl ListApplicationCommands {
    #[must_use]
    pub fn new(application_id: ApplicationId) -> Self {
        Self {
            application_id,
            with_localizations: None,
        }
    }
}

optional_setters!(ListApplicationCommands {
    with_localizations: bool,
});

impl Request for ListApplicationCommands {
    type Response = Vec<ApplicationCommand>;

    fn route(&self) -> Route {
        route!(
            GET "/applications/{application_id}/commands",
            application_id = self.application_id,
        )
    }

    fn query(&self, query: &mut Query) {
        query.push("with_localizations", &self.with_localizations);
    }
}

/// `POST /applications/{application_id}/commands`: Creates a global command
/// (overwrites an existing one with the same name).
#[derive(Debug, Clone)]
pub struct CreateApplicationCommand {
    pub application_id: ApplicationId,
    pub body: EditCommand,
}

impl CreateApplicationCommand {
    #[must_use]
    pub fn new(application_id: ApplicationId, body: EditCommand) -> Self {
        Self {
            application_id,
            body,
        }
    }
}

impl Request for CreateApplicationCommand {
    type Response = ApplicationCommand;

    fn route(&self) -> Route {
        route!(
            POST "/applications/{application_id}/commands",
            application_id = self.application_id,
        )
    }

    fn body(&self) -> Result<Body, serde_json::Error> {
        Body::json(&self.body)
    }
}

/// `PUT /applications/{application_id}/commands`: Overwrites all global commands in bulk
/// (commands not included are deleted).
#[derive(Debug, Clone)]
pub struct BulkSetApplicationCommands {
    pub application_id: ApplicationId,
    pub body: Vec<EditCommand>,
}

impl BulkSetApplicationCommands {
    #[must_use]
    pub fn new(application_id: ApplicationId, body: Vec<EditCommand>) -> Self {
        Self {
            application_id,
            body,
        }
    }
}

impl Request for BulkSetApplicationCommands {
    type Response = Vec<ApplicationCommand>;

    fn route(&self) -> Route {
        route!(
            PUT "/applications/{application_id}/commands",
            application_id = self.application_id,
        )
    }

    fn body(&self) -> Result<Body, serde_json::Error> {
        Body::json(&self.body)
    }
}

/// `GET /applications/{application_id}/commands/{command_id}`: Gets a global command.
#[derive(Debug, Clone, Copy)]
pub struct GetApplicationCommand {
    pub application_id: ApplicationId,
    pub command_id: CommandId,
}

impl GetApplicationCommand {
    #[must_use]
    pub fn new(application_id: ApplicationId, command_id: CommandId) -> Self {
        Self {
            application_id,
            command_id,
        }
    }
}

impl Request for GetApplicationCommand {
    type Response = ApplicationCommand;

    fn route(&self) -> Route {
        route!(
            GET "/applications/{application_id}/commands/{command_id}",
            application_id = self.application_id,
            command_id = self.command_id,
        )
    }
}

/// `PATCH /applications/{application_id}/commands/{command_id}`: Updates a global command.
#[derive(Debug, Clone)]
pub struct UpdateApplicationCommand {
    pub application_id: ApplicationId,
    pub command_id: CommandId,
    pub body: EditCommand,
}

impl UpdateApplicationCommand {
    #[must_use]
    pub fn new(application_id: ApplicationId, command_id: CommandId, body: EditCommand) -> Self {
        Self {
            application_id,
            command_id,
            body,
        }
    }
}

impl Request for UpdateApplicationCommand {
    type Response = ApplicationCommand;

    fn route(&self) -> Route {
        route!(
            PATCH "/applications/{application_id}/commands/{command_id}",
            application_id = self.application_id,
            command_id = self.command_id,
        )
    }

    fn body(&self) -> Result<Body, serde_json::Error> {
        Body::json(&self.body)
    }
}

/// `DELETE /applications/{application_id}/commands/{command_id}`: Deletes a global command.
#[derive(Debug, Clone, Copy)]
pub struct DeleteApplicationCommand {
    pub application_id: ApplicationId,
    pub command_id: CommandId,
}

impl DeleteApplicationCommand {
    #[must_use]
    pub fn new(application_id: ApplicationId, command_id: CommandId) -> Self {
        Self {
            application_id,
            command_id,
        }
    }
}

impl Request for DeleteApplicationCommand {
    type Response = ();

    fn route(&self) -> Route {
        route!(
            DELETE "/applications/{application_id}/commands/{command_id}",
            application_id = self.application_id,
            command_id = self.command_id,
        )
    }
}

/// `GET /applications/{application_id}/guilds/{guild_id}/commands`: Lists guild commands.
#[derive(Debug, Clone, Copy)]
pub struct ListGuildApplicationCommands {
    pub application_id: ApplicationId,
    pub guild_id: GuildId,
    /// Whether to include the full localization dictionaries for names and descriptions.
    pub with_localizations: Option<bool>,
}

impl ListGuildApplicationCommands {
    #[must_use]
    pub fn new(application_id: ApplicationId, guild_id: GuildId) -> Self {
        Self {
            application_id,
            guild_id,
            with_localizations: None,
        }
    }
}

optional_setters!(ListGuildApplicationCommands {
    with_localizations: bool,
});

impl Request for ListGuildApplicationCommands {
    type Response = Vec<ApplicationCommand>;

    fn route(&self) -> Route {
        route!(
            GET "/applications/{application_id}/guilds/{guild_id}/commands",
            application_id = self.application_id,
            guild_id = self.guild_id,
        )
    }

    fn query(&self, query: &mut Query) {
        query.push("with_localizations", &self.with_localizations);
    }
}

/// `POST /applications/{application_id}/guilds/{guild_id}/commands`: Creates a guild command
/// (overwrites an existing one with the same name).
#[derive(Debug, Clone)]
pub struct CreateGuildApplicationCommand {
    pub application_id: ApplicationId,
    pub guild_id: GuildId,
    pub body: EditCommand,
}

impl CreateGuildApplicationCommand {
    #[must_use]
    pub fn new(application_id: ApplicationId, guild_id: GuildId, body: EditCommand) -> Self {
        Self {
            application_id,
            guild_id,
            body,
        }
    }
}

impl Request for CreateGuildApplicationCommand {
    type Response = ApplicationCommand;

    fn route(&self) -> Route {
        route!(
            POST "/applications/{application_id}/guilds/{guild_id}/commands",
            application_id = self.application_id,
            guild_id = self.guild_id,
        )
    }

    fn body(&self) -> Result<Body, serde_json::Error> {
        Body::json(&self.body)
    }
}

/// `PUT /applications/{application_id}/guilds/{guild_id}/commands`: Overwrites all guild
/// commands in bulk (commands not included are deleted).
#[derive(Debug, Clone)]
pub struct BulkSetGuildApplicationCommands {
    pub application_id: ApplicationId,
    pub guild_id: GuildId,
    pub body: Vec<EditCommand>,
}

impl BulkSetGuildApplicationCommands {
    #[must_use]
    pub fn new(application_id: ApplicationId, guild_id: GuildId, body: Vec<EditCommand>) -> Self {
        Self {
            application_id,
            guild_id,
            body,
        }
    }
}

impl Request for BulkSetGuildApplicationCommands {
    type Response = Vec<ApplicationCommand>;

    fn route(&self) -> Route {
        route!(
            PUT "/applications/{application_id}/guilds/{guild_id}/commands",
            application_id = self.application_id,
            guild_id = self.guild_id,
        )
    }

    fn body(&self) -> Result<Body, serde_json::Error> {
        Body::json(&self.body)
    }
}

/// `GET /applications/{application_id}/guilds/{guild_id}/commands/{command_id}`:
/// Gets a guild command.
#[derive(Debug, Clone, Copy)]
pub struct GetGuildApplicationCommand {
    pub application_id: ApplicationId,
    pub guild_id: GuildId,
    pub command_id: CommandId,
}

impl GetGuildApplicationCommand {
    #[must_use]
    pub fn new(application_id: ApplicationId, guild_id: GuildId, command_id: CommandId) -> Self {
        Self {
            application_id,
            guild_id,
            command_id,
        }
    }
}

impl Request for GetGuildApplicationCommand {
    type Response = ApplicationCommand;

    fn route(&self) -> Route {
        route!(
            GET "/applications/{application_id}/guilds/{guild_id}/commands/{command_id}",
            application_id = self.application_id,
            guild_id = self.guild_id,
            command_id = self.command_id,
        )
    }
}

/// `PATCH /applications/{application_id}/guilds/{guild_id}/commands/{command_id}`:
/// Updates a guild command.
#[derive(Debug, Clone)]
pub struct UpdateGuildApplicationCommand {
    pub application_id: ApplicationId,
    pub guild_id: GuildId,
    pub command_id: CommandId,
    pub body: EditCommand,
}

impl UpdateGuildApplicationCommand {
    #[must_use]
    pub fn new(
        application_id: ApplicationId,
        guild_id: GuildId,
        command_id: CommandId,
        body: EditCommand,
    ) -> Self {
        Self {
            application_id,
            guild_id,
            command_id,
            body,
        }
    }
}

impl Request for UpdateGuildApplicationCommand {
    type Response = ApplicationCommand;

    fn route(&self) -> Route {
        route!(
            PATCH "/applications/{application_id}/guilds/{guild_id}/commands/{command_id}",
            application_id = self.application_id,
            guild_id = self.guild_id,
            command_id = self.command_id,
        )
    }

    fn body(&self) -> Result<Body, serde_json::Error> {
        Body::json(&self.body)
    }
}

/// `DELETE /applications/{application_id}/guilds/{guild_id}/commands/{command_id}`:
/// Deletes a guild command.
#[derive(Debug, Clone, Copy)]
pub struct DeleteGuildApplicationCommand {
    pub application_id: ApplicationId,
    pub guild_id: GuildId,
    pub command_id: CommandId,
}

impl DeleteGuildApplicationCommand {
    #[must_use]
    pub fn new(application_id: ApplicationId, guild_id: GuildId, command_id: CommandId) -> Self {
        Self {
            application_id,
            guild_id,
            command_id,
        }
    }
}

impl Request for DeleteGuildApplicationCommand {
    type Response = ();

    fn route(&self) -> Route {
        route!(
            DELETE "/applications/{application_id}/guilds/{guild_id}/commands/{command_id}",
            application_id = self.application_id,
            guild_id = self.guild_id,
            command_id = self.command_id,
        )
    }
}

/// `GET /applications/{application_id}/guilds/{guild_id}/commands/permissions`:
/// Lists the permissions of all commands in the guild.
#[derive(Debug, Clone, Copy)]
pub struct ListGuildApplicationCommandPermissions {
    pub application_id: ApplicationId,
    pub guild_id: GuildId,
}

impl ListGuildApplicationCommandPermissions {
    #[must_use]
    pub fn new(application_id: ApplicationId, guild_id: GuildId) -> Self {
        Self {
            application_id,
            guild_id,
        }
    }
}

impl Request for ListGuildApplicationCommandPermissions {
    type Response = Vec<GuildCommandPermissions>;

    fn route(&self) -> Route {
        route!(
            GET "/applications/{application_id}/guilds/{guild_id}/commands/permissions",
            application_id = self.application_id,
            guild_id = self.guild_id,
        )
    }
}

/// `GET /applications/{application_id}/guilds/{guild_id}/commands/{command_id}/permissions`:
/// Gets a command's permissions in the guild.
#[derive(Debug, Clone, Copy)]
pub struct GetGuildApplicationCommandPermissions {
    pub application_id: ApplicationId,
    pub guild_id: GuildId,
    pub command_id: CommandId,
}

impl GetGuildApplicationCommandPermissions {
    #[must_use]
    pub fn new(application_id: ApplicationId, guild_id: GuildId, command_id: CommandId) -> Self {
        Self {
            application_id,
            guild_id,
            command_id,
        }
    }
}

impl Request for GetGuildApplicationCommandPermissions {
    type Response = GuildCommandPermissions;

    fn route(&self) -> Route {
        route!(
            GET "/applications/{application_id}/guilds/{guild_id}/commands/{command_id}/permissions",
            application_id = self.application_id,
            guild_id = self.guild_id,
            command_id = self.command_id,
        )
    }
}

/// `PUT /applications/{application_id}/guilds/{guild_id}/commands/{command_id}/permissions`:
/// Overwrites a command's permissions in the guild.
///
/// Cannot be called with a bot token. Pass an access token of a user with permission
/// (`applications.commands.permissions.update`) as `token`. The `OpenAPI` spec says a bot token
/// also works, but the official docs (application-commands.mdx, Permissions) say Bearer only, so
/// this follows the docs.
#[derive(Debug, Clone)]
pub struct SetGuildApplicationCommandPermissions {
    pub application_id: ApplicationId,
    pub guild_id: GuildId,
    pub command_id: CommandId,
    pub body: EditCommandPermissions,
    pub token: BearerToken,
}

impl SetGuildApplicationCommandPermissions {
    #[must_use]
    pub fn new(
        application_id: ApplicationId,
        guild_id: GuildId,
        command_id: CommandId,
        body: EditCommandPermissions,
        token: impl Into<BearerToken>,
    ) -> Self {
        Self {
            application_id,
            guild_id,
            command_id,
            body,
            token: token.into(),
        }
    }
}

impl Request for SetGuildApplicationCommandPermissions {
    type Response = GuildCommandPermissions;

    fn route(&self) -> Route {
        route!(
            PUT "/applications/{application_id}/guilds/{guild_id}/commands/{command_id}/permissions",
            application_id = self.application_id,
            guild_id = self.guild_id,
            command_id = self.command_id,
        )
    }

    fn body(&self) -> Result<Body, serde_json::Error> {
        Body::json(&self.body)
    }

    fn auth(&self) -> Auth<'_> {
        Auth::Bearer(&self.token)
    }
}
