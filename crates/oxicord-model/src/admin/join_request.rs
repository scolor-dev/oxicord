//! サーバーへの参加申請と、参加の前に答える質問 (メンバーシップスクリーニング)。
//!
//! 公式ドキュメントには載っていない (仕様にだけある)。

use serde::{Deserialize, Serialize};

use crate::{GuildId, JoinRequestId, Timestamp, User, UserId};

/// 参加申請 (`GET /guilds/{id}/requests` の要素、`PATCH /guilds/{id}/requests/{id}`)。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct JoinRequest {
    pub id: JoinRequestId,
    pub created_at: Timestamp,
    /// 審査した時刻。
    pub reviewed_at: Option<Timestamp>,
    pub application_status: Option<JoinRequestStatus>,
    /// 断った理由。
    pub rejection_reason: Option<String>,
    pub guild_id: GuildId,
    /// 申請した人。
    pub user_id: UserId,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub user: Option<User>,
    /// 質問への答え。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub form_responses: Option<Vec<VerificationFormField>>,
    /// 審査した人。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub actioned_by_user: Option<User>,
}

/// 参加申請の一覧 (`GET /guilds/{id}/requests`)。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct JoinRequests {
    /// 全体の数。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub total: Option<u32>,
    #[serde(default)]
    pub guild_join_requests: Vec<JoinRequest>,
}

/// 参加申請を認める・断る (`PATCH /guilds/{id}/requests/{id}`。仕様に名前のない型)。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ActionJoinRequest {
    /// `APPROVED` か `REJECTED`。
    pub action: JoinRequestStatus,
    /// 断る理由 (`REJECTED` のときだけ。160 文字まで)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rejection_reason: Option<String>,
}

str_enum! {
    /// 参加申請の状態。
    pub enum JoinRequestStatus {
        /// 書き始めた。
        Started = "STARTED",
        /// 出した (審査待ち)。
        Submitted = "SUBMITTED",
        /// 断られた。
        Rejected = "REJECTED",
        /// 認められた。
        Approved = "APPROVED",
    }
}

/// 参加の前に答える質問 1 つと、その答え。
///
/// 仕様は質問の種類 (規約・短い文・長い文・選択) ごとに型を分けているが、1 つの型にまとめた。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct VerificationFormField {
    pub field_type: VerificationFormFieldType,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// 答えが要るか。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub required: Option<bool>,
    /// 規約の各項目 (`TERMS`)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub values: Option<Vec<String>>,
    /// 選択肢 (`MULTIPLE_CHOICE`)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub choices: Option<Vec<String>>,
    /// 入力欄の見本 (`TEXT_INPUT`, `PARAGRAPH`)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub placeholder: Option<String>,
    /// 答え。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub response: Option<VerificationFormResponse>,
}

/// 質問への答え (形は質問の種類で決まる)。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(untagged)]
#[non_exhaustive]
pub enum VerificationFormResponse {
    /// 規約に同意したか (`TERMS`)。
    Agreed(bool),
    /// 選んだ選択肢の位置 (`MULTIPLE_CHOICE`)。
    Choice(u32),
    /// 書いた文 (`TEXT_INPUT`, `PARAGRAPH`)。
    Text(String),
}

str_enum! {
    /// 参加の前に答える質問の種類。
    pub enum VerificationFormFieldType {
        /// 規約への同意。
        Terms = "TERMS",
        /// 短い文。
        TextInput = "TEXT_INPUT",
        /// 長い文。
        Paragraph = "PARAGRAPH",
        /// 選択。
        MultipleChoice = "MULTIPLE_CHOICE",
    }
}
