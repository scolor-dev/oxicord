//! サーバーの連携 (developers/resources/guild.mdx の Integration)。

use serde::{Deserialize, Serialize};

use crate::{
    Application, ApplicationId, GuildId, IntegrationAccount, IntegrationId, IntegrationType,
    OAuth2Scope, RoleId, Timestamp, User,
};

/// サーバーの連携 (`GET /guilds/{id}/integrations`、監査ログの `integrations`)。
///
/// 仕様は種類 (Discord のアプリ・外部のサービス・サーバーのサブスクリプション) ごとと、
/// 監査ログの一部の項目だけのものに型を分けているが、1 つの型にまとめた。
/// 種類によって入らない項目は `None` になる。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Integration {
    pub id: IntegrationId,
    #[serde(rename = "type")]
    pub kind: IntegrationType,
    pub name: Option<String>,
    /// 連携のアカウント。
    pub account: IntegrationAccount,
    /// 有効か (監査ログのものにはない)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub enabled: Option<bool>,
    /// 連携したアプリ (Discord のアプリのとき)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub application: Option<Application>,
    /// 連携したアプリ (監査ログの、Discord のアプリのとき)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub application_id: Option<ApplicationId>,
    /// アプリに認可したスコープ (Discord のアプリのとき)。
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub scopes: Vec<OAuth2Scope>,
    /// 連携した人 (古い連携にはないことがある)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub user: Option<User>,
    /// 同期しているか (外部のサービスのとき)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub syncing: Option<bool>,
    /// 購読者に付けるロール (外部のサービスのとき)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub role_id: Option<RoleId>,
    /// 絵文字を同期するか (Twitch のとき)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub enable_emoticons: Option<bool>,
    /// 購読が切れた人をどうするか (外部のサービスのとき)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub expire_behavior: Option<IntegrationExpireBehavior>,
    /// 購読が切れてから処置までの猶予 (外部のサービスのとき)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub expire_grace_period: Option<IntegrationExpireGracePeriod>,
    /// 最後に同期した時刻 (外部のサービスのとき)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub synced_at: Option<Timestamp>,
    /// 購読者の数 (外部のサービスのとき)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subscriber_count: Option<u32>,
    /// 取り消されたか (外部のサービスのとき)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub revoked: Option<bool>,
    /// サーバー (Gateway の `INTEGRATION_CREATE` / `INTEGRATION_UPDATE` だけ。
    /// 公式ドキュメントにだけある)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub guild_id: Option<GuildId>,
}

int_enum! {
    /// 購読が切れた人をどうするか。
    pub enum IntegrationExpireBehavior: u8 {
        /// ロールを外す。
        RemoveRole = 0,
        /// 追い出す。
        Kick = 1,
    }
}

int_enum! {
    /// 購読が切れてから処置までの猶予 (日)。
    pub enum IntegrationExpireGracePeriod: u8 {
        OneDay = 1,
        ThreeDays = 3,
        SevenDays = 7,
        FourteenDays = 14,
        ThirtyDays = 30,
    }
}
