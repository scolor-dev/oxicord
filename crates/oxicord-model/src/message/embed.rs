//! 埋め込み。

use serde::{Deserialize, Serialize};

use crate::{Component, Timestamp};

/// 埋め込み。受け取るものと送るもの (`rich` だけ) の両方。
///
/// 送るときは `type`, `provider`, `video` と、画像の `height`, `width`, `proxy_url` は
/// 決められない (送っても無視される)。
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct Embed {
    /// 種類。送るときはいつも `rich` になる。
    #[serde(rename = "type", skip_serializing_if = "Option::is_none")]
    pub kind: Option<EmbedType>,
    /// 題 (256 文字まで)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    /// 説明 (4096 文字まで)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
    /// 内容の時刻。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub timestamp: Option<Timestamp>,
    /// 色 (0xRRGGBB)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub color: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub footer: Option<EmbedFooter>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub image: Option<EmbedMedia>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub thumbnail: Option<EmbedMedia>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub video: Option<EmbedMedia>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub audio: Option<EmbedAudio>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub provider: Option<EmbedProvider>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub author: Option<EmbedAuthor>,
    /// 項目 (25 個まで)。
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub fields: Vec<EmbedField>,
    /// 部品で作った埋め込み (`components` の種類のときだけ。中身は `Container`)。
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub components: Vec<Component>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub flags: Option<EmbedFlags>,
}

str_enum! {
    /// 埋め込みの種類。
    ///
    /// 値は公式ドキュメント (developers/resources/message.mdx の Embed Types) から。
    pub enum EmbedType {
        /// 項目から作るふつうの埋め込み (送るものはいつもこれ)。
        Rich = "rich",
        /// 画像。
        Image = "image",
        /// 動画。
        Video = "video",
        /// 音声 (その場で再生できる)。
        Audio = "audio",
        /// 動画として出す GIF。
        Gifv = "gifv",
        /// 記事。
        Article = "article",
        /// リンク。
        Link = "link",
        /// 投票の結果 (項目に結果が入る)。
        PollResult = "poll_result",
        /// 部品で作ったリンクのプレビュー。
        Components = "components",
    }
}

flags! {
    /// 埋め込みのフラグ。
    ///
    /// ビットは公式ドキュメント (developers/resources/message.mdx の Embed Flags) から。
    pub struct EmbedFlags: u64 {
        /// Discord の検査で露骨な内容とされた。
        const CONTAINS_EXPLICIT_CONTENT = 1 << 4;
        /// アクティビティのカードへの返信の代わりの埋め込み。
        const IS_CONTENT_INVENTORY_ENTRY = 1 << 5;
        /// Discord の検査で残虐な内容とされた。
        const CONTAINS_GORE_CONTENT = 1 << 6;
        /// Discord の検査で自傷の内容とされた。
        const CONTAINS_SELF_HARM_CONTENT = 1 << 7;
    }
}

/// 埋め込みの画像・サムネイル・動画。
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct EmbedMedia {
    /// 元の URL (http(s) か `attachment://ファイル名`)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
    /// Discord を通した URL。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub proxy_url: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub height: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub width: Option<u32>,
    /// メディアタイプ。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub content_type: Option<String>,
    /// 仮の絵 (thumbhash)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub placeholder: Option<String>,
    /// `placeholder` の版。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub placeholder_version: Option<u32>,
    /// 説明 (代替テキスト)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub flags: Option<EmbedMediaFlags>,
    /// 動く画像か (送るときだけ。公式ドキュメントにない)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_animated: Option<bool>,
}

flags! {
    /// 埋め込みの画像・動画のフラグ。
    ///
    /// ビットは公式ドキュメント (developers/resources/message.mdx の Embed Media Flags) から。
    pub struct EmbedMediaFlags: u64 {
        /// 動く画像。
        const IS_ANIMATED = 1 << 5;
    }
}

/// 埋め込みの音声。
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct EmbedAudio {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
    /// Discord を通した URL。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub proxy_url: Option<String>,
    /// メディアタイプ。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub content_type: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
}

/// 埋め込みの提供元。
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct EmbedProvider {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
}

/// 埋め込みの作者。
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct EmbedAuthor {
    /// 名前 (256 文字まで)。
    #[serde(default)]
    pub name: String,
    /// http(s) だけ。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
    /// アイコンの URL (http(s) か `attachment://ファイル名`)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub icon_url: Option<String>,
    /// Discord を通したアイコンの URL。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub proxy_icon_url: Option<String>,
}

/// 埋め込みのフッター。
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct EmbedFooter {
    /// 文 (2048 文字まで)。
    #[serde(default)]
    pub text: String,
    /// アイコンの URL (http(s) か `attachment://ファイル名`)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub icon_url: Option<String>,
    /// Discord を通したアイコンの URL。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub proxy_icon_url: Option<String>,
}

/// 埋め込みの項目。
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct EmbedField {
    /// 名前 (256 文字まで)。
    pub name: String,
    /// 値 (1024 文字まで)。
    pub value: String,
    /// 横に並べるか。
    #[serde(default)]
    pub inline: bool,
}
