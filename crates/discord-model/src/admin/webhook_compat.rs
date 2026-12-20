//! Slack・GitHub と同じ形で Webhook に送る本文
//! (`POST /webhooks/{id}/{token}/slack`, `POST /webhooks/{id}/{token}/github`)。
//!
//! 項目は公式の仕様から。どれも送る側 (Slack・GitHub の形) が決めるもので、
//! Discord が読むのはここにある項目だけ。

use serde::{Deserialize, Serialize};

/// Slack と同じ形の本文。Slack の `channel`, `icon_emoji`, `mrkdwn`, `mrkdwn_in` は使えない。
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct SlackWebhook {
    /// 本文 (2000 文字まで)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
    /// 既定の名前の代わりに使う名前。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub username: Option<String>,
    /// 既定のアバターの代わりに使う画像の URL。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub icon_url: Option<String>,
    /// 添付 (埋め込みになる)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub attachments: Option<Vec<SlackAttachment>>,
}

/// Slack の添付 (埋め込みになる)。
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct SlackAttachment {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title_link: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
    /// 色 (`#rrggbb`)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub color: Option<String>,
    /// 時刻 (Unix 時刻の秒)。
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

/// Slack の添付の欄。
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct SlackAttachmentField {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub value: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub inline: Option<bool>,
}

/// GitHub の Webhook と同じ形の本文 (GitHub が送るイベントの一部の項目)。
///
/// Discord が扱うイベントは `commit_comment`, `create`, `delete`, `fork`, `issue_comment`, `issues`,
/// `member`, `public`, `pull_request`, `pull_request_review`, `pull_request_review_comment`,
/// `push`, `release`, `watch`, `check_run`, `check_suite`, `discussion`, `discussion_comment`。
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

/// GitHub のユーザー。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GithubUser {
    pub id: u64,
    pub login: String,
    pub html_url: String,
    pub avatar_url: String,
}

/// GitHub のコメント。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GithubComment {
    pub id: u64,
    pub html_url: String,
    pub user: GithubUser,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub commit_id: Option<String>,
    pub body: String,
}

/// GitHub の issue / pull request。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GithubIssue {
    pub id: u64,
    pub number: u64,
    pub html_url: String,
    pub user: GithubUser,
    pub title: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub body: Option<String>,
    /// pull request なら入る (中身は使わない)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pull_request: Option<serde_json::Value>,
}

/// GitHub のリポジトリ。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GithubRepository {
    pub id: u64,
    pub html_url: String,
    pub name: String,
    pub full_name: String,
}

/// GitHub のリリース。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GithubRelease {
    pub id: u64,
    pub tag_name: String,
    pub html_url: String,
    pub author: GithubUser,
}

/// GitHub のコミット。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GithubCommit {
    pub id: String,
    pub url: String,
    pub message: String,
    pub author: GithubAuthor,
}

/// GitHub のコミットの作者。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GithubAuthor {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub username: Option<String>,
    pub name: String,
}

/// GitHub のレビュー。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GithubReview {
    pub user: GithubUser,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub body: Option<String>,
    pub html_url: String,
    pub state: String,
}

/// GitHub のチェックの実行。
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

/// GitHub のチェックの結果。
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct GithubCheckRunOutput {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub summary: Option<String>,
}

/// GitHub のチェックのまとまり。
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

/// GitHub のチェックの対象の pull request。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct GithubCheckPullRequest {
    pub number: u64,
}

/// GitHub のチェックをしたアプリ。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GithubCheckApp {
    pub name: String,
}

/// GitHub のディスカッション。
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
