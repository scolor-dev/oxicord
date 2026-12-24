//! 自動モデレーション (developers/resources/auto-moderation.mdx)。
//!
//! 仕様はルールの種類 (キーワード・スパム・既定のキーワード・メンションのスパム・
//! プロフィール) ごとに型を分けているが、違うのは `trigger_metadata` の中身だけなので
//! 1 つの型にまとめた。処置 (action) も同じ。

use serde::{Deserialize, Serialize};

use crate::{AutoModerationRuleId, ChannelId, GuildId, MessageId, RoleId, UserId};

/// 自動モデレーションのルール。
///
/// `GET /guilds/{id}/auto-moderation/rules` などと、Gateway の `AUTO_MODERATION_RULE_*` で届く。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AutoModerationRule {
    pub id: AutoModerationRuleId,
    pub guild_id: GuildId,
    pub name: String,
    /// 最初に作った人。
    pub creator_id: UserId,
    /// どの場面で調べるか。
    pub event_type: AutoModerationEventType,
    /// 何を調べるか。
    pub trigger_type: AutoModerationTriggerType,
    /// 調べ方の設定 (`trigger_type` で使う項目が決まる)。
    pub trigger_metadata: AutoModerationTriggerMetadata,
    /// 引っかかったときの処置。
    pub actions: Vec<AutoModerationAction>,
    pub enabled: bool,
    /// 対象にしないロール (20 個まで)。
    #[serde(default)]
    pub exempt_roles: Vec<RoleId>,
    /// 対象にしないチャンネル (50 個まで)。
    #[serde(default)]
    pub exempt_channels: Vec<ChannelId>,
}

/// ルールの調べ方の設定。受け取るときも送るときも同じ型。
///
/// | 項目 | 使うルールの種類 |
/// |-|-|
/// | `keyword_filter`, `regex_patterns` | `KEYWORD`, `USER_PROFILE` |
/// | `presets` | `DEFAULT_KEYWORD_LIST` |
/// | `allow_list` | `KEYWORD`, `DEFAULT_KEYWORD_LIST`, `USER_PROFILE` |
/// | `mention_total_limit`, `mention_raid_protection_enabled` | `MENTION_SPAM` |
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct AutoModerationTriggerMetadata {
    /// 探す語 (1000 個まで。1 つ 60 文字まで。`*` で前方・後方・部分一致)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub keyword_filter: Option<Vec<String>>,
    /// 探す正規表現 (Rust の regex。10 個まで。1 つ 260 文字まで)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub regex_patterns: Option<Vec<String>>,
    /// Discord が用意した語のまとまり。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub presets: Option<Vec<AutoModerationKeywordPreset>>,
    /// 引っかけない語 (`KEYWORD` と `USER_PROFILE` は 100 個まで、
    /// `DEFAULT_KEYWORD_LIST` は 1000 個まで。1 つ 60 文字まで)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub allow_list: Option<Vec<String>>,
    /// 1 つのメッセージで許すメンション (ユーザーとロール) の数 (50 まで)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mention_total_limit: Option<u8>,
    /// メンションの集団攻撃を自動で見つけるか。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mention_raid_protection_enabled: Option<bool>,
}

/// ルールに引っかかったときの処置。受け取るときも送るときも同じ型。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AutoModerationAction {
    #[serde(rename = "type")]
    pub kind: AutoModerationActionType,
    /// 処置の設定 (`type` で使う項目が決まる。要らない種類では省ける)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub metadata: Option<AutoModerationActionMetadata>,
}

/// 処置の設定。
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct AutoModerationActionMetadata {
    /// 報告を書き込むチャンネル (`FLAG_TO_CHANNEL`)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub channel_id: Option<ChannelId>,
    /// タイムアウトの長さ (秒。2419200 = 4 週間まで。`USER_COMMUNICATION_DISABLED`)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub duration_seconds: Option<u32>,
    /// メッセージを止めたときに本人に見せる説明 (`BLOCK_MESSAGE`。仕様では 300 文字まで、
    /// 公式ドキュメントでは 150 文字まで)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub custom_message: Option<String>,
}

/// ルールを作る (`POST /guilds/{id}/auto-moderation/rules`)。
///
/// 仕様はルールの種類ごとに型を分けているが、違うのは `trigger_metadata` の中身だけ。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CreateAutoModerationRule {
    /// 名前 (100 文字まで)。
    pub name: String,
    pub event_type: AutoModerationEventType,
    pub trigger_type: AutoModerationTriggerType,
    /// 調べ方の設定 (`DEFAULT_KEYWORD_LIST` と `USER_PROFILE` では要る)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub trigger_metadata: Option<AutoModerationTriggerMetadata>,
    /// 処置 (1-5 個)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub actions: Option<Vec<AutoModerationAction>>,
    /// 有効にするか (省くと `false`)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub enabled: Option<bool>,
    /// 対象にしないロール (20 個まで)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub exempt_roles: Option<Vec<RoleId>>,
    /// 対象にしないチャンネル (50 個まで)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub exempt_channels: Option<Vec<ChannelId>>,
}

