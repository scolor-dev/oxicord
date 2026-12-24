//! Application commands (slash commands, user commands, message commands, and
//! entry point commands) and their permissions.
//!
//! Fields and values are from the `OpenAPI` spec and the official docs (developers/interactions/application-commands.mdx).

use std::collections::HashMap;

use serde::{Deserialize, Serialize};

use crate::{
    ApplicationId, ApplicationIntegrationType, ChannelType, CommandId, CommandPermissionId,
    GenericId, GuildId, InteractionContextType, Locale, Nullable, Permissions,
};

/// Localized names or descriptions (keys are locales, values are the strings in that locale).
pub type Localizations = HashMap<Locale, String>;

/// An application command (the received shape).
///
/// In a command list (`GET .../commands`), instead of `name_localizations` and
/// `description_localizations`, `name_localized` and `description_localized` in the requester's locale
/// are included (the maps are included with `with_localizations=true`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ApplicationCommand {
    pub id: CommandId,
    /// The type. `CHAT_INPUT` if omitted.
    #[serde(rename = "type", default)]
    pub kind: CommandType,
    pub application_id: ApplicationId,
    /// For a guild command, that guild.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub guild_id: Option<GuildId>,
    /// The name (1-32 characters).
    pub name: String,
    /// The name in the requester's locale (in lists).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name_localized: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name_localizations: Option<Localizations>,
    /// The description (1-100 characters). Empty for user commands and message commands.
    pub description: String,
    /// The description in the requester's locale (in lists).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description_localized: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description_localizations: Option<Localizations>,
    /// Options (`CHAT_INPUT` only; up to 25).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub options: Vec<CommandOption>,
    /// The permissions required to use it. `None` means anyone can use it; empty (`"0"`) means admins only.
    pub default_member_permissions: Option<Permissions>,
    /// Whether it can be used in DMs with the bot (deprecated; use `contexts`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dm_permission: Option<bool>,
    /// Whether it is enabled by default when added to a guild (deprecated; only in the official docs).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub default_permission: Option<bool>,
    /// Whether it is an age-restricted command.
    #[serde(default)]
    pub nsfw: bool,
    /// The installation contexts where it can be used (global commands only).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub integration_types: Option<Vec<ApplicationIntegrationType>>,
    /// Where it can be used (global commands only; `None` for guild commands).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub contexts: Option<Vec<InteractionContextType>>,
    /// A version ID incremented on substantial changes.
    pub version: GenericId,
    /// Who handles the interaction (`PRIMARY_ENTRY_POINT` only).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub handler: Option<CommandHandler>,
}

int_enum! {
    /// The type of a command.
    #[derive(Default)]
    pub enum CommandType: u8 {
        /// A slash command (typed with `/`).
        #[default]
        ChatInput = 1,
        /// Used by right-clicking (long-pressing) a user.
        User = 2,
        /// Used by right-clicking (long-pressing) a message.
        Message = 3,
        /// The app's primary entry point (launches an activity).
        PrimaryEntryPoint = 4,
    }
}

int_enum! {
    /// Who handles an entry point command's interaction.
    pub enum CommandHandler: u8 {
        /// The app responds with the interaction token.
        AppHandler = 1,
        /// Discord launches the activity and sends a message (the app is not involved).
        DiscordLaunchActivity = 2,
    }
}

/// The body for creating, editing, or bulk overwriting commands.
///
/// - Create (`POST .../commands`): `name` is required. Overwrites a command with the same name if one exists.
/// - Edit (`PATCH .../commands/{id}`): only the fields set are changed (their contents are replaced entirely).
/// - Bulk overwrite (`PUT .../commands`): an array of this type. Updates the command if `id` is set.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct EditCommand {
    /// The command to update (bulk overwrite only).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<CommandId>,
    /// The type (create only; `CHAT_INPUT` if omitted).
    #[serde(rename = "type", skip_serializing_if = "Option::is_none")]
    pub kind: Option<CommandType>,
    /// The name (1-32 characters). For `CHAT_INPUT`, lowercase letters, digits, `-`, `_`, and so on.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Localized names. Null removes them.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub name_localizations: Nullable<Localizations>,
    /// The description (1-100 characters; `CHAT_INPUT` and `PRIMARY_ENTRY_POINT` only).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// Localized descriptions. Null removes them.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub description_localizations: Nullable<Localizations>,
    /// Options (`CHAT_INPUT` only; up to 25; required ones first).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub options: Option<Vec<CommandOption>>,
    /// The permissions required to use it. Null means anyone can use it; empty (`"0"`) means admins only.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub default_member_permissions: Nullable<Permissions>,
    /// Whether it can be used in DMs with the bot (deprecated; use `contexts`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dm_permission: Option<bool>,
    /// Whether it is enabled by default when added to a guild (deprecated; only in the official docs).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub default_permission: Option<bool>,
    /// The installation contexts where it can be used (global commands only).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub integration_types: Option<Vec<ApplicationIntegrationType>>,
    /// Where it can be used (global commands only).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub contexts: Option<Vec<InteractionContextType>>,
    /// Whether to make it an age-restricted command (not in the `OpenAPI` spec; only in the official docs).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub nsfw: Option<bool>,
    /// Who handles the interaction (`PRIMARY_ENTRY_POINT` only).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub handler: Option<CommandHandler>,
}

