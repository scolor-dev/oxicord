//! 受け取る interaction (Gateway の `INTERACTION_CREATE` と、HTTP の受け口に届くもの)。
//!
//! 公式の仕様には受け取る interaction の型がないので、項目と値は公式ドキュメント
//! (developers/interactions/receiving-and-responding.mdx の Interaction Object と、
//! developers/components/reference.mdx の Interaction Response Structure) から。

use std::fmt;

use serde::de::Error as _;
use serde::{Deserialize, Deserializer, Serialize};

use crate::{
    ApplicationId, AttachmentId, AuthorizingIntegrationOwners, Channel, ChannelId, CommandId,
    CommandOptionType, CommandOptionValue, CommandType, ComponentType, Entitlement, GenericId,
    GuildFeature, GuildId, InteractionContextType, InteractionId, InteractionType, Locale, Member,
    Message, Permissions, Resolved, User,
};

/// interaction (コマンド・部品・オートコンプリート・モーダルが使われた)。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Interaction {
    pub id: InteractionId,
    /// どのアプリへの interaction か。
    pub application_id: ApplicationId,
    #[serde(rename = "type")]
    pub kind: InteractionType,
    /// 種類ごとの中身 (`PING` 以外には必ずある)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<InteractionData>,
    /// 使われたサーバー (一部の項目だけ)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub guild: Option<InteractionGuild>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub guild_id: Option<GuildId>,
    /// 使われたチャンネル (一部の項目だけ)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub channel: Option<Channel>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub channel_id: Option<ChannelId>,
    /// 使った人のメンバー情報 (サーバーで使われたとき。`permissions` が入る)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub member: Option<Member>,
    /// 使った人 (DM で使われたとき)。サーバーでは `member` の中にある。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub user: Option<User>,
    /// 応答に使うトークン (15 分使える)。
    pub token: InteractionToken,
    /// 常に 1。
    #[serde(default)]
    pub version: u8,
    /// 部品 (と、部品から開いたモーダル) のとき、その部品のあるメッセージ。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message: Option<Message>,
    /// 使われた場所でアプリが持つ権限。
    #[serde(default)]
    pub app_permissions: Permissions,
    /// 使った人の言語 (`PING` 以外)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub locale: Option<Locale>,
    /// サーバーの言語 (サーバーで使われたとき)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub guild_locale: Option<Locale>,
    /// 使った人の、アプリの SKU のエンタイトルメント (有料のアプリ)。
    #[serde(default)]
    pub entitlements: Vec<Entitlement>,
    /// interaction を認めたインストール先ごとの ID。
    #[serde(default)]
    pub authorizing_integration_owners: AuthorizingIntegrationOwners,
    /// 使われた場所。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub context: Option<InteractionContextType>,
    /// 添付ファイルの大きさの上限 (バイト)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub attachment_size_limit: Option<u64>,
}

impl Interaction {
    /// 使った人 (サーバーでは `member.user`、DM では `user`)。
    #[must_use]
    pub fn author(&self) -> Option<&User> {
        self.member
            .as_ref()
            .and_then(|member| member.user.as_ref())
            .or(self.user.as_ref())
    }
}

/// interaction のトークン。
///
/// 応答やフォローアップのメッセージに使う。ログに出さないよう、Debug は伏せ字にする。
#[derive(Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct InteractionToken(String);

impl InteractionToken {
    #[must_use]
    pub fn new(token: impl Into<String>) -> Self {
        Self(token.into())
    }

    /// トークンそのもの (URL に入れるときだけ使う)。
    #[must_use]
    pub fn expose(&self) -> &str {
        &self.0
    }
}

impl fmt::Debug for InteractionToken {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("InteractionToken(<redacted>)")
    }
}

/// interaction の来たサーバー (一部の項目だけ)。
///
/// 公式ドキュメントは「一部の項目」としか書いていない。実際に届く項目を持つ。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct InteractionGuild {
    pub id: GuildId,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub locale: Option<Locale>,
    #[serde(default)]
    pub features: Vec<GuildFeature>,
}