/// ルールを変える (`PATCH /guilds/{id}/auto-moderation/rules/{id}`)。入れなかった項目はそのまま。
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct EditAutoModerationRule {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub event_type: Option<AutoModerationEventType>,
    /// 仕様にはあるが、公式ドキュメントでは変えられない。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub trigger_type: Option<AutoModerationTriggerType>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub trigger_metadata: Option<AutoModerationTriggerMetadata>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub actions: Option<Vec<AutoModerationAction>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub enabled: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub exempt_roles: Option<Vec<RoleId>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub exempt_channels: Option<Vec<ChannelId>>,
}

/// ルールが働いて処置をした (Gateway の `AUTO_MODERATION_ACTION_EXECUTION`)。
///
/// 仕様にない。項目は公式ドキュメント (developers/events/gateway-events.mdx) から。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AutoModerationActionExecution {
    pub guild_id: GuildId,
    /// した処置。
    pub action: AutoModerationAction,
    pub rule_id: AutoModerationRuleId,
    pub rule_trigger_type: AutoModerationTriggerType,
    /// 引っかかった内容を書いた人。
    pub user_id: UserId,
    /// 内容を書いたチャンネル。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub channel_id: Option<ChannelId>,
    /// 内容のあるメッセージ (止められたとき・メッセージでないときはない)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message_id: Option<MessageId>,
    /// 処置で書き込んだ報告のメッセージ (`FLAG_TO_CHANNEL` のときだけ)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub alert_system_message_id: Option<MessageId>,
    /// 書いた内容 (`MESSAGE_CONTENT` の intent が要る。ないときは空)。
    #[serde(default)]
    pub content: String,
    /// ルールで設定した語のうち、引っかかったもの。
    pub matched_keyword: Option<String>,
    /// 内容のうち、引っかかった部分 (`MESSAGE_CONTENT` の intent が要る)。
    pub matched_content: Option<String>,
}

int_enum! {
    /// ルールが何を調べるか (公式ドキュメントでの名前は括弧の中)。
    pub enum AutoModerationTriggerType: u8 {
        /// 設定した語 (`KEYWORD`。サーバーに 6 個まで)。
        Keyword = 1,
        /// スパムらしい内容 (`SPAM`。1 個まで)。
        MlSpam = 3,
        /// Discord が用意した語のまとまり (`KEYWORD_PRESET`。1 個まで)。
        DefaultKeywordList = 4,
        /// メンションが多すぎる (`MENTION_SPAM`。1 個まで)。
        MentionSpam = 5,
        /// メンバーのプロフィールの語 (`MEMBER_PROFILE`。1 個まで)。
        UserProfile = 6,
    }
}

int_enum! {
    /// ルールをどの場面で調べるか (公式ドキュメントでの名前は括弧の中)。
    pub enum AutoModerationEventType: u8 {
        /// メッセージを送った・編集したとき (`MESSAGE_SEND`)。
        MessageSend = 1,
        /// メンバーが参加した・プロフィールを変えたとき (`MEMBER_UPDATE`)。
        GuildMemberJoinOrUpdate = 2,
    }
}

int_enum! {
    /// Discord が用意した語のまとまり。
    pub enum AutoModerationKeywordPreset: u8 {
        /// 罵り言葉。
        Profanity = 1,
        /// 性的な語。
        SexualContent = 2,
        /// 差別的な語。
        Slurs = 3,
    }
}

int_enum! {
    /// 処置の種類 (公式ドキュメントでの名前は括弧の中)。
    pub enum AutoModerationActionType: u8 {
        /// メッセージを止める (`BLOCK_MESSAGE`)。
        BlockMessage = 1,
        /// 内容をチャンネルに報告する (`SEND_ALERT_MESSAGE`)。
        FlagToChannel = 2,
        /// タイムアウトにする (`TIMEOUT`。`KEYWORD` と `MENTION_SPAM` のルールだけ)。
        UserCommunicationDisabled = 3,
        /// テキスト・ボイスなどを使えなくする (`BLOCK_MEMBER_INTERACTION`)。
        QuarantineUser = 4,
    }
}
