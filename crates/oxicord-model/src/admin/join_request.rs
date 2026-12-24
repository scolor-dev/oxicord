//! Requests to join a server and the questions answered before joining (membership screening).
//!
//! Not in the official docs (only in the spec).

use serde::{Deserialize, Serialize};

use crate::{GuildId, JoinRequestId, Timestamp, User, UserId};

/// A join request (an element of `GET /guilds/{id}/requests`, and `PATCH /guilds/{id}/requests/{id}`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct JoinRequest {
    pub id: JoinRequestId,
    pub created_at: Timestamp,
    /// When it was reviewed.
    pub reviewed_at: Option<Timestamp>,
    pub application_status: Option<JoinRequestStatus>,
    /// The reason for rejection.
    pub rejection_reason: Option<String>,
    pub guild_id: GuildId,
    /// The user who made the request.
    pub user_id: UserId,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub user: Option<User>,
    /// The answers to the questions.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub form_responses: Option<Vec<VerificationFormField>>,
    /// The user who reviewed it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub actioned_by_user: Option<User>,
}

/// A list of join requests (`GET /guilds/{id}/requests`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct JoinRequests {
    /// The total count.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub total: Option<u32>,
    #[serde(default)]
    pub guild_join_requests: Vec<JoinRequest>,
}

/// Approves or rejects a join request (`PATCH /guilds/{id}/requests/{id}`; a type without a name in the spec).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ActionJoinRequest {
    /// `APPROVED` or `REJECTED`.
    pub action: JoinRequestStatus,
    /// The reason for rejection (only for `REJECTED`; up to 160 characters).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rejection_reason: Option<String>,
}

str_enum! {
    /// The status of a join request.
    pub enum JoinRequestStatus {
        /// Started.
        Started = "STARTED",
        /// Submitted (awaiting review).
        Submitted = "SUBMITTED",
        /// Rejected.
        Rejected = "REJECTED",
        /// Approved.
        Approved = "APPROVED",
    }
}

/// A question answered before joining, and its answer.
///
/// The spec has separate types per question type (terms, short text, paragraph, multiple choice), but they are combined into one type.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct VerificationFormField {
    pub field_type: VerificationFormFieldType,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// Whether an answer is required.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub required: Option<bool>,
    /// Each item of the terms (`TERMS`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub values: Option<Vec<String>>,
    /// The options (`MULTIPLE_CHOICE`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub choices: Option<Vec<String>>,
    /// The placeholder of the input field (`TEXT_INPUT`, `PARAGRAPH`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub placeholder: Option<String>,
    /// The answer.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub response: Option<VerificationFormResponse>,
}

/// An answer to a question (the shape depends on the question type).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(untagged)]
#[non_exhaustive]
pub enum VerificationFormResponse {
    /// Whether the terms were accepted (`TERMS`).
    Agreed(bool),
    /// The index of the selected option (`MULTIPLE_CHOICE`).
    Choice(u32),
    /// The text written (`TEXT_INPUT`, `PARAGRAPH`).
    Text(String),
}

str_enum! {
    /// The type of a question answered before joining.
    pub enum VerificationFormFieldType {
        /// Accepting the terms.
        Terms = "TERMS",
        /// Short text.
        TextInput = "TEXT_INPUT",
        /// Long text.
        Paragraph = "PARAGRAPH",
        /// Multiple choice.
        MultipleChoice = "MULTIPLE_CHOICE",
    }
}