/// interaction の種類ごとの中身。
///
/// JSON の形で見分ける (`component_type` があれば部品、`components` があればモーダル、
/// それ以外で `id` があればコマンド)。
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(untagged)]
#[non_exhaustive]
pub enum InteractionData {
    /// コマンド (`APPLICATION_COMMAND` と `APPLICATION_COMMAND_AUTOCOMPLETE`)。
    Command(CommandData),
    /// 部品 (`MESSAGE_COMPONENT`)。
    Component(ComponentData),
    /// モーダル (`MODAL_SUBMIT`)。
    ModalSubmit(ModalSubmitData),
    /// まだ知らない形。受け取った JSON をそのまま持つ。
    Unknown(serde_json::Value),
}

impl<'de> Deserialize<'de> for InteractionData {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        fn read<T: serde::de::DeserializeOwned, E: serde::de::Error>(
            value: serde_json::Value,
        ) -> Result<T, E> {
            T::deserialize(value).map_err(E::custom)
        }

        let value = serde_json::Value::deserialize(deserializer)?;
        let Some(object) = value.as_object() else {
            return Err(D::Error::custom("interaction data is not an object"));
        };
        Ok(if object.contains_key("component_type") {
            Self::Component(read(value)?)
        } else if object.contains_key("components") {
            Self::ModalSubmit(read(value)?)
        } else if object.contains_key("id") {
            Self::Command(read(value)?)
        } else {
            Self::Unknown(value)
        })
    }
}

/// コマンドが使われたときの中身 (オートコンプリートも同じ形)。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CommandData {
    pub id: CommandId,
    /// コマンドの名前 (言語ごとの名前でなく、もとの名前)。
    pub name: String,
    #[serde(rename = "type")]
    pub kind: CommandType,
    /// オプションで選ばれたユーザー・ロール・チャンネル・添付ファイルと、
    /// ユーザーコマンド・メッセージコマンドの対象。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub resolved: Option<Resolved>,
    /// 入力されたオプション。オートコンプリートでは入力中の (一部の) 値が入る。
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub options: Vec<CommandDataOption>,
    /// サーバーのコマンドのとき、そのサーバー。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub guild_id: Option<GuildId>,
    /// ユーザーコマンド・メッセージコマンドの対象 (ユーザーかメッセージの ID)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub target_id: Option<GenericId>,
    /// コマンドの版 (公式ドキュメントのオートコンプリートの例にだけある)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub version: Option<GenericId>,
}

impl CommandData {
    /// オートコンプリートで入力中のオプション (サブコマンドの中も探す)。
    #[must_use]
    pub fn focused(&self) -> Option<&CommandDataOption> {
        fn find(options: &[CommandDataOption]) -> Option<&CommandDataOption> {
            options
                .iter()
                .find_map(|o| if o.focused { Some(o) } else { find(&o.options) })
        }
        find(&self.options)
    }
}

/// 入力されたオプション。
///
/// 引数なら `value` が、サブコマンド・サブコマンドグループなら `options` が入る。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CommandDataOption {
    pub name: String,
    #[serde(rename = "type")]
    pub kind: CommandOptionType,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub value: Option<CommandOptionValue>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub options: Vec<CommandDataOption>,
    /// オートコンプリートで入力中のオプションか。
    #[serde(default, skip_serializing_if = "crate::serde_helpers::is_false")]
    pub focused: bool,
}

/// メッセージの部品が使われたときの中身。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ComponentData {
    /// 部品の `custom_id`。
    pub custom_id: String,
    pub component_type: ComponentType,
    /// 部品を見分ける番号。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<u32>,
    /// セレクトメニューで選ばれた値 (文字列のセレクトメニューは選択肢の値、
    /// ほかは ID)。セレクトメニューでは必ずある。
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub values: Vec<String>,
    /// 選ばれたユーザー・ロール・チャンネル。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub resolved: Option<Resolved>,
}

