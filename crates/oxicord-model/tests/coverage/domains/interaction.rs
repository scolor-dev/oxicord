//! Domain: interaction (application commands, interaction responses)
//!
//! The received interaction itself (`INTERACTION_CREATE`) is not in the `OpenAPI` spec, so
//! [`Interaction`] is checked by the unit tests in src/interaction.

use oxicord_model::*;

use crate::registry::Registry;

pub fn register(r: &mut Registry) {
    // Created earlier in the message domain because message interaction info uses it
    r.enumeration::<InteractionType>("InteractionTypes");
    r.enumeration::<InteractionContextType>("InteractionContextType");

    // Commands (the bodies for creating, editing and bulk overwriting in one type)
    r.object::<ApplicationCommand>("ApplicationCommandResponse");
    r.object::<EditCommand>("ApplicationCommandCreateRequest");
    r.object::<EditCommand>("ApplicationCommandPatchRequestPartial");
    r.object::<EditCommand>("ApplicationCommandUpdateRequest");
    r.enumeration::<CommandType>("ApplicationCommandType");
    r.enumeration::<CommandHandler>("ApplicationCommandHandler");

    // Options (the sent and received shapes of all 11 kinds in one type)
    r.enumeration::<CommandOptionType>("ApplicationCommandOptionType");
    for name in [
        "ApplicationCommandAttachmentOption",
        "ApplicationCommandAttachmentOptionResponse",
        "ApplicationCommandBooleanOption",
        "ApplicationCommandBooleanOptionResponse",
        "ApplicationCommandChannelOption",
        "ApplicationCommandChannelOptionResponse",
        "ApplicationCommandIntegerOption",
        "ApplicationCommandIntegerOptionResponse",
        "ApplicationCommandMentionableOption",
        "ApplicationCommandMentionableOptionResponse",
        "ApplicationCommandNumberOption",
        "ApplicationCommandNumberOptionResponse",
        "ApplicationCommandRoleOption",
        "ApplicationCommandRoleOptionResponse",
        "ApplicationCommandStringOption",
        "ApplicationCommandStringOptionResponse",
        "ApplicationCommandSubcommandGroupOption",
        "ApplicationCommandSubcommandGroupOptionResponse",
        "ApplicationCommandSubcommandOption",
        "ApplicationCommandSubcommandOptionResponse",
        "ApplicationCommandUserOption",
        "ApplicationCommandUserOptionResponse",
    ] {
        r.object::<CommandOption>(name);
    }
    // Choices (the sent and received shapes for strings, integers and numbers in one type)
    for name in [
        "ApplicationCommandOptionIntegerChoice",
        "ApplicationCommandOptionIntegerChoiceResponse",
        "ApplicationCommandOptionNumberChoice",
        "ApplicationCommandOptionNumberChoiceResponse",
        "ApplicationCommandOptionStringChoice",
        "ApplicationCommandOptionStringChoiceResponse",
    ] {
        r.object::<CommandOptionChoice>(name);
    }

    // Command permissions
    r.object::<GuildCommandPermissions>("CommandPermissionsResponse");
    r.object::<CommandPermission>("CommandPermissionResponse");
    r.object::<CommandPermission>("ApplicationCommandPermission");
    r.enumeration::<CommandPermissionType>("ApplicationCommandPermissionType");

    // Responses (the body for each kind in one type)
    r.enumeration::<InteractionCallbackType>("InteractionCallbackTypes");
    for name in [
        "PongInteractionCallbackRequest",
        "CreateMessageInteractionCallbackRequest",
        "UpdateMessageInteractionCallbackRequest",
        "ApplicationCommandAutocompleteCallbackRequest",
        "ModalInteractionCallbackRequest",
        "LaunchActivityInteractionCallbackRequest",
        "SocialLayerSKUPurchaseEligibilityInteractionCallbackRequest",
    ] {
        r.object::<InteractionResponse>(name);
    }
    // Response messages (sending and editing in one type).
    // IncomingWebhookInteractionRequest moved here from the guild_admin domain since only
    // responses use it
    r.object::<InteractionMessage>("IncomingWebhookInteractionRequest");
    r.object::<InteractionMessage>("IncomingWebhookUpdateForInteractionCallbackRequestPartial");
    r.object::<AutocompleteResult>("InteractionApplicationCommandAutocompleteCallbackIntegerData");
    r.object::<AutocompleteResult>("InteractionApplicationCommandAutocompleteCallbackNumberData");
    r.object::<AutocompleteResult>("InteractionApplicationCommandAutocompleteCallbackStringData");
    r.object::<Modal>("ModalInteractionCallbackRequestData");
    r.object::<SkuPurchaseEligibility>("SocialLayerSKUPurchaseEligibilityCallbackData");
    // Moved here from the application domain since only responses use it
    r.enumeration::<SkuIneligibilityReason>("SKUIneligibilityReason");

    // Response results (the three kinds of created resources in one type)
    r.object::<InteractionCallbackResponse>("InteractionCallbackResponse");
    // The spec's InteractionResponse is the Interaction Callback Object of the official docs
    r.object::<InteractionCallback>("InteractionResponse");
    r.object::<InteractionCallbackResource>("CreateMessageInteractionCallbackResponse");
    r.object::<InteractionCallbackResource>("UpdateMessageInteractionCallbackResponse");
    r.object::<InteractionCallbackResource>("LaunchActivityInteractionCallbackResponse");
    r.object::<CallbackActivityInstance>("ActivityInstanceCallbackResponse");
}
