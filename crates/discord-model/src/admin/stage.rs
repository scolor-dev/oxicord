//! ステージのインスタンス (developers/resources/stage-instance.mdx)。

use serde::{Deserialize, Serialize};

use crate::{ChannelId, GuildId, ScheduledEventId, StageInstanceId};

/// ステージのインスタンス (話している最中のステージ)。
///
/// `GET /stage-instances/{channel_id}` などと、Gateway の `STAGE_INSTANCE_*` で届く。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StageInstance {
    pub id: StageInstanceId,
    pub guild_id: GuildId,
    /// ステージチャンネル。
    pub channel_id: ChannelId,
    /// 話題 (1-120 文字)。
    pub topic: String,
    pub privacy_level: StagePrivacyLevel,
    /// ステージの発見を止めているか (非推奨)。
    #[serde(default)]
    pub discoverable_disabled: bool,
    /// 結びついたイベント。
    pub guild_scheduled_event_id: Option<ScheduledEventId>,
}

int_enum! {
    /// ステージを見られる人。
    pub enum StagePrivacyLevel: u8 {
        /// 誰でも (非推奨)。
        Public = 1,
        /// サーバーのメンバーだけ。
        GuildOnly = 2,
    }
}

/// ステージを始める (`POST /stage-instances`。仕様に名前のない型)。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CreateStageInstance {
    /// ステージチャンネル。
    pub channel_id: ChannelId,
    /// 話題 (1-120 文字)。
    pub topic: String,
    /// 省くと `GUILD_ONLY`。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub privacy_level: Option<StagePrivacyLevel>,
    /// @everyone に始まったことを知らせるか (`MENTION_EVERYONE` が要る)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub send_start_notification: Option<bool>,
    /// 結びつけるイベント。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub guild_scheduled_event_id: Option<ScheduledEventId>,
}

/// ステージを変える (`PATCH /stage-instances/{channel_id}`。仕様に名前のない型)。
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct EditStageInstance {
    /// 話題 (1-120 文字)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub topic: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub privacy_level: Option<StagePrivacyLevel>,
}