/// モーダルが送られたときの中身。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ModalSubmitData {
    /// モーダルの `custom_id`。
    pub custom_id: String,
    /// 入力された値 (モーダルの部品の並びのまま)。
    pub components: Vec<SubmittedComponent>,
    /// 選ばれたユーザー・ロール・チャンネルと、上げられたファイル。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub resolved: Option<Resolved>,
}

impl ModalSubmitData {
    /// `custom_id` の部品 (ラベルやアクションロウの中も探す)。
    #[must_use]
    pub fn component(&self, custom_id: &str) -> Option<&SubmittedComponent> {
        fn find<'a>(list: &'a [SubmittedComponent], id: &str) -> Option<&'a SubmittedComponent> {
            list.iter().find_map(|c| {
                if c.custom_id.as_deref() == Some(id) {
                    Some(c)
                } else {
                    find(&c.components, id).or_else(|| {
                        c.component
                            .as_deref()
                            .and_then(|inner| find(std::slice::from_ref(inner), id))
                    })
                }
            })
        }
        find(&self.components, custom_id)
    }
}

/// モーダルで送られた部品の値。
///
/// メッセージの部品 ([`crate::Component`]) とは形が違う。種類ごとに入る項目:
/// - アクションロウ (`1`): `components`
/// - 文字の入力欄 (`4`): `value` (文字列)
/// - セレクトメニュー (`3`, `5`-`8`): `values` (選択肢の値か ID)、`resolved`
/// - Markdown の文 (`10`): `id` だけ
/// - ラベル (`18`): `component`
/// - ファイルを上げる欄 (`19`): `values` (添付ファイルの ID。中身は `resolved` にある)
/// - ラジオボタン (`21`): `value` (選んだ値の文字列。選ばなければ None)
/// - チェックボックスのまとまり (`22`): `values` (選んだ値。なければ空)
/// - チェックボックス (`23`): `value` (真偽)
/// - 色を選ぶ欄 (`28`): `value` (RGB の整数。選ばなければ None)
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SubmittedComponent {
    #[serde(rename = "type")]
    pub kind: ComponentType,
    /// 部品を見分ける番号。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub custom_id: Option<String>,
    /// 入力された値 (文字の入力欄・ラジオボタン・チェックボックス・色)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub value: Option<SubmittedValue>,
    /// 選ばれた値 (セレクトメニュー・ファイル・チェックボックスのまとまり)。
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub values: Vec<String>,
    /// セレクトメニューで選ばれたもの。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub resolved: Option<Resolved>,
    /// ラベルの中の部品。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub component: Option<Box<SubmittedComponent>>,
    /// アクションロウの中の部品。
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub components: Vec<SubmittedComponent>,
}

impl SubmittedComponent {
    /// 文字列の値 (文字の入力欄・ラジオボタン)。
    #[must_use]
    pub fn text(&self) -> Option<&str> {
        match &self.value {
            Some(SubmittedValue::String(s)) => Some(s),
            _ => None,
        }
    }

    /// 真偽の値 (チェックボックス)。
    #[must_use]
    pub const fn checked(&self) -> Option<bool> {
        match self.value {
            Some(SubmittedValue::Boolean(v)) => Some(v),
            _ => None,
        }
    }

    /// 整数の値 (色を選ぶ欄の RGB)。
    #[must_use]
    pub const fn integer(&self) -> Option<i64> {
        match self.value {
            Some(SubmittedValue::Integer(v)) => Some(v),
            _ => None,
        }
    }

    /// 上げられたファイルの ID (ファイルを上げる欄)。
    #[must_use]
    pub fn attachment_ids(&self) -> Vec<AttachmentId> {
        self.values
            .iter()
            .filter_map(|v| v.parse::<u64>().ok())
            .map(AttachmentId::new)
            .collect()
    }
}

/// モーダルで入力された 1 つの値。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(untagged)]
#[non_exhaustive]
pub enum SubmittedValue {
    Boolean(bool),
    Integer(i64),
    String(String),
}
