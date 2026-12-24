//! 投票。

use serde::{Deserialize, Serialize};

use crate::{PartialEmoji, Timestamp, User};

/// 投票。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Poll {
    /// 問い (`text` だけ使える)。
    pub question: PollMedia,
    pub answers: Vec<PollAnswer>,
    /// 終わる時刻 (いまはどの投票にもある)。
    pub expiry: Option<Timestamp>,
    /// いくつも選べるか。
    pub allow_multiselect: bool,
    pub layout_type: PollLayoutType,
    /// 結果。省かれたら「分からない」(票がないのではない)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub results: Option<PollResults>,
}

/// 投票を作る (メッセージを送るときの `poll`)。
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct CreatePoll {
    /// 問い (`text` だけ使える。300 文字まで)。
    pub question: PollMedia,
    /// 答え (10 個まで)。
    pub answers: Vec<PollAnswer>,
    /// 開いておく時間 (時間。32 日まで。省くと 24)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub duration: Option<u32>,
    /// いくつも選べるか (省くと `false`)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub allow_multiselect: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub layout_type: Option<PollLayoutType>,
}

int_enum! {
    /// 投票の見た目。
    pub enum PollLayoutType: u8 {
        Default = 1,
    }
}

/// 問いや答えの中身。
///
/// 答えの絵文字を送るときは、カスタム絵文字なら `id`、Unicode の絵文字なら `name` だけでよい。
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct PollMedia {
    /// 文 (問いは 300 文字まで、答えは 55 文字まで)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub emoji: Option<PartialEmoji>,
}

/// 投票の答え。
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct PollAnswer {
    /// 答えの番号 (受け取るときだけ。いまは 1 から順に振られる)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub answer_id: Option<u32>,
    pub poll_media: PollMedia,
}

/// 投票の結果。
///
/// 投票の途中では正確とは限らない。終わったあと、正確に数え終えると `is_finalized` が `true` になる。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PollResults {
    /// 正確に数え終えたか。
    pub is_finalized: bool,
    /// 答えごとの票の数 (票のない答えは入らない)。
    pub answer_counts: Vec<PollAnswerCount>,
}

/// 1 つの答えの票の数。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PollAnswerCount {
    /// 答えの番号 (`answer_id`)。
    pub id: u32,
    pub count: u32,
    /// 自分がこの答えに入れたか。
    pub me_voted: bool,
}

/// 答えに入れた人 (`GET /channels/{id}/polls/{message_id}/answers/{answer_id}`)。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PollAnswerVoters {
    pub users: Vec<User>,
}
