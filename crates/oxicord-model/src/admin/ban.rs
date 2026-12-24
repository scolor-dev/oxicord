//! BAN・メンバーの一括削除・招待や DM を止める操作 (developers/resources/guild.mdx)。

use serde::{Deserialize, Serialize};

use crate::{Nullable, RoleId, Timestamp, User, UserId};

/// BAN (`GET /guilds/{id}/bans`)。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Ban {
    /// BAN された人。
    pub user: User,
    /// 理由。
    pub reason: Option<String>,
}

/// BAN する (`PUT /guilds/{id}/bans/{user_id}`)。
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct CreateBan {
    /// 何秒前までのメッセージを消すか (0-604800。省くと 0)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub delete_message_seconds: Option<u32>,
    /// 何日前までのメッセージを消すか (0-7。非推奨。`delete_message_seconds` を使う)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub delete_message_days: Option<u8>,
}

/// まとめて BAN する (`POST /guilds/{id}/bulk-ban`)。
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct BulkBan {
    /// BAN する人 (200 人まで)。
    pub user_ids: Vec<UserId>,
    /// 何秒前までのメッセージを消すか (0-604800。省くと 0)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub delete_message_seconds: Option<u32>,
}

/// まとめて BAN した結果。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BulkBanResult {
    /// BAN できた人。
    pub banned_users: Vec<UserId>,
    /// BAN できなかった人 (もう BAN されていた人も)。
    pub failed_users: Vec<UserId>,
}

/// メンバーの一括削除の数 (`GET` / `POST /guilds/{id}/prune`)。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct PruneCount {
    /// 外す (外した) 人数。`compute_prune_count` を `false` にしたときは null。
    pub pruned: Option<u32>,
}

/// 動きのないメンバーを一括で外す (`POST /guilds/{id}/prune`)。
///
/// 数えるだけのとき (`GET`) は、同じ項目をクエリに入れる。
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct BeginPrune {
    /// 何日動きのない人を外すか (1-30。省くと 7)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub days: Option<u8>,
    /// 外した人数を返すか (省くと `true`。大きなサーバーでは `false` を勧める)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub compute_prune_count: Option<bool>,
    /// 外す対象に含めるロール (100 個まで。省くとロールのある人は外さない)。
    /// 仕様ではカンマ区切りの文字列も取る。
    #[serde(
        default,
        with = "crate::serde_helpers::id_list",
        skip_serializing_if = "Option::is_none"
    )]
    pub include_roles: Option<Vec<RoleId>>,
    /// 理由 (非推奨。`X-Audit-Log-Reason` を使う。公式ドキュメントにだけある)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
}

/// 招待や DM を止める (`PUT /guilds/{id}/incident-actions`)。応答は [`IncidentsData`](crate::IncidentsData)。
///
/// どちらも 24 時間先までにできる。null を送るとその操作を解く。
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct UpdateIncidentActions {
    /// 招待を再び使えるようにする時刻。
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub invites_disabled_until: Nullable<Timestamp>,
    /// DM を再び使えるようにする時刻。
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub dms_disabled_until: Nullable<Timestamp>,
}
