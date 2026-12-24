//! Commands sent to the Gateway and the handle that sends them.

use std::sync::{Arc, Weak};
use std::time::Duration;

use oxicord_model::{
    GatewayCommand, GatewayVoiceStateUpdate, RequestChannelInfo, RequestGuildMembers,
    RequestSoundboardSounds, UpdatePresence,
};
use serde::Serialize;
use tokio::sync::{mpsc, watch};

/// The contents of op 4 (oxicord-model's [`GatewayVoiceStateUpdate`]).
///
/// Not the same as `oxicord_model::EditVoiceState`, which changes the stage state over REST.
pub type UpdateVoiceState = GatewayVoiceStateUpdate;

/// A command sent to the Gateway. The content types live in oxicord-model.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(untagged)]
#[non_exhaustive]
pub enum Command {
    /// op 3: changes the status or activities.
    UpdatePresence(UpdatePresence),
    /// op 4: joins, moves between, or leaves voice channels. The result arrives as `VOICE_STATE_UPDATE` and
    /// `VOICE_SERVER_UPDATE`.
    UpdateVoiceState(UpdateVoiceState),
    /// op 8: requests guild members. The result arrives as `GUILD_MEMBERS_CHUNK`.
    RequestGuildMembers(RequestGuildMembers),
    /// op 31: requests the guild's soundboard sounds. The result arrives as `SOUNDBOARD_SOUNDS`.
    RequestSoundboardSounds(RequestSoundboardSounds),
    /// op 43: requests ephemeral channel information (voice channel status, etc.).
    /// The result arrives as `CHANNEL_INFO`.
    RequestChannelInfo(RequestChannelInfo),
}

impl Command {
    pub(crate) fn opcode(&self) -> u8 {
        let opcode = match self {
            Self::UpdatePresence(_) => UpdatePresence::OPCODE,
            Self::UpdateVoiceState(_) => UpdateVoiceState::OPCODE,
            Self::RequestGuildMembers(_) => RequestGuildMembers::OPCODE,
            Self::RequestSoundboardSounds(_) => RequestSoundboardSounds::OPCODE,
            Self::RequestChannelInfo(_) => RequestChannelInfo::OPCODE,
        };
        opcode.value()
    }
}

/// A command could not be sent from the handle.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
#[non_exhaustive]
pub enum GatewayHandleError {
    /// The Gateway task has ended (shutdown was requested, it stopped on an unrecoverable disconnect, etc.).
    #[error("gateway task has stopped")]
    Closed,
    /// The target shard is not run by this [`ShardGroup`](crate::ShardGroup)
    /// (when only some shards are run with [`Sharding::ids`](crate::Sharding::ids)).
    #[error("shard {0} is not run by this shard group")]
    ShardNotRunning(u32),
}

/// A handle that sends commands to the Gateway. It can be cloned and handed out.
///
/// The Gateway shuts down when all handles are dropped.
#[derive(Debug, Clone)]
pub struct GatewayHandle {
    commands: mpsc::Sender<Command>,
    // Shutdown uses a path separate from commands so it arrives immediately, even while connecting or rate limited.
    // That all handles were dropped also reaches the Gateway through this sender going away
    shutdown: Arc<watch::Sender<bool>>,
    latency: watch::Receiver<Option<Duration>>,
}

impl GatewayHandle {
    pub(crate) fn new(
        commands: mpsc::Sender<Command>,
        shutdown: watch::Sender<bool>,
        latency: watch::Receiver<Option<Duration>>,
    ) -> Self {
        Self {
            commands,
            shutdown: Arc::new(shutdown),
            latency,
        }
    }

    /// Sends a command.
    ///
    /// Sending happens after Ready / Resumed. To leave room for heartbeats and Identify / Resume
    /// within Discord's send limit (120 per 60 seconds), commands are limited to 115 per 60 seconds.
    /// Until a command can be sent, it waits in a queue. This function returns once it is queued.
    pub async fn send(&self, command: Command) -> Result<(), GatewayHandleError> {
        self.commands
            .send(command)
            .await
            .map_err(|_| GatewayHandleError::Closed)
    }

    /// Changes the status or activities (op 3). Sent the same way as [`send`](Self::send).
    pub async fn update_presence(
        &self,
        presence: UpdatePresence,
    ) -> Result<(), GatewayHandleError> {
        self.send(Command::UpdatePresence(presence)).await
    }

