//! Webhook (developers/resources/webhook.mdx)。
//!
//! Webhook のトークン (と、トークンを含む URL) は、持っていれば誰でもメッセージを送れる。
//! ログに出さないよう、Debug は伏せ字にする。

use std::fmt;

use serde::{Deserialize, Serialize};

use crate::{
    ApplicationId, ChannelId, CreateMessage, ForumTagId, GuildId, InteractionToken, Nullable, User,
    WebhookId,
};

/// Webhook。
///
/// `GET /webhooks/{id}` など、監査ログの `webhooks`、`OAuth2` のトークンの応答
/// (`webhook.incoming` のスコープのとき) で届く。仕様は種類 (受信・チャンネルのフォロー・
/// アプリ) ごとに型を分けているが、1 つの型にまとめた。種類によって入らない項目は `None` になる。
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Webhook {
    pub id: WebhookId,
    #[serde(rename = "type")]
    pub kind: WebhookType,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub guild_id: Option<GuildId>,
    pub channel_id: Option<ChannelId>,
    /// 作った人 (トークンで取ったときはない)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub user: Option<User>,
    /// 既定の名前。
    pub name: Option<String>,
    /// 既定のアバターの画像のハッシュ。
    pub avatar: Option<String>,
    /// トークン (受信の Webhook のとき)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub token: Option<WebhookToken>,
    /// 作ったアプリ。
    pub application_id: Option<ApplicationId>,
    /// フォローしているチャンネルのサーバー (一部の項目だけ。チャンネルのフォローのとき。
    /// 作った人がそのサーバーに入れなくなると省かれる)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source_guild: Option<WebhookSourceGuild>,
    /// フォローしているチャンネル (一部の項目だけ。チャンネルのフォローのとき)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source_channel: Option<WebhookSourceChannel>,
    /// 送るための URL (トークンを含む。`OAuth2` の `webhook.incoming` で作ったとき)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
}

impl fmt::Debug for Webhook {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Webhook")
            .field("id", &self.id)
            .field("kind", &self.kind)
            .field("guild_id", &self.guild_id)
            .field("channel_id", &self.channel_id)
            .field("user", &self.user)
            .field("name", &self.name)
            .field("avatar", &self.avatar)
            .field("token", &self.token)
            .field("application_id", &self.application_id)
            .field("source_guild", &self.source_guild)
            .field("source_channel", &self.source_channel)
            .field("url", &self.url.as_ref().map(|_| "<redacted>"))
            .finish()
    }
}

/// Webhook のトークン。Debug は伏せ字にする。
#[derive(Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct WebhookToken(String);

impl WebhookToken {
    #[must_use]
    pub fn new(token: impl Into<String>) -> Self {
        Self(token.into())
    }

    /// トークンそのもの (URL に入れるときだけ使う)。
    #[must_use]
    pub fn expose(&self) -> &str {
        &self.0
    }
}

impl fmt::Debug for WebhookToken {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("WebhookToken(<redacted>)")
    }
}

/// interaction のトークンは、アプリの Webhook のトークンとして使える
/// (応答のメッセージの編集や followup を、Webhook のエンドポイントで送るとき)。
impl From<InteractionToken> for WebhookToken {
    fn from(token: InteractionToken) -> Self {
        Self(token.expose().to_owned())
    }
}

impl From<&InteractionToken> for WebhookToken {
    fn from(token: &InteractionToken) -> Self {
        Self(token.expose().to_owned())
    }
}

int_enum! {
    /// Webhook の種類。
    pub enum WebhookType: u8 {
        /// トークンでメッセージを送れる (受信の Webhook)。
        GuildIncoming = 1,
        /// チャンネルのフォローで、ほかのチャンネルのメッセージを写す。
        ChannelFollower = 2,
        /// interaction で使う、アプリの Webhook。
        ApplicationIncoming = 3,
    }
}

/// フォローしているチャンネルのサーバー (一部の項目だけ)。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WebhookSourceGuild {
    pub id: GuildId,
    pub name: String,
    /// アイコンの画像のハッシュ。
    pub icon: Option<String>,
}

/// フォローしているチャンネル (一部の項目だけ)。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WebhookSourceChannel {
    pub id: ChannelId,
    pub name: String,
}

/// Webhook を作る (`POST /channels/{id}/webhooks`。仕様に名前のない型)。
///
/// 名前に `clyde` と `discord` は使えない (大文字小文字を問わず)。
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct CreateWebhook {
    /// 名前 (1-80 文字)。
    pub name: String,
    /// 既定のアバター (data URI)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub avatar: Option<String>,
}

/// Webhook を変える (`PATCH /webhooks/{id}`、`PATCH /webhooks/{id}/{token}`。仕様に名前のない型)。
///
/// 入れなかった項目はそのまま。トークンで変えるときは `channel_id` を使えない。
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct EditWebhook {
    /// 名前 (1-80 文字)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// 既定のアバター (data URI。null で消す)。
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub avatar: Nullable<String>,
    /// 移す先のチャンネル。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub channel_id: Option<ChannelId>,
}

/// Webhook でメッセージを送る (`POST /webhooks/{id}/{token}`)。
///
/// メッセージの中身は [`CreateMessage`] と同じ (使えるのは `content`, `tts`, `embeds`,
/// `allowed_mentions`, `components`, `attachments`, `flags`, `poll`)。`flags` に付けられるのは
/// `SUPPRESS_EMBEDS`, `SUPPRESS_NOTIFICATIONS`, `IS_COMPONENTS_V2` だけ。
/// 送ったメッセージを編集するとき
/// (`PATCH /webhooks/{id}/{token}/messages/{id}`) は [`EditMessage`](crate::EditMessage) を使う。
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct ExecuteWebhook {
    #[serde(flatten)]
    pub message: CreateMessage,
    /// 既定の名前の代わりに使う名前 (1-80 文字)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub username: Option<String>,
    /// 既定のアバターの代わりに使う画像の URL。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub avatar_url: Option<String>,
    /// 作るスレッドの名前 (フォーラム・メディアチャンネルのとき。100 文字まで)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub thread_name: Option<String>,
    /// 作るスレッドに付けるタグ (フォーラム・メディアチャンネルのとき。5 個まで)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub applied_tags: Option<Vec<ForumTagId>>,
}

/// アナウンスチャンネルをフォローする (`POST /channels/{id}/followers`。仕様に名前のない型)。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct FollowChannel {
    /// 写し先のチャンネル。
    pub webhook_channel_id: ChannelId,
}

/// フォローしたチャンネル (`POST /channels/{id}/followers` の応答)。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct FollowedChannel {
    /// フォローしたチャンネル。
    pub channel_id: ChannelId,
    /// 写し先に作った Webhook。
    pub webhook_id: WebhookId,
}
