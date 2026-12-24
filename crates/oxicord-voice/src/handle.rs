//! The handle that controls the connection ([`VoiceHandle`]) and the commands from the handle to
//! the connection task.

use std::sync::Arc;

use oxicord_model::{ChannelId, VoiceSessionId};
use tokio::sync::{mpsc, watch};

use crate::config::VoiceServer;

/// The length of the outgoing audio queue (in frames; 50 is one second). When it is full,
/// [`VoiceHandle::send_opus`] waits until there is room.
pub(crate) const FRAME_QUEUE: usize = 50;
/// The length of the command queue (server changes, etc.). When it is full, senders wait until
/// there is room.
pub(crate) const COMMAND_QUEUE: usize = 16;

#[derive(Debug)]
pub(crate) enum Command {
    /// The voice server changed (`None` while it is being reassigned).
    Server(Option<VoiceServer>),
    /// The bot's own session (`VOICE_STATE_UPDATE`) changed.
    Session {
        session_id: VoiceSessionId,
        channel_id: ChannelId,
    },
    /// Discards the queued audio.
    Clear,
}

/// The connection task has ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
#[non_exhaustive]
pub enum VoiceHandleError {
    /// The connection task has ended and cannot receive anything.
    #[error("voice task has stopped")]
    Closed,
}

/// A handle that controls a voice connection. Can be cloned and shared.
///
/// The connection ends once every handle is dropped.
#[derive(Debug, Clone)]
pub struct VoiceHandle {
    frames: mpsc::Sender<Vec<u8>>,
    commands: mpsc::Sender<Command>,
    // The shutdown signal takes a separate path from audio and commands, so it arrives at once even
    // when the queues are full. Every handle being dropped also reaches the connection task through
    // this sender going away
    shutdown: Arc<watch::Sender<bool>>,
}

impl VoiceHandle {
    pub(crate) fn new(
        frames: mpsc::Sender<Vec<u8>>,
        commands: mpsc::Sender<Command>,
        shutdown: watch::Sender<bool>,
    ) -> Self {
        Self {
            frames,
            commands,
            shutdown: Arc::new(shutdown),
        }
    }

    /// Sends one Opus frame (48 kHz, 2 ch, 20 ms).
    ///
    /// Returns after queuing it. Frames are sent from the queue one every 20 ms, and when the queue
    /// runs empty, five silence frames are sent and sending stops. When the queue (one second's
    /// worth) is full, this waits until there is room. Frames queued while not connected are sent
    /// once connected.
    pub async fn send_opus(&self, frame: Vec<u8>) -> Result<(), VoiceHandleError> {
        self.frames
            .send(frame)
            .await
            .map_err(|_| VoiceHandleError::Closed)
    }

    /// Discards the frames not sent yet (for stopping in the middle of speaking).
    pub async fn clear(&self) -> Result<(), VoiceHandleError> {
        self.command(Command::Clear).await
    }

    /// Reports that the voice server changed (`VOICE_SERVER_UPDATE` arrived again) and reconnects
    /// to the new server. With `None` (`endpoint` is null), disconnects and waits for the next one.
    pub async fn update_server(&self, server: Option<VoiceServer>) -> Result<(), VoiceHandleError> {
        self.command(Command::Server(server)).await
    }

    /// Reports that the bot's own session or channel changed (its `VOICE_STATE_UPDATE` arrived
    /// again). Used from the next new connection on (that connection does not Resume but starts
    /// over from Identify).
    pub async fn update_session(
        &self,
        session_id: impl Into<VoiceSessionId>,
        channel_id: ChannelId,
    ) -> Result<(), VoiceHandleError> {
        self.command(Command::Session {
            session_id: session_id.into(),
            channel_id,
        })
        .await
    }

    /// Closes the connection and ends the task.
    pub fn shutdown(&self) {
        self.shutdown.send_replace(true);
    }

    /// Returns whether the connection task has ended.
    #[must_use]
    pub fn is_closed(&self) -> bool {
        self.commands.is_closed()
    }

    /// Waits until the connection task has taken every command sent so far (for tests).
    ///
    /// Commands are processed as soon as they are taken (before the next WebSocket read), so once
    /// this returns, all earlier commands have taken effect.
    #[cfg(test)]
    pub(crate) async fn wait_commands_taken(&self) {
        while !self.commands.is_closed() && self.commands.capacity() < self.commands.max_capacity()
        {
            tokio::task::yield_now().await;
        }
    }

    async fn command(&self, command: Command) -> Result<(), VoiceHandleError> {
        self.commands
            .send(command)
            .await
            .map_err(|_| VoiceHandleError::Closed)
    }
}