/// A command option (an argument, subcommand, or subcommand group).
///
/// Combines the sent and received shapes into one. The usable fields depend on the type (`type`).
/// - `choices`, `autocomplete`: `STRING`, `INTEGER`, `NUMBER` (not both)
/// - `options`: `SUB_COMMAND` (arguments), `SUB_COMMAND_GROUP` (subcommands)
/// - `channel_types`: `CHANNEL`
/// - `min_value`, `max_value`: `INTEGER` (integers), `NUMBER` (decimals)
/// - `min_length`, `max_length`: `STRING`
/// - `file_types`: `ATTACHMENT`
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CommandOption {
    #[serde(rename = "type")]
    pub kind: CommandOptionType,
    /// The name (1-32 characters; unique within the same list).
    pub name: String,
    /// The name in the requester's locale (in command lists).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name_localized: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name_localizations: Option<Localizations>,
    /// The description (1-100 characters).
    pub description: String,
    /// The description in the requester's locale (in command lists).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description_localized: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description_localizations: Option<Localizations>,
    /// Whether it is required (except for subcommands and subcommand groups).
    #[serde(default, skip_serializing_if = "crate::serde_helpers::is_false")]
    pub required: bool,
    /// Allowed values (up to 25). If set, no other values can be chosen.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub choices: Vec<CommandOptionChoice>,
    /// Nested options (up to 25).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub options: Vec<CommandOption>,
    /// Allowed channel types (all if empty).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub channel_types: Vec<ChannelType>,
    /// The minimum value.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub min_value: Option<CommandOptionValue>,
    /// The maximum value.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_value: Option<CommandOptionValue>,
    /// The minimum length (0-6000).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub min_length: Option<u16>,
    /// The maximum length (1-6000).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_length: Option<u16>,
    /// Whether to request suggestions while typing (`APPLICATION_COMMAND_AUTOCOMPLETE` arrives).
    #[serde(default, skip_serializing_if = "crate::serde_helpers::is_false")]
    pub autocomplete: bool,
    /// Allowed file types (`image`, `video`, `audio`, or extensions such as `.pdf`; up to 10).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub file_types: Vec<String>,
}

impl CommandOption {
    /// Creates an option with only a type, name, and description.
    #[must_use]
    pub fn new(
        kind: CommandOptionType,
        name: impl Into<String>,
        description: impl Into<String>,
    ) -> Self {
        Self {
            kind,
            name: name.into(),
            name_localized: None,
            name_localizations: None,
            description: description.into(),
            description_localized: None,
            description_localizations: None,
            required: false,
            choices: Vec::new(),
            options: Vec::new(),
            channel_types: Vec::new(),
            min_value: None,
            max_value: None,
            min_length: None,
            max_length: None,
            autocomplete: false,
            file_types: Vec::new(),
        }
    }
}

int_enum! {
    /// The type of a command option.
    pub enum CommandOptionType: u8 {
        /// A subcommand.
        SubCommand = 1,
        /// A group of subcommands.
        SubCommandGroup = 2,
        /// A string.
        String = 3,
        /// An integer (-2^53+1 to 2^53-1).
        Integer = 4,
        /// A boolean.
        Boolean = 5,
        /// A user.
        User = 6,
        /// A channel (all types, including categories).
        Channel = 7,
        /// A role.
        Role = 8,
        /// A mentionable (users and roles).
        Mentionable = 9,
        /// A decimal (-2^53 to 2^53).
        Number = 10,
        /// An attachment.
        Attachment = 11,
    }
}

/// An allowed value of an option (autocomplete suggestions have the same shape).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CommandOptionChoice {
    /// The displayed name (1-100 characters).
    pub name: String,
    /// The name in the requester's locale (in command lists).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name_localized: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name_localizations: Option<Localizations>,
    /// The value. Matches the option type (a string of up to 100 characters for `STRING`,
    /// an integer for `INTEGER`, a decimal for `NUMBER`).
    pub value: CommandOptionValue,
}

