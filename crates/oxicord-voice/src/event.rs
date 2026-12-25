//! Events from the connection ([`VoiceEvent`]) and their receiver ([`VoiceEvents`]).

use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use oxicord_model::{EncryptionMode, SpeakingFlags, UserId};
use tokio::sync::mpsc;

/// An event from a voice connection.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum VoiceEvent {
    /// Connected and able to send and receive audio (Session Description was received). Also
    /// arrives when a reconnection starts a new session.
    Ready(VoiceSessionReady),
    /// A dropped connection was resumed.
    Resumed,
    /// The connection dropped. It reconnects by itself (the task ends when it cannot recover).
    Disconnected(VoiceDisconnected),
    /// The source (SSRC) of another user's audio became known (Voice Gateway op 5).
    Speaking(VoiceSpeaking),
    /// Other users joined the channel (right after connecting, this also arrives for users already
    /// there).
    ClientsConnect(VoiceClientsConnect),
    /// Another user left the channel.
    ClientDisconnect(VoiceClientDisconnect),
    /// The E2EE (DAVE) protocol version changed (0 means no E2EE).
    DaveProtocolChanged(VoiceDaveProtocolChanged),
    /// Another user's audio.
    Audio(VoiceAudio),
}

/// Information about a successful connection ([`VoiceEvent::Ready`]).
///
/// Not the same as Voice Gateway op 2 Ready (`VoiceReady` in oxicord-model): this arrives once
/// Session Description has also been received and audio can be sent and received.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct VoiceSessionReady {
    /// The SSRC of the bot's own audio.
    pub ssrc: u32,
    /// The transport encryption mode.
    pub mode: EncryptionMode,
    /// The E2EE (DAVE) protocol version (0 means no E2EE).
    pub dave_protocol_version: u16,
}

/// Information about a dropped connection ([`VoiceEvent::Disconnected`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub struct VoiceDisconnected {
    /// The close code when Discord closed the connection. `None` when, for example, the network
    /// dropped.
    pub code: Option<u16>,
    /// Whether the next connection tries Resume. If `false`, a new session is started.
    pub resume: bool,
}

/// The source (SSRC) of another user's audio ([`VoiceEvent::Speaking`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub struct VoiceSpeaking {
    /// The user speaking.
    pub user_id: UserId,
    /// The SSRC of that user's audio.
    pub ssrc: u32,
    /// How they speak (microphone, screen share audio, etc.).
    pub flags: SpeakingFlags,
}

/// Users who joined the channel ([`VoiceEvent::ClientsConnect`]).
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct VoiceClientsConnect {
    /// The users who joined.
    pub user_ids: Vec<UserId>,
}

/// A user who left the channel ([`VoiceEvent::ClientDisconnect`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub struct VoiceClientDisconnect {
    /// The user who left.
    pub user_id: UserId,
}

/// A change of the E2EE (DAVE) protocol ([`VoiceEvent::DaveProtocolChanged`]).
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct VoiceDaveProtocolChanged {
    /// The new version (0 means no E2EE).
    pub version: u16,
    /// A code the call's participants compare (the "voice privacy code" in Discord's UI).
    pub privacy_code: Option<String>,
}

/// A frame (20 ms) of another user's audio ([`VoiceEvent::Audio`]).
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct VoiceAudio {
    /// The user who spoke. `None` if the SSRC-to-user mapping (op 5) has not arrived yet.
    pub user_id: Option<UserId>,
    /// The sender's SSRC.
    pub ssrc: u32,
    /// The RTP sequence (used to reorder and detect gaps).
    pub sequence: u16,
    /// The RTP timestamp (in 48 kHz samples).
    pub timestamp: u32,
    /// The Opus frame (with E2EE removed).
    pub opus: Vec<u8>,
}

/// A warning is logged every time the backlog grows by this many. Audio arrives 50 times a
/// second per user, so this is larger than oxicord-gateway's (1000).
const BACKLOG_WARN_STEP: usize = 2000;

pub(crate) fn channel() -> (EventSender, VoiceEvents) {
    let (tx, rx) = mpsc::unbounded_channel();
    let backlog = Arc::new(AtomicUsize::new(0));
    (
        EventSender {
            tx,
            backlog: backlog.clone(),
        },
        VoiceEvents { rx, backlog },
    )
}

pub(crate) struct EventSender {
    tx: mpsc::UnboundedSender<VoiceEvent>,
    backlog: Arc<AtomicUsize>,
}

impl EventSender {
    /// Returns `false` if the receiver is gone (the voice connection keeps going).
    pub(crate) fn send(&self, event: VoiceEvent) -> bool {
        // Count first, then push. Counting after pushing lets the receiver read and decrement in
        // between, which can take the count below 0
        let pending = self.backlog.fetch_add(1, Ordering::Relaxed) + 1;
        if self.tx.send(event).is_err() {
            self.backlog.fetch_sub(1, Ordering::Relaxed);
            return false;
        }
        if pending.is_multiple_of(BACKLOG_WARN_STEP) {
            tracing::warn!(
                pending,
                "voice events are piling up; is the receiver stuck?"
            );
        }
        true
    }
}

/// The receiver of events from a voice connection.
///
/// The capacity is unbounded (so a slow receiver never stops sending or receiving audio).
#[derive(Debug)]
pub struct VoiceEvents {
    rx: mpsc::UnboundedReceiver<VoiceEvent>,
    backlog: Arc<AtomicUsize>,
}

impl VoiceEvents {
    /// Waits for the next event. Returns `None` once the connection task has ended.
    pub async fn recv(&mut self) -> Option<VoiceEvent> {
        let event = self.rx.recv().await?;
        // Never decrement below 0, just in case. A loop instead of fetch_update,
        // which newer Rust deprecates; its replacement try_update is newer than the MSRV
        let mut n = self.backlog.load(Ordering::Relaxed);
        while n > 0 {
            match self
                .backlog
                .compare_exchange_weak(n, n - 1, Ordering::Relaxed, Ordering::Relaxed)
            {
                Ok(_) => break,
                Err(actual) => n = actual,
            }
        }
        Some(event)
    }

    /// The number of events not received yet.
    #[must_use]
    pub fn pending(&self) -> usize {
        self.backlog.load(Ordering::Relaxed)
    }
}
