//! アプリケーションコマンドと interaction の型。
//!
//! 3 つにまたがる型 ([`InteractionType`], [`InteractionContextType`],
//! [`AuthorizingIntegrationOwners`]) はこのファイルにある。
//!
//! - `command`: アプリケーションコマンド (作る・変える本文と、権限)。
//! - `payload`: 受け取る interaction。
//! - `callback`: interaction への応答と、その結果。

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
    /// interaction の種類。
    pub enum InteractionType: u8 {
        /// Discord が interaction の受け口を確かめる。
        Ping = 1,
        /// コマンドが使われた。
        ApplicationCommand = 2,
        /// メッセージの部品 (ボタンなど) が使われた。
        MessageComponent = 3,
        /// コマンドのオプションの入力中 (候補を返す)。
        ApplicationCommandAutocomplete = 4,
        /// モーダルが送られた。
        ModalSubmit = 5,
        /// Social SDK の SKU を買えるかを Discord が確かめる。
        SocialLayerSkuPurchaseEligibility = 6,
    }
}

int_enum! {
    /// interaction が使われた (コマンドを使える) 場所。
    pub enum InteractionContextType: u8 {
        /// サーバー。
        Guild = 0,
        /// アプリの bot との DM。
        BotDm = 1,
        /// bot 以外との DM とグループ DM (ユーザーにインストールしたアプリだけ)。
        PrivateChannel = 2,
    }
}

/// interaction を認めたインストール先ごとの ID
/// (JSON ではインストール先の値 `"0"` / `"1"` を鍵にした辞書)。
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct AuthorizingIntegrationOwners {
    /// サーバーへのインストール (`"0"`)。サーバーで使われたらそのサーバーの ID、
    /// bot との DM で使われたら 0。
    #[serde(rename = "0", skip_serializing_if = "Option::is_none")]
    pub guild_install: Option<GuildId>,
    /// ユーザーへのインストール (`"1"`)。認めたユーザーの ID。
    #[serde(rename = "1", skip_serializing_if = "Option::is_none")]
    pub user_install: Option<UserId>,
    /// まだ知らないインストール先。
    #[serde(flatten)]
    pub other: BTreeMap<String, GenericId>,
}

#[cfg(test)]
mod tests;
