//! サーバーのウィジェット (developers/resources/guild.mdx の Guild Widget)。

use serde::{Deserialize, Serialize};

use crate::{ChannelId, GuildId, Nullable};

/// ウィジェットの設定 (`GET` / `PATCH /guilds/{id}/widget`)。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct WidgetSettings {
    pub enabled: bool,
    /// ウィジェットの招待先のチャンネル。
    pub channel_id: Option<ChannelId>,
}

/// ウィジェットの設定を変える (`PATCH /guilds/{id}/widget`。仕様に名前のない型)。
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct EditWidgetSettings {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub enabled: Option<bool>,
    /// 招待先のチャンネル (null で外す)。
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub channel_id: Nullable<ChannelId>,
}

/// ウィジェット (`GET /guilds/{id}/widget.json`)。認証なしで取れる。
///
/// メンバーの `id`, `discriminator`, `avatar` は伏せられている。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Widget {
    pub id: GuildId,
    /// 名前 (2-100 文字)。
    pub name: String,
    /// 招待の URL (招待先のチャンネルがあるとき)。
    pub instant_invite: Option<String>,
    /// @everyone が入れるボイス・ステージチャンネル。
    pub channels: Vec<WidgetChannel>,
    /// オンラインのメンバー (100 人まで)。
    pub members: Vec<WidgetMember>,
    /// オンラインの人数。
    pub presence_count: u32,
}

/// ウィジェットのチャンネル。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WidgetChannel {
    pub id: ChannelId,
    pub name: String,
    pub position: i32,
}

/// ウィジェットのメンバー。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WidgetMember {
    /// 伏せた番号 (`"0"`, `"1"`, ...。本物のユーザーの ID ではない)。
    pub id: String,
    pub username: String,
    /// 伏せられて、常に `0000`。
    pub discriminator: WidgetDiscriminator,
    /// 伏せられて、常に null。
    pub avatar: Option<String>,
    /// オンライン状態 (`online`, `idle`, `dnd`)。
    pub status: String,
    /// アバターの画像の URL。
    pub avatar_url: String,
    /// アクティビティ (名前だけ)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub activity: Option<WidgetActivity>,
    /// サーバーでスピーカーミュートされているか (ボイスにいるとき)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub deaf: Option<bool>,
    /// サーバーでミュートされているか (ボイスにいるとき)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mute: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub self_deaf: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub self_mute: Option<bool>,
    /// 話す権限がないか (ステージ)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub suppress: Option<bool>,
    /// いるボイスチャンネル。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub channel_id: Option<ChannelId>,
}

/// ウィジェットのメンバーのアクティビティ。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WidgetActivity {
    pub name: String,
}

str_enum! {
    /// ウィジェットのメンバーの discriminator (伏せられて、常に `0000`)。
    pub enum WidgetDiscriminator {
        Zeroes = "0000",
    }
}

str_enum! {
    /// ウィジェットの画像の形 (`GET /guilds/{id}/widget.png?style=`)。
    pub enum WidgetStyle {
        /// Discord のアイコンとオンラインの人数 (既定)。
        Shield = "shield",
        /// 大きな画像。サーバーのアイコン・名前・人数と、下に "POWERED BY DISCORD"。
        Banner1 = "banner1",
        /// 小さな画像。サーバーのアイコン・名前・人数と、右に Discord のロゴ。
        Banner2 = "banner2",
        /// 大きな画像。下の左に Discord のロゴ、右に "Chat Now"。
        Banner3 = "banner3",
        /// 上に大きな Discord のロゴ、下に "JOIN MY SERVER" のボタン。
        Banner4 = "banner4",
    }
}
