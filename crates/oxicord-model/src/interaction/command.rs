//! アプリケーションコマンド (スラッシュコマンド・ユーザーコマンド・メッセージコマンド・
//! エントリーポイントコマンド) と、その権限。
//!
//! 項目と値は公式の仕様と公式ドキュメント (developers/interactions/application-commands.mdx) から。

use std::collections::HashMap;

use serde::{Deserialize, Serialize};

use crate::{
    ApplicationId, ApplicationIntegrationType, ChannelType, CommandId, CommandPermissionId,
    GenericId, GuildId, InteractionContextType, Locale, Nullable, Permissions,
};

/// 言語ごとの名前・説明 (鍵は言語、値はその言語での文字列)。
pub type Localizations = HashMap<Locale, String>;

/// アプリケーションコマンド (受け取る形)。
///
/// コマンドの一覧 (`GET .../commands`) では、`name_localizations` と
/// `description_localizations` の代わりに、頼んだ人の言語での `name_localized` と
/// `description_localized` が入る (`with_localizations=true` なら辞書が入る)。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ApplicationCommand {
    pub id: CommandId,
    /// 種類。省かれたら `CHAT_INPUT`。
    #[serde(rename = "type", default)]
    pub kind: CommandType,
    pub application_id: ApplicationId,
    /// サーバーのコマンドのとき、そのサーバー。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub guild_id: Option<GuildId>,
    /// 名前 (1-32 文字)。
    pub name: String,
    /// 頼んだ人の言語での名前 (一覧のとき)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name_localized: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name_localizations: Option<Localizations>,
    /// 説明 (1-100 文字)。ユーザーコマンドとメッセージコマンドでは空。
    pub description: String,
    /// 頼んだ人の言語での説明 (一覧のとき)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description_localized: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description_localizations: Option<Localizations>,
    /// オプション (`CHAT_INPUT` だけ。25 個まで)。
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub options: Vec<CommandOption>,
    /// 使うのに要る権限。`None` ならだれでも使える。空 (`"0"`) なら管理者だけ。
    pub default_member_permissions: Option<Permissions>,
    /// bot との DM で使えるか (非推奨。`contexts` を使う)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dm_permission: Option<bool>,
    /// サーバーに入れたとき最初から使えるか (非推奨。公式ドキュメントだけにある)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub default_permission: Option<bool>,
    /// 年齢制限のあるコマンドか。
    #[serde(default)]
    pub nsfw: bool,
    /// 使えるインストール先 (グローバルのコマンドだけ)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub integration_types: Option<Vec<ApplicationIntegrationType>>,
    /// 使える場所 (グローバルのコマンドだけ。サーバーのコマンドでは `None`)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub contexts: Option<Vec<InteractionContextType>>,
    /// 大きく変わるたびに増える版の ID。
    pub version: GenericId,
    /// だれが interaction を受けるか (`PRIMARY_ENTRY_POINT` だけ)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub handler: Option<CommandHandler>,
}

int_enum! {
    /// コマンドの種類。
    #[derive(Default)]
    pub enum CommandType: u8 {
        /// スラッシュコマンド (`/` で打つ)。
        #[default]
        ChatInput = 1,
        /// ユーザーを右クリック (長押し) して使う。
        User = 2,
        /// メッセージを右クリック (長押し) して使う。
        Message = 3,
        /// アプリのいちばんの入り口 (アクティビティを始める)。
        PrimaryEntryPoint = 4,
    }
}

int_enum! {
    /// エントリーポイントコマンドの interaction をだれが受けるか。
    pub enum CommandHandler: u8 {
        /// アプリが interaction のトークンで応答する。
        AppHandler = 1,
        /// Discord がアクティビティを始め、メッセージを送る (アプリは関わらない)。
        DiscordLaunchActivity = 2,
    }
}

