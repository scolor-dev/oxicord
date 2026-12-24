//! リアクション。

use serde::{Deserialize, Serialize};

use crate::PartialEmoji;

/// メッセージに付いたリアクション (絵文字ごと)。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Reaction {
    /// 付けられた数 (スーパーリアクションを含む)。
    pub count: u32,
    /// ふつうのリアクションとスーパーリアクションの内訳。
    pub count_details: ReactionCountDetails,
    /// 自分が付けたか。
    pub me: bool,
    /// 自分がスーパーリアクションで付けたか。
    pub me_burst: bool,
    pub emoji: PartialEmoji,
    /// スーパーリアクションの色 (16 進)。
    #[serde(default)]
    pub burst_colors: Vec<String>,
}

/// リアクションの数の内訳。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct ReactionCountDetails {
    /// スーパーリアクションの数。
    pub burst: u32,
    /// ふつうのリアクションの数。
    pub normal: u32,
}

int_enum! {
    /// リアクションの種類 (リアクションした人の一覧を取るときなど)。
    pub enum ReactionType: u8 {
        /// ふつうのリアクション。
        Normal = 0,
        /// スーパーリアクション。
        Burst = 1,
    }
}
