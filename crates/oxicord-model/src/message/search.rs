//! メッセージとスレッドの検索・一覧。

use serde::{Deserialize, Serialize};

use crate::{Channel, ForumTagId, Message, ThreadMember};

/// サーバーのメッセージの検索の結果 (`GET /guilds/{id}/messages/search`)。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MessageSearchResults {
    /// 合ったメッセージ。昔は前後のメッセージも入れていたので入れ子になっている
    /// (いまは内側に 1 つずつ)。
    pub messages: Vec<Vec<Message>>,
    /// サーバーの古いメッセージの索引を作っている途中か。
    pub doing_deep_historical_index: bool,
    /// 条件に合うメッセージの総数 (メッセージが増減している間は正確でない)。
    pub total_results: u32,
    /// 合ったメッセージがあるスレッド。
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub threads: Vec<Channel>,
    /// `threads` のうち自分が参加しているもの。
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub members: Vec<ThreadMember>,
    /// いまの索引作りで索引に入れたメッセージの数。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub documents_indexed: Option<u32>,
}

/// 検索の索引がまだできていない (202 の本文)。`retry_after` 秒たってからやり直す
/// (0 なら少し待つ)。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SearchIndexNotReady {
    pub message: String,
    /// エラーコード (110000)。
    pub code: u32,
    /// 索引に入れたメッセージの数。
    pub documents_indexed: u32,
    /// 待つ秒数。
    pub retry_after: u32,
}

/// 検索の応答。索引ができていれば結果 (200)、まだなら [`SearchIndexNotReady`] (202)。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
#[non_exhaustive]
pub enum SearchResult<T> {
    Done(T),
    IndexNotReady(SearchIndexNotReady),
}

/// スレッドの検索で絞り込むタグ (`tag`)。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(untagged)]
#[non_exhaustive]
pub enum ThreadSearchTags {
    /// タグの ID (20 個まで。`?tag=1&tag=2` で送る)。
    Ids(Vec<ForumTagId>),
    /// 文字列のまま送る (仕様にある形。中身の決まりは公開されていない)。
    Raw(String),
}

/// スレッドの一覧 (アーカイブされたスレッドの一覧と、スレッドの検索の結果)。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ThreadList {
    pub threads: Vec<Channel>,
    /// `threads` のうち自分が参加しているもの。
    pub members: Vec<ThreadMember>,
    /// まだ続きがあるか。
    #[serde(default)]
    pub has_more: bool,
    /// スレッドの最初のメッセージ。
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub first_messages: Vec<Message>,
    /// 条件に合うスレッドの総数 (検索の結果だけ)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub total_results: Option<u32>,
}

str_enum! {
    /// メッセージの検索で絞り込む、送った人の種類。`No` で始まるものは、それを除く。
    pub enum AuthorType {
        /// ユーザーのアカウント。
        User = "user",
        /// bot のアカウント。
        Bot = "bot",
        /// Webhook。
        Webhook = "webhook",
        NoUser = "-user",
        NoBot = "-bot",
        NoWebhook = "-webhook",
    }
}

str_enum! {
    /// メッセージの検索で絞り込む、メッセージにあるもの。`No` で始まるものは、それがないもの。
    pub enum SearchHas {
        /// リンク。
        Link = "link",
        /// 埋め込み。
        Embed = "embed",
        /// 添付ファイル。
        File = "file",
        /// 画像。
        Image = "image",
        /// 動画。
        Video = "video",
        /// 音声の添付。
        Sound = "sound",
        /// スタンプ。
        Sticker = "sticker",
        /// 投票。
        Poll = "poll",
        /// 転送したメッセージ。
        Snapshot = "snapshot",
        NoLink = "-link",
        NoEmbed = "-embed",
        NoFile = "-file",
        NoImage = "-image",
        NoVideo = "-video",
        NoSound = "-sound",
        NoSticker = "-sticker",
        NoPoll = "-poll",
        NoSnapshot = "-snapshot",
    }
}

str_enum! {
    /// メッセージの検索で絞り込む埋め込みの種類 (埋め込みの種類とは 1 対 1 でない)。
    pub enum SearchEmbedType {
        Image = "image",
        Video = "video",
        /// GIF (`gifv` の埋め込み)。
        Gif = "gif",
        Sound = "sound",
        Article = "article",
    }
}
