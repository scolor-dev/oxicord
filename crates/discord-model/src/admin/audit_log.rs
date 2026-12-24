//! 監査ログ。
//!
//! 操作の種類と `options` の項目は、公式の仕様と公式ドキュメント
//! (developers/resources/audit-log.mdx) を合わせたもの。

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::{
    ApplicationCommand, ApplicationId, AuditLogEntryId, AutoModerationRule, Channel, ChannelId,
    GenericId, GuildId, Integration, IntegrationType, MessageId, ScheduledEvent, User, UserId,
    Webhook,
};

/// サーバーの監査ログ (`GET /guilds/{id}/audit-logs`)。
///
/// 記録の中で参照しているもの (ユーザー・Webhook など) も一緒に届く。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AuditLog {
    /// 記録 (新しい順。`after` を使ったときは古い順)。
    #[serde(default)]
    pub audit_log_entries: Vec<AuditLogEntry>,
    /// 参照しているユーザー。
    #[serde(default)]
    pub users: Vec<User>,
    /// 参照している連携 (一部の項目だけ)。
    #[serde(default)]
    pub integrations: Vec<Integration>,
    /// 参照している Webhook。
    #[serde(default)]
    pub webhooks: Vec<Webhook>,
    /// 参照しているイベント。
    #[serde(default)]
    pub guild_scheduled_events: Vec<ScheduledEvent>,
    /// 参照しているスレッド (アーカイブされたものも)。
    #[serde(default)]
    pub threads: Vec<Channel>,
    /// 参照しているコマンド。
    #[serde(default)]
    pub application_commands: Vec<ApplicationCommand>,
    /// 参照している自動モデレーションのルール (仕様では要素に null を許す。null は読み飛ばす)。
    #[serde(default, deserialize_with = "crate::serde_helpers::skip_nulls")]
    pub auto_moderation_rules: Vec<AutoModerationRule>,
}

/// 監査ログの 1 件。
///
/// Gateway の `GUILD_AUDIT_LOG_ENTRY_CREATE` でも届く (そのときは `guild_id` が入る)。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AuditLogEntry {
    pub id: AuditLogEntryId,
    /// 操作の種類。
    pub action_type: AuditLogEvent,
    /// 操作した人 (またはアプリ)。
    pub user_id: Option<UserId>,
    /// 操作の対象 (Webhook・ユーザー・ロールなど。種類は `action_type` で決まる)。
    /// `APPLICATION_COMMAND_PERMISSION_UPDATE` ではコマンドかアプリの ID。
    pub target_id: Option<GenericId>,
    /// 変わった値。
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub changes: Vec<AuditLogChange>,
    /// 操作の種類ごとの追加の情報。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub options: Option<AuditLogOptions>,
    /// 理由 (`X-Audit-Log-Reason` で渡したもの。1-512 文字)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
    /// サーバー (Gateway の `GUILD_AUDIT_LOG_ENTRY_CREATE` だけ。公式ドキュメントにだけある)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub guild_id: Option<GuildId>,
}

/// 監査ログの、変わった値 1 つ。
///
/// 値の型は `key` の項目の型と同じなので、JSON の値のまま持つ。例外がある:
/// - `MEMBER_ROLE_UPDATE` は `key` が `$add` / `$remove` で、値はロールの `id` と `name` の配列。
/// - `APPLICATION_COMMAND_PERMISSION_UPDATE` は `key` がロール・チャンネル・ユーザーの ID で、
///   値は権限の設定。
/// - 招待は `channel` の代わりに `channel_id`、Webhook は `avatar` の代わりに `avatar_hash`。
///
/// `new_value` がなく `old_value` があれば、値は消された (null になった)。
/// `old_value` がなければ、前は null だった。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AuditLogChange {
    /// 変わった項目の名前。
    pub key: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub new_value: Option<serde_json::Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub old_value: Option<serde_json::Value>,
}

