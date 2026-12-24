//! ボイスの状態。

use serde::{Deserialize, Serialize};

use crate::{ChannelId, GuildId, Member, Nullable, Timestamp, UserId};

/// ユーザーのボイスの状態。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct VoiceState {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub guild_id: Option<GuildId>,
    /// 接続しているチャンネル。切断していれば `None`。
    pub channel_id: Option<ChannelId>,
    pub user_id: UserId,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub member: Option<Member>,
    pub session_id: String,
    /// サーバーにスピーカーミュートされているか。
    #[serde(default)]
    pub deaf: bool,
    /// サーバーにミュートされているか。
    #[serde(default)]
    pub mute: bool,
    /// 自分でスピーカーミュートしているか。
    #[serde(default)]
    pub self_deaf: bool,
    /// 自分でミュートしているか。
    #[serde(default)]
    pub self_mute: bool,
    /// 画面共有 (Go Live) をしているか。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub self_stream: Option<bool>,
    /// カメラをオンにしているか。
    #[serde(default)]
    pub self_video: bool,
    /// 話す権限を止められているか (ステージの聞き手など)。
    #[serde(default)]
    pub suppress: bool,
    /// ステージで発言をリクエストした時刻。
    pub request_to_speak_timestamp: Option<Timestamp>,
}

/// ステージでのボイスの状態を変える
/// (`PATCH /guilds/{id}/voice-states/@me` と `PATCH /guilds/{id}/voice-states/{user_id}`)。
///
/// ほかの人の状態を変えるときは `request_to_speak_timestamp` を使わない。
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct UpdateVoiceState {
    /// ステージチャンネル (いま入っているもの)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub channel_id: Option<ChannelId>,
    /// 話す権限を止めるか。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub suppress: Option<bool>,
    /// 発言をリクエストした時刻 (現在か未来)。null でリクエストを取り下げる。
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub request_to_speak_timestamp: Nullable<Timestamp>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decodes_documented_example() {
        // 公式ドキュメントの Voice State の例
        let state: VoiceState = serde_json::from_str(
            r#"{
              "channel_id": "157733188964188161",
              "user_id": "80351110224678912",
              "session_id": "90326bd25d71d39b9ef95b299e3872ff",
              "deaf": false,
              "mute": false,
              "self_deaf": false,
              "self_mute": true,
              "suppress": false,
              "request_to_speak_timestamp": "2021-03-31T18:45:31.297561+00:00"
            }"#,
        )
        .unwrap();
        assert_eq!(
            state.channel_id,
            Some(ChannelId::new(157_733_188_964_188_161))
        );
        assert!(state.self_mute);
        assert!(!state.self_video);
        assert_eq!(state.self_stream, None);
        assert!(state.request_to_speak_timestamp.is_some());
    }
}