    /// Joins, moves between, or leaves voice channels (op 4). The result arrives as `VOICE_STATE_UPDATE` and
    /// `VOICE_SERVER_UPDATE`. Sent the same way as [`send`](Self::send).
    pub async fn update_voice_state(
        &self,
        update: UpdateVoiceState,
    ) -> Result<(), GatewayHandleError> {
        self.send(Command::UpdateVoiceState(update)).await
    }

    /// Requests guild members (op 8). The result arrives as `GUILD_MEMBERS_CHUNK`.
    /// Sent the same way as [`send`](Self::send).
    pub async fn request_guild_members(
        &self,
        request: RequestGuildMembers,
    ) -> Result<(), GatewayHandleError> {
        self.send(Command::RequestGuildMembers(request)).await
    }

    /// Returns the round-trip time of the last heartbeat, or `None` if not measured yet.
    #[must_use]
    pub fn latency(&self) -> Option<Duration> {
        *self.latency.borrow()
    }

    /// Closes the connection gracefully and ends the Gateway task. Accepted immediately in any state.
    pub fn shutdown(&self) {
        self.shutdown.send_replace(true);
    }

    /// Returns a weak reference that can only request shutdown. Holding it does not count toward
    /// "all handles were dropped" (the task managing shards uses it to stop the other shards).
    pub(crate) fn stopper(&self) -> Stopper {
        Stopper(Arc::downgrade(&self.shutdown))
    }
}

/// The return value of [`GatewayHandle::stopper`].
pub(crate) struct Stopper(Weak<watch::Sender<bool>>);

impl Stopper {
    /// Requests shutdown if still running.
    pub fn shutdown(&self) {
        if let Some(tx) = self.0.upgrade() {
            tx.send_replace(true);
        }
    }
}

#[cfg(test)]
mod tests {
    use oxicord_model::{Activity, ChannelInfoField, GuildId, Status};

    use super::*;
    use crate::payload::encode;

    #[test]
    fn encodes_voice_state_update() {
        let c = Command::UpdateVoiceState(UpdateVoiceState {
            guild_id: GuildId::new(1),
            channel_id: None,
            self_mute: false,
            self_deaf: true,
        });
        assert_eq!(
            encode(c.opcode(), &c).unwrap(),
            r#"{"op":4,"d":{"guild_id":"1","channel_id":null,"self_mute":false,"self_deaf":true}}"#
        );
    }

    #[test]
    fn encodes_presence() {
        let c = Command::UpdatePresence(
            UpdatePresence::status(Status::Idle).activity(Activity::custom("おやすみ中")),
        );
        assert_eq!(
            encode(c.opcode(), &c).unwrap(),
            r#"{"op":3,"d":{"since":null,"activities":[{"name":"Custom Status","type":4,"state":"おやすみ中"}],"status":"idle","afk":false}}"#
        );
    }

    #[test]
    fn encodes_request_guild_members() {
        let c = Command::RequestGuildMembers(RequestGuildMembers {
            guild_id: GuildId::new(1),
            query: Some(String::new()),
            limit: 0,
            presences: None,
            user_ids: None,
            nonce: Some("n".into()),
        });
        assert_eq!(
            encode(c.opcode(), &c).unwrap(),
            r#"{"op":8,"d":{"guild_id":"1","query":"","limit":0,"nonce":"n"}}"#
        );
    }

    #[test]
    fn encodes_soundboard_and_channel_info_requests() {
        let c = Command::RequestSoundboardSounds(RequestSoundboardSounds {
            guild_ids: vec![GuildId::new(1)],
        });
        assert_eq!(
            encode(c.opcode(), &c).unwrap(),
            r#"{"op":31,"d":{"guild_ids":["1"]}}"#
        );
        let c = Command::RequestChannelInfo(RequestChannelInfo {
            guild_id: GuildId::new(1),
            fields: vec![ChannelInfoField::Status, ChannelInfoField::VoiceStartTime],
        });
        assert_eq!(
            encode(c.opcode(), &c).unwrap(),
            r#"{"op":43,"d":{"guild_id":"1","fields":["status","voice_start_time"]}}"#
        );
    }
}