/// 監査ログの、操作の種類ごとの追加の情報。
///
/// Discord は値をすべて文字列で送る (数も `"5"` のような文字列)。
/// 仕様では「文字列の値を持つ object」とだけあるので、項目は公式ドキュメントから。
/// ここにない項目も `other` に捨てずに持つ。
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct AuditLogOptions {
    /// 権限を変えられたコマンドのアプリ (`APPLICATION_COMMAND_PERMISSION_UPDATE`)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub application_id: Option<ApplicationId>,
    /// 働いた自動モデレーションのルールの名前 (`AUTO_MODERATION_*` の処置)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub auto_moderation_rule_name: Option<String>,
    /// 働いた自動モデレーションのルールの種類 (数値の文字列。`AUTO_MODERATION_*` の処置)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub auto_moderation_rule_trigger_type: Option<String>,
    /// 対象のあったチャンネル (`MEMBER_MOVE`, `MESSAGE_PIN`, `MESSAGE_DELETE`,
    /// `STAGE_INSTANCE_*`, `AUTO_MODERATION_*` の処置, `VOICE_CHANNEL_STATUS_*` など)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub channel_id: Option<ChannelId>,
    /// 対象の数、または並べ替えた数 (`MESSAGE_DELETE`, `MESSAGE_BULK_DELETE`,
    /// `MEMBER_DISCONNECT`, `MEMBER_MOVE`, `CHANNEL_POSITION_UPDATE`, `ROLE_POSITION_UPDATE`)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub count: Option<String>,
    /// 何日動きのないメンバーを外したか (`MEMBER_PRUNE`)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub delete_member_days: Option<String>,
    /// 上書きの対象のロールかメンバー (`CHANNEL_OVERWRITE_*`)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<GenericId>,
    /// 外したメンバーの数 (`MEMBER_PRUNE`)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub members_removed: Option<String>,
    /// 対象のメッセージ (`MESSAGE_PIN`, `MESSAGE_UNPIN`)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message_id: Option<MessageId>,
    /// 上書きの対象のロールの名前 (`type` が `"0"` のときだけ。`CHANNEL_OVERWRITE_*`)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub role_name: Option<String>,
    /// 上書きの対象の種類 (`"0"` はロール、`"1"` はメンバー。`CHANNEL_OVERWRITE_*`)。
    #[serde(rename = "type", skip_serializing_if = "Option::is_none")]
    pub kind: Option<String>,
    /// 操作した連携の種類 (`MEMBER_KICK`, `MEMBER_ROLE_UPDATE`)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub integration_type: Option<IntegrationType>,
    /// ボイスチャンネルの新しいステータス (`VOICE_CHANNEL_STATUS_CREATE`)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<String>,
    /// ここにない項目。
    #[serde(flatten)]
    pub other: BTreeMap<String, serde_json::Value>,
}

