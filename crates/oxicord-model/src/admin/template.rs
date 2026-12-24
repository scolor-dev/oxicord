//! サーバーのテンプレート (developers/resources/guild-template.mdx)。

use serde::{Deserialize, Serialize};

use crate::{
    AfkTimeout, AutoArchiveDuration, ChannelId, ChannelType, DefaultMessageNotificationLevel,
    DefaultReaction, EmojiId, ExplicitContentFilterLevel, ForumLayout, ForumSortOrder, ForumTagId,
    GuildId, Locale, Nullable, PermissionOverwrite, Permissions, RoleColors, RoleId,
    SystemChannelFlags, ThreadSearchTagSetting, Timestamp, User, UserId, VerificationLevel,
};

/// サーバーのテンプレート (`GET /guilds/templates/{code}`, `GET /guilds/{id}/templates` など)。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GuildTemplate {
    /// コード (テンプレートの ID)。
    pub code: String,
    pub name: String,
    pub description: Option<String>,
    /// 使われた回数。
    pub usage_count: u32,
    pub creator_id: UserId,
    pub creator: Option<User>,
    pub created_at: Timestamp,
    /// 最後にもとのサーバーと同期した時刻。
    pub updated_at: Timestamp,
    /// もとのサーバー。
    pub source_guild_id: GuildId,
    /// サーバーの写し。
    pub serialized_source_guild: TemplateGuild,
    /// 同期していない変更があるか。
    pub is_dirty: Option<bool>,
}

/// テンプレートの中のサーバーの写し。
///
/// ロールとチャンネルの ID は、本物の ID ではなく 0, 1, 2... の仮の番号 (整数)。
/// `afk_channel_id`, `system_channel_id`, `parent_id` も仮の番号を指す。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TemplateGuild {
    pub name: String,
    pub description: Option<String>,
    /// ボイスのリージョン (非推奨)。
    pub region: Option<String>,
    pub verification_level: VerificationLevel,
    pub default_message_notifications: DefaultMessageNotificationLevel,
    pub explicit_content_filter: ExplicitContentFilterLevel,
    pub preferred_locale: Locale,
    pub afk_channel_id: Option<ChannelId>,
    pub afk_timeout: AfkTimeout,
    pub system_channel_id: Option<ChannelId>,
    #[serde(default)]
    pub system_channel_flags: SystemChannelFlags,
    #[serde(default)]
    pub roles: Vec<TemplateRole>,
    #[serde(default)]
    pub channels: Vec<TemplateChannel>,
    /// アイコンの画像のハッシュ (公式ドキュメントにだけある)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub icon_hash: Option<String>,
}

/// テンプレートの中のロール。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TemplateRole {
    /// 仮の番号。
    pub id: RoleId,
    pub name: String,
    pub permissions: Permissions,
    /// 色 (非推奨。`colors` を使う)。
    #[serde(default)]
    pub color: u32,
    /// 色 (公式ドキュメントの例にはない)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub colors: Option<RoleColors>,
    #[serde(default)]
    pub hoist: bool,
    #[serde(default)]
    pub mentionable: bool,
    /// アイコンの画像のハッシュ。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub icon: Option<String>,
    /// 絵文字のアイコン。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub unicode_emoji: Option<String>,
}

/// テンプレートの中のチャンネル。
///
/// 公式ドキュメントの例には一部の項目しかないので、省かれた項目は既定の値にする。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TemplateChannel {
    /// 仮の番号。
    pub id: Option<ChannelId>,
    #[serde(rename = "type")]
    pub kind: ChannelType,
    pub name: Option<String>,
    pub position: Option<i32>,
    pub topic: Option<String>,
    /// ビットレート (ボイスチャンネル)。
    #[serde(default)]
    pub bitrate: u32,
    /// 人数の上限 (ボイスチャンネル。0 なら無制限)。
    #[serde(default)]
    pub user_limit: u32,
    #[serde(default)]
    pub nsfw: bool,
    /// 低速モードの秒数。
    #[serde(default)]
    pub rate_limit_per_user: u32,
    /// カテゴリ (仮の番号)。
    pub parent_id: Option<ChannelId>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub default_auto_archive_duration: Option<AutoArchiveDuration>,
    #[serde(default)]
    pub permission_overwrites: Vec<PermissionOverwrite>,
    /// フォーラム・メディアチャンネルのタグ。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub available_tags: Option<Vec<TemplateForumTag>>,
    /// 仕様にだけある (意味は書かれていない)。
    #[serde(default)]
    pub template: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub default_reaction_emoji: Option<DefaultReaction>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub default_thread_rate_limit_per_user: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub default_sort_order: Option<ForumSortOrder>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub default_forum_layout: Option<ForumLayout>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub default_tag_setting: Option<ThreadSearchTagSetting>,
    /// 色 (仕様にだけある)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub theme_color: Option<u32>,
}

/// テンプレートの中のフォーラム・メディアチャンネルのタグ。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TemplateForumTag {
    /// 仮の番号。
    pub id: Option<ForumTagId>,
    pub name: String,
    pub emoji_id: Option<EmojiId>,
    pub emoji_name: Option<String>,
    pub moderated: Option<bool>,
}

/// テンプレートを作る (`POST /guilds/{id}/templates`。仕様に名前のない型)。
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct CreateGuildTemplate {
    /// 名前 (1-100 文字)。
    pub name: String,
    /// 説明 (0-120 文字)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
}

/// テンプレートの名前と説明を変える (`PATCH /guilds/{id}/templates/{code}`。仕様に名前のない型)。
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct EditGuildTemplate {
    /// 名前 (1-100 文字)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// 説明 (0-120 文字。null で消す)。
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub description: Nullable<String>,
}