/// コマンドを作る・変える・まとめて上書きする本文。
///
/// - 作る (`POST .../commands`): `name` が要る。同じ名前のコマンドがあれば上書きする。
/// - 変える (`PATCH .../commands/{id}`): 入れた項目だけが変わる (中身はまるごと置き換わる)。
/// - まとめて上書きする (`PUT .../commands`): この型の配列。`id` があればそのコマンドを更新する。
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct EditCommand {
    /// 更新するコマンド (まとめて上書きするときだけ)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<CommandId>,
    /// 種類 (作るときだけ。省くと `CHAT_INPUT`)。
    #[serde(rename = "type", skip_serializing_if = "Option::is_none")]
    pub kind: Option<CommandType>,
    /// 名前 (1-32 文字)。`CHAT_INPUT` は小文字・数字・`-`・`_` など。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// 言語ごとの名前。null で消す。
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub name_localizations: Nullable<Localizations>,
    /// 説明 (1-100 文字。`CHAT_INPUT` と `PRIMARY_ENTRY_POINT` だけ)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// 言語ごとの説明。null で消す。
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub description_localizations: Nullable<Localizations>,
    /// オプション (`CHAT_INPUT` だけ。25 個まで。必須のものを先に並べる)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub options: Option<Vec<CommandOption>>,
    /// 使うのに要る権限。null ならだれでも使える。空 (`"0"`) なら管理者だけ。
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub default_member_permissions: Nullable<Permissions>,
    /// bot との DM で使えるか (非推奨。`contexts` を使う)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dm_permission: Option<bool>,
    /// サーバーに入れたとき最初から使えるか (非推奨。公式ドキュメントだけにある)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub default_permission: Option<bool>,
    /// 使えるインストール先 (グローバルのコマンドだけ)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub integration_types: Option<Vec<ApplicationIntegrationType>>,
    /// 使える場所 (グローバルのコマンドだけ)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub contexts: Option<Vec<InteractionContextType>>,
    /// 年齢制限のあるコマンドにするか (仕様になく、公式ドキュメントだけにある)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub nsfw: Option<bool>,
    /// だれが interaction を受けるか (`PRIMARY_ENTRY_POINT` だけ)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub handler: Option<CommandHandler>,
}

/// コマンドのオプション (引数・サブコマンド・サブコマンドグループ)。
///
/// 送る形と受け取る形を 1 つにまとめた。種類 (`type`) によって使える項目が違う。
/// - `choices`, `autocomplete`: `STRING`, `INTEGER`, `NUMBER` (両方は使えない)
/// - `options`: `SUB_COMMAND` (引数)、`SUB_COMMAND_GROUP` (サブコマンド)
/// - `channel_types`: `CHANNEL`
/// - `min_value`, `max_value`: `INTEGER` (整数)、`NUMBER` (小数)
/// - `min_length`, `max_length`: `STRING`
/// - `file_types`: `ATTACHMENT`
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CommandOption {
    #[serde(rename = "type")]
    pub kind: CommandOptionType,
    /// 名前 (1-32 文字。同じ並びの中で重ならない)。
    pub name: String,
    /// 頼んだ人の言語での名前 (コマンドの一覧のとき)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name_localized: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name_localizations: Option<Localizations>,
    /// 説明 (1-100 文字)。
    pub description: String,
    /// 頼んだ人の言語での説明 (コマンドの一覧のとき)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description_localized: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description_localizations: Option<Localizations>,
    /// 必須か (サブコマンドとサブコマンドグループ以外)。
    #[serde(default, skip_serializing_if = "crate::serde_helpers::is_false")]
    pub required: bool,
    /// 選べる値 (25 個まで)。あれば、これ以外の値は選べない。
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub choices: Vec<CommandOptionChoice>,
    /// 中のオプション (25 個まで)。
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub options: Vec<CommandOption>,
    /// 選べるチャンネルの種類 (空ならすべて)。
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub channel_types: Vec<ChannelType>,
    /// いちばん小さい値。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub min_value: Option<CommandOptionValue>,
    /// いちばん大きい値。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_value: Option<CommandOptionValue>,
    /// いちばん短い長さ (0-6000)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub min_length: Option<u16>,
    /// いちばん長い長さ (1-6000)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_length: Option<u16>,
    /// 入力中に候補を求める (`APPLICATION_COMMAND_AUTOCOMPLETE` が届く) か。
    #[serde(default, skip_serializing_if = "crate::serde_helpers::is_false")]
    pub autocomplete: bool,
    /// 選べるファイルの種類 (`image`, `video`, `audio` か、`.pdf` のような拡張子。10 個まで)。
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub file_types: Vec<String>,
}

