//! メッセージを送る・編集するときの本文。

use serde::{Deserialize, Serialize};

use crate::{
    AttachmentId, Component, CreatePoll, Embed, MessageFlags, MessageId, MessageReference, Nonce,
    Nullable, RoleId, SharedClientTheme, StickerId, UserId,
};

/// メッセージを送る (`POST /channels/{id}/messages`)。
///
/// フォーラム・メディアチャンネルのスレッドの最初のメッセージ (`message_reference`, `nonce`,
/// `enforce_nonce`, `tts` は使えない) と、ロビーのメッセージにも使う。
///
/// `content`, `embeds`, `sticker_ids`, `components`, ファイル, `poll`, `shared_client_theme`
/// のどれかが要る (転送のときは `message_reference` だけでよい)。
/// `flags` に `IS_COMPONENTS_V2` を付けたら `components` だけにする。
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct CreateMessage {
    /// 本文 (2000 文字まで)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub content: Option<String>,
    /// 送ったことを確かめるための値。`MESSAGE_CREATE` に同じ値が入る。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub nonce: Option<Nonce>,
    /// `true` なら、少し前に同じ `nonce` で送ったメッセージがあれば、新しく作らずにそれを返す。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub enforce_nonce: Option<bool>,
    /// 読み上げのメッセージにするか。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tts: Option<bool>,
    /// 埋め込み (`rich` を 10 個まで。合わせて 6000 文字まで)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub embeds: Option<Vec<Embed>>,
    /// メンションで通知する相手。省くと、すべてのメンションで通知する。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub allowed_mentions: Option<AllowedMentions>,
    /// 返信・転送するときの元のメッセージ。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message_reference: Option<MessageReference>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub components: Option<Vec<Component>>,
    /// サーバーのスタンプ (3 個まで)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sticker_ids: Option<Vec<StickerId>>,
    /// 添付ファイルの情報 (`multipart/form-data` で送るファイルと合わせる)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub attachments: Option<Vec<AttachmentRequest>>,
    /// フラグ (`SUPPRESS_EMBEDS`, `SUPPRESS_NOTIFICATIONS`, `IS_VOICE_MESSAGE`,
    /// `IS_COMPONENTS_V2` だけ)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub flags: Option<MessageFlags>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub poll: Option<CreatePoll>,
    /// 共有するクライアントのテーマ。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub shared_client_theme: Option<SharedClientTheme>,
}

/// メッセージを編集する (`PATCH /channels/{id}/messages/{id}`)。
///
/// 送った人は `content`, `embeds`, `flags`, `components` を変えられる。ほかの人は
/// `MANAGE_MESSAGES` があれば `flags` だけ変えられる。
/// `flags` に `IS_COMPONENTS_V2` を付けるときは、`content` と `poll` を null に、
/// `embeds` と `sticker_ids` を空にする。
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct EditMessage {
    /// 本文 (2000 文字まで)。null で消す。
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub content: Nullable<String>,
    /// 埋め込み。空にすると消える。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub embeds: Option<Vec<Embed>>,
    /// フラグ (`SUPPRESS_EMBEDS` と `IS_COMPONENTS_V2` だけ)。前からあるフラグも含めて送る。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub flags: Option<MessageFlags>,
    /// メンションで通知する相手。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub allowed_mentions: Option<AllowedMentions>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub components: Option<Vec<Component>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sticker_ids: Option<Vec<StickerId>>,
    /// 残す添付ファイルと新しい添付ファイルのすべて (ここにないものは消える)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub attachments: Option<Vec<AttachmentRequest>>,
    /// 投票。`IS_COMPONENTS_V2` を付けるときに null を送る (仕様になく、公式ドキュメントだけにある)。
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub poll: Nullable<CreatePoll>,
}

/// メンションで通知する相手。
///
/// `parse` と `users` (または `roles`) に同じ種類を入れるとエラーになる。
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct AllowedMentions {
    /// 本文から読み取るメンションの種類。空にすると、どのメンションでも通知しない。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub parse: Option<Vec<AllowedMentionType>>,
    /// 通知するユーザー (100 人まで)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub users: Option<Vec<UserId>>,
    /// 通知するロール (100 個まで)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub roles: Option<Vec<RoleId>>,
    /// 返信のとき、返信先の人に通知するか (省くと `false`)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub replied_user: Option<bool>,
}

impl AllowedMentions {
    /// どのメンションでも通知しない。
    #[must_use]
    pub fn none() -> Self {
        Self {
            parse: Some(Vec::new()),
            ..Self::default()
        }
    }
}

str_enum! {
    /// 本文から読み取るメンションの種類。
    pub enum AllowedMentionType {
        /// ユーザーのメンション。
        Users = "users",
        /// ロールのメンション。
        Roles = "roles",
        /// @everyone と @here。
        Everyone = "everyone",
    }
}

/// 送る・残す添付ファイルの情報。
///
/// 新しいファイルは `id` を `files[n]` の `n` にする。編集で残すファイルは、その添付の ID にする。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AttachmentRequest {
    pub id: AttachmentId,
    /// ファイル名。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub filename: Option<String>,
    /// ファイルの題。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    /// 説明 (代替テキスト。1024 文字まで)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// 音声・動画の長さ (秒。ボイスメッセージでは要る)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub duration_secs: Option<f64>,
    /// 波形 (base64。ボイスメッセージでは要る)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub waveform: Option<String>,
    /// ネタバレ (ぼかす) にするか。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_spoiler: Option<bool>,
}

/// メッセージをまとめて消す (`POST /channels/{id}/messages/bulk-delete`)。
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct BulkDeleteMessageIds {
    /// 消すメッセージ (2-100 個。14 日より古いものは消せない)。
    pub messages: Vec<MessageId>,
}
