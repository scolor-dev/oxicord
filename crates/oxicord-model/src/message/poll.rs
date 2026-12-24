//! Polls.

use serde::{Deserialize, Serialize};

use crate::{PartialEmoji, Timestamp, User};

/// A poll.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Poll {
    /// The question (only `text` can be used).
    pub question: PollMedia,
    pub answers: Vec<PollAnswer>,
    /// When it ends (currently present on every poll).
    pub expiry: Option<Timestamp>,
    /// Whether multiple answers can be selected.
    pub allow_multiselect: bool,
    pub layout_type: PollLayoutType,
    /// The results. If omitted, they are "unknown" (not "no votes").
    #[serde(skip_serializing_if = "Option::is_none")]
    pub results: Option<PollResults>,
}

/// Creates a poll (the `poll` when sending a message).
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct CreatePoll {
    /// The question (only `text` can be used; up to 300 characters).
    pub question: PollMedia,
    /// The answers (up to 10).
    pub answers: Vec<PollAnswer>,
    /// How long it stays open (in hours; up to 32 days; 24 if omitted).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub duration: Option<u32>,
    /// Whether multiple answers can be selected (`false` if omitted).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub allow_multiselect: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub layout_type: Option<PollLayoutType>,
}

int_enum! {
    /// The poll layout.
    pub enum PollLayoutType: u8 {
        Default = 1,
    }
}

/// The contents of a question or answer.
///
/// When sending an answer emoji, only `id` is needed for a custom emoji, or `name` for a Unicode emoji.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct PollMedia {
    /// The text (up to 300 characters for a question, 55 for an answer).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub emoji: Option<PartialEmoji>,
}

/// A poll answer.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct PollAnswer {
    /// The answer ID (only when receiving; currently numbered sequentially from 1).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub answer_id: Option<u32>,
    pub poll_media: PollMedia,
}

/// Poll results.
///
/// Not necessarily accurate while the poll is ongoing. After it ends and the exact count is done, `is_finalized` becomes `true`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PollResults {
    /// Whether the exact count is done.
    pub is_finalized: bool,
    /// Vote counts per answer (answers without votes are not included).
    pub answer_counts: Vec<PollAnswerCount>,
}

/// The vote count of one answer.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PollAnswerCount {
    /// The answer ID (`answer_id`).
    pub id: u32,
    pub count: u32,
    /// Whether you voted for this answer.
    pub me_voted: bool,
}

/// The voters for an answer (`GET /channels/{id}/polls/{message_id}/answers/{answer_id}`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PollAnswerVoters {
    pub users: Vec<User>,
}