impl CommandOption {
    /// 種類・名前・説明だけのオプション。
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
    /// コマンドのオプションの種類。
    pub enum CommandOptionType: u8 {
        /// サブコマンド。
        SubCommand = 1,
        /// サブコマンドのまとまり。
        SubCommandGroup = 2,
        /// 文字列。
        String = 3,
        /// 整数 (-2^53+1 から 2^53-1)。
        Integer = 4,
        /// 真偽。
        Boolean = 5,
        /// ユーザー。
        User = 6,
        /// チャンネル (カテゴリーを含むすべての種類)。
        Channel = 7,
        /// ロール。
        Role = 8,
        /// メンションできるもの (ユーザーとロール)。
        Mentionable = 9,
        /// 小数 (-2^53 から 2^53)。
        Number = 10,
        /// 添付ファイル。
        Attachment = 11,
    }
}

/// オプションの選べる値 (オートコンプリートの候補も同じ形)。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CommandOptionChoice {
    /// 見せる名前 (1-100 文字)。
    pub name: String,
    /// 頼んだ人の言語での名前 (コマンドの一覧のとき)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name_localized: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name_localizations: Option<Localizations>,
    /// 値。オプションの種類に合わせる (`STRING` は 100 文字までの文字列、
    /// `INTEGER` は整数、`NUMBER` は小数)。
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

/// オプションの値 (選べる値、範囲、使われたときに入力された値)。
///
/// JSON の形で見分ける。ユーザー・チャンネル・ロールなどの ID は文字列で届く。
/// 小数の値でも、小数点のない数 (`2`) なら [`CommandOptionValue::Integer`] になる。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
#[non_exhaustive]
pub enum CommandOptionValue {
    /// 真偽 (`BOOLEAN` の入力)。
    Boolean(bool),
    /// 整数。
    Integer(i64),
    /// 小数。
    Number(f64),
    /// 文字列 (ID を含む)。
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

    /// 数として読む (整数も小数にする)。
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

    /// ID として読む (`USER`, `CHANNEL`, `ROLE`, `MENTIONABLE`, `ATTACHMENT` の入力)。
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

/// サーバーでのコマンドの権限 (`GET .../commands/{id}/permissions` と
/// Gateway の `APPLICATION_COMMAND_PERMISSIONS_UPDATE`)。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GuildCommandPermissions {
    /// コマンドの ID。アプリケーションの ID のときは、個別の設定のないすべてのコマンドに効く。
    pub id: GenericId,
    pub application_id: ApplicationId,
    pub guild_id: GuildId,
    /// 権限 (100 個まで)。
    pub permissions: Vec<CommandPermission>,
}

/// コマンドの権限を書き換える (`PUT .../commands/{id}/permissions`)。
///
/// 前の設定はすべて置き換わる。ボットのトークンでなく、Bearer トークンが要る。
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct EditCommandPermissions {
    /// 権限 (100 個まで)。
    pub permissions: Vec<CommandPermission>,
}

/// 1 つのロール・ユーザー・チャンネルについての、コマンドの権限。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CommandPermission {
    /// ロール・ユーザー・チャンネルの ID。[`CommandPermission::everyone`] と
    /// [`CommandPermission::all_channels`] も使える。
    pub id: CommandPermissionId,
    #[serde(rename = "type")]
    pub kind: CommandPermissionType,
    /// `true` なら使える、`false` なら使えない。
    pub permission: bool,
}

impl CommandPermission {
    /// サーバーのすべてのメンバー (`@everyone`) を表す ID (サーバーの ID と同じ)。
    #[must_use]
    pub const fn everyone(guild_id: GuildId) -> CommandPermissionId {
        guild_id.cast()
    }

    /// サーバーのすべてのチャンネルを表す ID (サーバーの ID から 1 を引いたもの)。
    #[must_use]
    pub const fn all_channels(guild_id: GuildId) -> CommandPermissionId {
        CommandPermissionId::new(guild_id.get().saturating_sub(1))
    }
}

int_enum! {
    /// コマンドの権限の対象の種類。
    pub enum CommandPermissionType: u8 {
        Role = 1,
        User = 2,
        Channel = 3,
    }
}
