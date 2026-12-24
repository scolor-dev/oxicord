//! Voice states.

use serde::{Deserialize, Serialize};

use crate::{ChannelId, GuildId, Member, Nullable, Timestamp, UserId};

/// A user's voice state.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct VoiceState {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub guild_id: Option<GuildId>,
    /// The connected channel. `None` if disconnected.
    pub channel_id: Option<ChannelId>,
    pub user_id: UserId,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub member: Option<Member>,
    pub session_id: String,
    /// Whether the user is deafened by the server.
    #[serde(default)]
    pub deaf: bool,
    /// Whether the user is muted by the server.
    #[serde(default)]
    pub mute: bool,
    /// Whether the user has deafened themselves.
    #[serde(default)]
    pub self_deaf: bool,
    /// Whether the user has muted themselves.
    #[serde(default)]
    pub self_mute: bool,
    /// Whether the user is screen sharing (Go Live).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub self_stream: Option<bool>,
    /// Whether the user's camera is on.
    #[serde(default)]
    pub self_video: bool,
    /// Whether the user's permission to speak is suppressed (such as a stage listener).
    #[serde(default)]
    pub suppress: bool,
    /// When the user requested to speak on a stage.
    pub request_to_speak_timestamp: Option<Timestamp>,
}

/// Edits a voice state on a stage
/// (`PATCH /guilds/{id}/voice-states/@me` and `PATCH /guilds/{id}/voice-states/{user_id}`).
///
/// Do not use `request_to_speak_timestamp` when editing another user's state.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct EditVoiceState {
    /// The stage channel (the one currently joined).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub channel_id: Option<ChannelId>,
    /// Whether to suppress the permission to speak.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub suppress: Option<bool>,
    /// When the user requested to speak (now or in the future). Null withdraws the request.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub request_to_speak_timestamp: Nullable<Timestamp>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decodes_documented_example() {
        // The Voice State example from the official docs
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
