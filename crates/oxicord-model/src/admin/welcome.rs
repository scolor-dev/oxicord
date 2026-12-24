//! ようこそ画面 (developers/resources/guild.mdx の Welcome Screen) と、
//! 新しいメンバー向けのホームの設定 (サーバーガイド。仕様にだけある)。

use serde::{Deserialize, Serialize};

use crate::{ChannelId, EmojiId, GuildId, Nullable, PartialEmoji, UserId};

/// ようこそ画面 (`GET /guilds/{id}/welcome-screen`、招待のサーバーの `welcome_screen`)。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WelcomeScreen {
    /// ようこそ画面に出すサーバーの説明。
    pub description: Option<String>,
    /// ようこそ画面に出すチャンネル (5 つまで)。
    pub welcome_channels: Vec<WelcomeScreenChannel>,
}

/// ようこそ画面に出すチャンネル。受け取るときも送るときも同じ型。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WelcomeScreenChannel {
    pub channel_id: ChannelId,
    /// チャンネルの説明 (送るときは 1-50 文字)。
    pub description: String,
    /// カスタム絵文字。
    pub emoji_id: Option<EmojiId>,
    /// カスタム絵文字の名前か Unicode の絵文字 (絵文字がなければ null)。
    pub emoji_name: Option<String>,
}

/// ようこそ画面を変える (`PATCH /guilds/{id}/welcome-screen`)。入れなかった項目はそのまま。
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct EditWelcomeScreen {
    /// 有効にするか。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub enabled: Option<bool>,
    /// 出すチャンネル (5 つまで)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub welcome_channels: Option<Vec<WelcomeScreenChannel>>,
    /// サーバーの説明 (140 文字まで。null で消す)。
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub description: Nullable<String>,
}

/// 新しいメンバー向けのホームの設定 (`GET /guilds/{id}/new-member-welcome`。仕様にだけある)。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GuildHomeSettings {
    pub guild_id: GuildId,
    pub enabled: bool,
    /// ようこそのメッセージ。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub welcome_message: Option<WelcomeMessage>,
    /// 新しいメンバーにしてほしいこと。
    #[serde(default)]
    pub new_member_actions: Vec<NewMemberAction>,
    /// 役に立つチャンネル。
    #[serde(default)]
    pub resource_channels: Vec<ResourceChannel>,
}

/// ようこそのメッセージ (仕様にだけある)。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WelcomeMessage {
    /// 書いた人として出す人。
    pub author_ids: Vec<UserId>,
    pub message: String,
}

/// 新しいメンバーにしてほしいこと (仕様にだけある)。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NewMemberAction {
    pub channel_id: ChannelId,
    pub action_type: NewMemberActionType,
    pub title: String,
    pub description: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub emoji: Option<PartialEmoji>,
    /// アイコンの画像のハッシュ。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub icon: Option<String>,
}

int_enum! {
    /// 新しいメンバーにしてほしいことの種類 (仕様にだけある)。
    pub enum NewMemberActionType: u8 {
        /// チャンネルを見る。
        View = 0,
        /// チャンネルで話す。
        Talk = 1,
    }
}

/// 役に立つチャンネル (仕様にだけある)。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ResourceChannel {
    pub channel_id: ChannelId,
    pub title: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub emoji: Option<PartialEmoji>,
    /// アイコンの画像のハッシュ。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub icon: Option<String>,
    pub description: String,
}
