//! Application command and interaction types.
//!
//! Types shared across the three ([`InteractionType`], [`InteractionContextType`],
//! [`AuthorizingIntegrationOwners`]) are in this file.
//!
//! - `command`: application commands (bodies for creating and editing them, and permissions).
//! - `payload`: received interactions.
//! - `callback`: interaction responses and their results.

mod callback;
mod command;
mod payload;

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

pub use callback::{
    AutocompleteResult, CallbackActivityInstance, InteractionCallback, InteractionCallbackResource,
    InteractionCallbackResponse, InteractionCallbackType, InteractionMessage, InteractionResponse,
    Modal, SkuIneligibilityReason, SkuPurchaseEligibility,
};
pub use command::{
    ApplicationCommand, CommandHandler, CommandOption, CommandOptionChoice, CommandOptionType,
    CommandOptionValue, CommandPermission, CommandPermissionType, CommandType, EditCommand,
    EditCommandPermissions, GuildCommandPermissions, Localizations,
};
pub use payload::{
    CommandData, CommandDataOption, ComponentData, Interaction, InteractionData, InteractionGuild,
    InteractionToken, ModalSubmitData, SubmittedComponent, SubmittedValue,
};

use crate::{GenericId, GuildId, UserId};

int_enum! {
    /// The type of an interaction.
    pub enum InteractionType: u8 {
        /// Discord verifies the interaction endpoint.
        Ping = 1,
        /// A command was used.
        ApplicationCommand = 2,
        /// A message component (such as a button) was used.
        MessageComponent = 3,
        /// A command option is being typed (return suggestions).
        ApplicationCommandAutocomplete = 4,
        /// A modal was submitted.
        ModalSubmit = 5,
        /// Discord checks whether a Social SDK SKU can be purchased.
        SocialLayerSkuPurchaseEligibility = 6,
    }
}

int_enum! {
    /// Where an interaction was used (where a command can be used).
    pub enum InteractionContextType: u8 {
        /// A guild.
        Guild = 0,
        /// A DM with the app's bot.
        BotDm = 1,
        /// DMs with others than the bot, and group DMs (only for user-installed apps).
        PrivateChannel = 2,
    }
}

/// IDs per installation context that authorized the interaction
/// (in JSON, a map keyed by the installation context value `"0"` / `"1"`).
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct AuthorizingIntegrationOwners {
    /// Guild installation (`"0"`). The guild's ID if used in a guild,
    /// 0 if used in a DM with the bot.
    #[serde(rename = "0", skip_serializing_if = "Option::is_none")]
    pub guild_install: Option<GuildId>,
    /// User installation (`"1"`). The ID of the authorizing user.
    #[serde(rename = "1", skip_serializing_if = "Option::is_none")]
    pub user_install: Option<UserId>,
    /// Installation contexts not known yet.
    #[serde(flatten)]
    pub other: BTreeMap<String, GenericId>,
}

#[cfg(test)]
mod tests;
