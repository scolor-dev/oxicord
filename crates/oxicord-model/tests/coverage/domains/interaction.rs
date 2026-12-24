//! 分野: interaction (アプリケーションコマンド・interaction への応答)
//!
//! 受け取る interaction そのもの (`INTERACTION_CREATE`) は仕様にないので、
//! [`Interaction`] は src/interaction の単体テストで確かめる。

use oxicord_model::*;

use crate::registry::Registry;

pub fn register(r: &mut Registry) {
    // メッセージの interaction の情報が使うので、message の分野で先に作った
    r.enumeration::<InteractionType>("InteractionTypes");
    r.enumeration::<InteractionContextType>("InteractionContextType");

    // コマンド (作る・変える・まとめて上書きする本文を 1 つの型で)
    r.object::<ApplicationCommand>("ApplicationCommandResponse");
    r.object::<EditCommand>("ApplicationCommandCreateRequest");
    r.object::<EditCommand>("ApplicationCommandPatchRequestPartial");
    r.object::<EditCommand>("ApplicationCommandUpdateRequest");
    r.enumeration::<CommandType>("ApplicationCommandType");
    r.enumeration::<CommandHandler>("ApplicationCommandHandler");

    // オプション (11 種類の、送る形と受け取る形を 1 つの型で)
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
    // 選べる値 (文字列・整数・小数の、送る形と受け取る形を 1 つの型で)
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

    // コマンドの権限
    r.object::<GuildCommandPermissions>("CommandPermissionsResponse");
    r.object::<CommandPermission>("CommandPermissionResponse");
    r.object::<CommandPermission>("ApplicationCommandPermission");
    r.enumeration::<CommandPermissionType>("ApplicationCommandPermissionType");

    // 応答 (種類ごとの本文を 1 つの型で)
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
    // 応答のメッセージ (送るときと書き換えるときを 1 つの型で)。
    // IncomingWebhookInteractionRequest は応答でしか使わないので guild_admin の分野から移した
    r.object::<InteractionMessage>("IncomingWebhookInteractionRequest");
    r.object::<InteractionMessage>("IncomingWebhookUpdateForInteractionCallbackRequestPartial");
    r.object::<AutocompleteResult>("InteractionApplicationCommandAutocompleteCallbackIntegerData");
    r.object::<AutocompleteResult>("InteractionApplicationCommandAutocompleteCallbackNumberData");
    r.object::<AutocompleteResult>("InteractionApplicationCommandAutocompleteCallbackStringData");
    r.object::<Modal>("ModalInteractionCallbackRequestData");
    r.object::<SkuPurchaseEligibility>("SocialLayerSKUPurchaseEligibilityCallbackData");
    // 応答でしか使わないので application の分野から移した
    r.enumeration::<SkuIneligibilityReason>("SKUIneligibilityReason");

    // 応答の結果 (作られたもの 3 種類を 1 つの型で)
    r.object::<InteractionCallbackResponse>("InteractionCallbackResponse");
    // 仕様の InteractionResponse は、公式ドキュメントの Interaction Callback Object
    r.object::<InteractionCallback>("InteractionResponse");
    r.object::<InteractionCallbackResource>("CreateMessageInteractionCallbackResponse");
    r.object::<InteractionCallbackResource>("UpdateMessageInteractionCallbackResponse");
    r.object::<InteractionCallbackResource>("LaunchActivityInteractionCallbackResponse");
    r.object::<CallbackActivityInstance>("ActivityInstanceCallbackResponse");
}
