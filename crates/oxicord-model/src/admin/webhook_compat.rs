//! Bodies sent to a webhook in the same shape as Slack and GitHub
//! (`POST /webhooks/{id}/{token}/slack`, `POST /webhooks/{id}/{token}/github`).
//!
//! Fields come from the `OpenAPI` spec. They are all defined by the sender (the Slack and GitHub formats),
//! and Discord reads only the fields here.

use serde::{Deserialize, Serialize};

/// A body in the same shape as Slack. Slack's `channel`, `icon_emoji`, `mrkdwn`, and `mrkdwn_in` are not supported.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct SlackWebhook {
    /// The text (up to 2000 characters).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
    /// A name to use instead of the default name.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub username: Option<String>,
    /// The URL of an image to use instead of the default avatar.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub icon_url: Option<String>,
    /// Attachments (become embeds).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub attachments: Option<Vec<SlackAttachment>>,
}

/// A Slack attachment (becomes an embed).
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct SlackAttachment {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title_link: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
    /// The color (`#rrggbb`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub color: Option<String>,
    /// The time (Unix time in seconds).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ts: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pretext: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub footer: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub footer_icon: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub author_name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub author_link: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub author_icon: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub image_url: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub thumb_url: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fields: Option<Vec<SlackAttachmentField>>,
}

/// A field of a Slack attachment.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct SlackAttachmentField {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub value: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub inline: Option<bool>,
}

/// A body in the same shape as a GitHub webhook (some fields of the events GitHub sends).
///
/// The events Discord handles are `commit_comment`, `create`, `delete`, `fork`, `issue_comment`, `issues`,
/// `member`, `public`, `pull_request`, `pull_request_review`, `pull_request_review_comment`,
/// `push`, `release`, `watch`, `check_run`, `check_suite`, `discussion`, and `discussion_comment`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GithubWebhook {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub action: Option<String>,
    #[serde(rename = "ref", skip_serializing_if = "Option::is_none")]
    pub git_ref: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ref_type: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub comment: Option<GithubComment>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub issue: Option<GithubIssue>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pull_request: Option<GithubIssue>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub repository: Option<GithubRepository>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub forkee: Option<GithubRepository>,
    pub sender: GithubUser,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub member: Option<GithubUser>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub release: Option<GithubRelease>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub head_commit: Option<GithubCommit>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub commits: Option<Vec<GithubCommit>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub forced: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub compare: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub review: Option<GithubReview>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub check_run: Option<GithubCheckRun>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub check_suite: Option<GithubCheckSuite>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub discussion: Option<GithubDiscussion>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub answer: Option<GithubComment>,
}

/// A GitHub user.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GithubUser {
    pub id: u64,
    pub login: String,
    pub html_url: String,
    pub avatar_url: String,
}

/// A GitHub comment.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GithubComment {
    pub id: u64,
    pub html_url: String,
    pub user: GithubUser,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub commit_id: Option<String>,
    pub body: String,
}

/// A GitHub issue / pull request.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GithubIssue {
    pub id: u64,
    pub number: u64,
    pub html_url: String,
    pub user: GithubUser,
    pub title: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub body: Option<String>,
    /// Present for a pull request (its contents are not used).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pull_request: Option<serde_json::Value>,
}

/// A GitHub repository.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GithubRepository {
    pub id: u64,
    pub html_url: String,
    pub name: String,
    pub full_name: String,
}

/// A GitHub release.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GithubRelease {
    pub id: u64,
    pub tag_name: String,
    pub html_url: String,
    pub author: GithubUser,
}

/// A GitHub commit.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GithubCommit {
    pub id: String,
    pub url: String,
    pub message: String,
    pub author: GithubAuthor,
}

/// The author of a GitHub commit.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GithubAuthor {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub username: Option<String>,
    pub name: String,
}

/// A GitHub review.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GithubReview {
    pub user: GithubUser,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub body: Option<String>,
    pub html_url: String,
    pub state: String,
}

/// A GitHub check run.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GithubCheckRun {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub conclusion: Option<String>,
    pub name: String,
    pub html_url: String,
    pub check_suite: GithubCheckSuite,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub details_url: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub output: Option<GithubCheckRunOutput>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pull_requests: Option<Vec<GithubCheckPullRequest>>,
}

/// The output of a GitHub check.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct GithubCheckRunOutput {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub summary: Option<String>,
}

/// A GitHub check suite.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GithubCheckSuite {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub conclusion: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub head_branch: Option<String>,
    pub head_sha: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pull_requests: Option<Vec<GithubCheckPullRequest>>,
    pub app: GithubCheckApp,
}

/// A pull request that a GitHub check targets.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct GithubCheckPullRequest {
    pub number: u64,
}

/// The app that ran a GitHub check.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GithubCheckApp {
    pub name: String,
}

/// A GitHub discussion.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GithubDiscussion {
    pub title: String,
    pub number: u64,
    pub html_url: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub answer_html_url: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub body: Option<String>,
    pub user: GithubUser,
}