int_enum! {
    /// 監査ログの操作の種類。
    ///
    /// 値は公式の仕様 (`AuditLogActionTypes`) と公式ドキュメント (Audit Log Events) を
    /// 合わせたもの。
    pub enum AuditLogEvent: u16 {
        /// サーバーの設定を変えた。
        GuildUpdate = 1,
        ChannelCreate = 10,
        ChannelUpdate = 11,
        ChannelDelete = 12,
        /// チャンネルの権限の上書きを足した。
        ChannelOverwriteCreate = 13,
        ChannelOverwriteUpdate = 14,
        ChannelOverwriteDelete = 15,
        /// チャンネルを並べ替えた。
        ChannelPositionUpdate = 16,
        /// メンバーを追い出した。
        MemberKick = 20,
        /// 動きのないメンバーを一括で外した。
        MemberPrune = 21,
        MemberBanAdd = 22,
        MemberBanRemove = 23,
        MemberUpdate = 24,
        /// メンバーのロールを付け外しした。
        MemberRoleUpdate = 25,
        /// ボイスチャンネルを移した。
        MemberMove = 26,
        /// ボイスチャンネルから切断した。
        MemberDisconnect = 27,
        /// bot を入れた。
        BotAdd = 28,
        RoleCreate = 30,
        RoleUpdate = 31,
        RoleDelete = 32,
        /// ロールを並べ替えた。
        RolePositionUpdate = 33,
        InviteCreate = 40,
        InviteUpdate = 41,
        InviteDelete = 42,
        WebhookCreate = 50,
        WebhookUpdate = 51,
        WebhookDelete = 52,
        EmojiCreate = 60,
        EmojiUpdate = 61,
        EmojiDelete = 62,
        /// メッセージを 1 つ消した。
        MessageDelete = 72,
        /// メッセージをまとめて消した。
        MessageBulkDelete = 73,
        MessagePin = 74,
        MessageUnpin = 75,
        /// アプリを入れた。
        IntegrationCreate = 80,
        /// アプリを変えた (スコープなど)。
        IntegrationUpdate = 81,
        /// アプリを外した。
        IntegrationDelete = 82,
        /// ステージを始めた。
        StageInstanceCreate = 83,
        StageInstanceUpdate = 84,
        /// ステージを終えた。
        StageInstanceDelete = 85,
        StickerCreate = 90,
        StickerUpdate = 91,
        StickerDelete = 92,
        GuildScheduledEventCreate = 100,
        GuildScheduledEventUpdate = 101,
        /// イベントを取り消した。
        GuildScheduledEventDelete = 102,
        ThreadCreate = 110,
        ThreadUpdate = 111,
        ThreadDelete = 112,
        /// コマンドの権限を変えた。
        ApplicationCommandPermissionUpdate = 121,
        SoundboardSoundCreate = 130,
        SoundboardSoundUpdate = 131,
        SoundboardSoundDelete = 132,
        AutoModerationRuleCreate = 140,
        AutoModerationRuleUpdate = 141,
        AutoModerationRuleDelete = 142,
        /// 自動モデレーションがメッセージを止めた。
        AutoModerationBlockMessage = 143,
        /// 自動モデレーションがメッセージを報告した。
        AutoModerationFlagToChannel = 144,
        /// 自動モデレーションがメンバーをタイムアウトにした
        /// (仕様では `AUTO_MODERATION_USER_COMM_DISABLED`)。
        AutoModerationUserCommunicationDisabled = 145,
        /// 自動モデレーションがメンバーを隔離した。
        AutoModerationQuarantineUser = 146,
        /// 収益化の申請をした。
        CreatorMonetizationRequestCreated = 150,
        /// 収益化の規約に同意した。
        CreatorMonetizationTermsAccepted = 151,
        /// オンボーディングの質問を作った。
        OnboardingPromptCreate = 163,
        OnboardingPromptUpdate = 164,
        OnboardingPromptDelete = 165,
        /// オンボーディングを作った。
        OnboardingCreate = 166,
        OnboardingUpdate = 167,
        /// サーバーのホームに載せた (仕様にだけある)。
        GuildHomeFeatureItem = 171,
        /// サーバーのホームから外した (仕様にだけある)。
        GuildHomeRemoveItem = 172,
        /// 有害なリンクのあるメッセージを止めた (仕様にだけある)。
        HarmfulLinksBlockedMessage = 180,
        /// サーバーガイドを作った。
        HomeSettingsCreate = 190,
        /// サーバーガイドを変えた。
        HomeSettingsUpdate = 191,
        /// ボイスチャンネルのステータスを設定した。
        VoiceChannelStatusCreate = 192,
        /// ボイスチャンネルのステータスを消した。
        VoiceChannelStatusDelete = 193,
        /// 繰り返すイベントの例外を作った (仕様にだけある)。
        GuildScheduledEventExceptionCreate = 200,
        /// 仕様にだけある。
        GuildScheduledEventExceptionUpdate = 201,
        /// 仕様にだけある。
        GuildScheduledEventExceptionDelete = 202,
        /// サーバーのプロフィールを変えた (仕様にだけある)。
        GuildProfileUpdate = 211,
    }
}