impl CommandOptionChoice {
    #[must_use]
    pub fn new(name: impl Into<String>, value: impl Into<CommandOptionValue>) -> Self {
        Self {
            name: name.into(),
            name_localized: None,
            name_localizations: None,
            value: value.into(),
        }
    }
}

/// An option value (allowed values, ranges, and values entered when used).
///
/// Distinguished by JSON shape. IDs of users, channels, roles, and so on arrive as strings.
/// Even for a decimal value, a number without a decimal point (`2`) becomes [`CommandOptionValue::Integer`].
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
#[non_exhaustive]
pub enum CommandOptionValue {
    /// A boolean (`BOOLEAN` input).
    Boolean(bool),
    /// An integer.
    Integer(i64),
    /// A decimal.
    Number(f64),
    /// A string (including IDs).
    String(String),
}

impl CommandOptionValue {
    #[must_use]
    pub fn as_str(&self) -> Option<&str> {
        match self {
            Self::String(s) => Some(s),
            _ => None,
        }
    }

    #[must_use]
    pub const fn as_i64(&self) -> Option<i64> {
        match self {
            Self::Integer(v) => Some(*v),
            _ => None,
        }
    }

    /// Reads it as a number (integers are converted to decimals).
    #[must_use]
    pub const fn as_f64(&self) -> Option<f64> {
        match self {
            Self::Integer(v) => Some(*v as f64),
            Self::Number(v) => Some(*v),
            _ => None,
        }
    }

    #[must_use]
    pub const fn as_bool(&self) -> Option<bool> {
        match self {
            Self::Boolean(v) => Some(*v),
            _ => None,
        }
    }

    /// Reads it as an ID (input for `USER`, `CHANNEL`, `ROLE`, `MENTIONABLE`, `ATTACHMENT`).
    #[must_use]
    pub fn as_id<T>(&self) -> Option<crate::Id<T>> {
        self.as_str()?.parse::<u64>().ok().map(crate::Id::new)
    }
}

impl From<&str> for CommandOptionValue {
    fn from(value: &str) -> Self {
        Self::String(value.to_owned())
    }
}

impl From<String> for CommandOptionValue {
    fn from(value: String) -> Self {
        Self::String(value)
    }
}

impl From<i64> for CommandOptionValue {
    fn from(value: i64) -> Self {
        Self::Integer(value)
    }
}

impl From<f64> for CommandOptionValue {
    fn from(value: f64) -> Self {
        Self::Number(value)
    }
}

impl From<bool> for CommandOptionValue {
    fn from(value: bool) -> Self {
        Self::Boolean(value)
    }
}

/// Command permissions in a guild (`GET .../commands/{id}/permissions` and
/// the Gateway's `APPLICATION_COMMAND_PERMISSIONS_UPDATE`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GuildCommandPermissions {
    /// The command ID. If it is the application's ID, it applies to all commands without their own settings.
    pub id: GenericId,
    pub application_id: ApplicationId,
    pub guild_id: GuildId,
    /// Permissions (up to 100).
    pub permissions: Vec<CommandPermission>,
}

/// Overwrites a command's permissions (`PUT .../commands/{id}/permissions`).
///
/// All previous settings are replaced. Requires a Bearer token, not a bot token.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct EditCommandPermissions {
    /// Permissions (up to 100).
    pub permissions: Vec<CommandPermission>,
}

/// A command permission for one role, user, or channel.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CommandPermission {
    /// The role, user, or channel ID. [`CommandPermission::everyone`] and
    /// [`CommandPermission::all_channels`] can also be used.
    pub id: CommandPermissionId,
    #[serde(rename = "type")]
    pub kind: CommandPermissionType,
    /// `true` to allow, `false` to deny.
    pub permission: bool,
}

impl CommandPermission {
    /// Returns the ID representing all members of a guild (`@everyone`) (same as the guild ID).
    #[must_use]
    pub const fn everyone(guild_id: GuildId) -> CommandPermissionId {
        guild_id.cast()
    }

    /// Returns the ID representing all channels of a guild (the guild ID minus 1).
    #[must_use]
    pub const fn all_channels(guild_id: GuildId) -> CommandPermissionId {
        CommandPermissionId::new(guild_id.get().saturating_sub(1))
    }
}

int_enum! {
    /// The type of a command permission target.
    pub enum CommandPermissionType: u8 {
        Role = 1,
        User = 2,
        Channel = 3,
    }
}
