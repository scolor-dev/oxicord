//! 添付ファイル。

use serde::{Deserialize, Serialize};

use crate::{Application, AttachmentId, Timestamp, User};

/// 添付ファイル。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Attachment {
    pub id: AttachmentId,
    /// ファイル名。
    pub filename: String,
    /// ファイルの題。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    /// 説明 (代替テキスト。1024 文字まで)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// メディアタイプ (`image/png` など)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub content_type: Option<String>,
    /// 大きさ (バイト)。
    pub size: u64,
    pub url: String,
    /// Discord を通した URL (画像・動画・音声だけ使える)。
    pub proxy_url: String,
    /// 画像・動画の高さ。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub height: Option<u32>,
    /// 画像・動画の幅。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub width: Option<u32>,
    /// 画像・動画の仮の絵 (thumbhash)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub placeholder: Option<String>,
    /// `placeholder` の版。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub placeholder_version: Option<u32>,
    /// しばらくすると消える添付か (メッセージにあるものは、メッセージがある間は消えない)。
    #[serde(default, skip_serializing_if = "crate::serde_helpers::is_false")]
    pub ephemeral: bool,
    /// 音声・動画の長さ (秒)。ボイスメッセージで使う。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub duration_secs: Option<f64>,
    /// 波形 (1 点 1 バイトを base64 にしたもの)。ボイスメッセージで使う。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub waveform: Option<String>,
    #[serde(default)]
    pub flags: AttachmentFlags,
    /// クリップのとき、配信にいたユーザー。
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub clip_participants: Vec<User>,
    /// クリップのとき、作った時刻。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub clip_created_at: Option<Timestamp>,
    /// クリップのとき、配信していたアプリケーション (分かれば)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub application: Option<Application>,
}

flags! {
    /// 添付ファイルのフラグ。
    ///
    /// ビットは公式ドキュメント (developers/resources/message.mdx の Attachment Flags) から。
    pub struct AttachmentFlags: u64 {
        /// 配信のクリップ。
        const IS_CLIP = 1 << 0;
        /// メディアチャンネルのスレッドのサムネイル (一覧に出て、メッセージには出ない)。
        const IS_THUMBNAIL = 1 << 1;
        /// モバイルのリミックスで編集した (廃止)。
        const IS_REMIX = 1 << 2;
        /// ネタバレ (クリックするまでぼかす)。
        const IS_SPOILER = 1 << 3;
        /// Discord の検査で露骨な内容とされた。
        const CONTAINS_EXPLICIT_CONTENT = 1 << 4;
        /// 動く画像。
        const IS_ANIMATED = 1 << 5;
        /// Discord の検査で残虐な内容とされた。
        const CONTAINS_GORE_CONTENT = 1 << 6;
        /// Discord の検査で自傷の内容とされた。
        const CONTAINS_SELF_HARM_CONTENT = 1 << 7;
    }
}

/// アクティビティ用に上げたファイル (`POST /applications/{id}/attachment`)。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ActivitiesAttachment {
    pub attachment: Attachment,
}
