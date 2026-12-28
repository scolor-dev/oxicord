//! Discord voice (VC) connections.
//!
//! # Responsibilities
//! - The Voice Gateway (WebSocket, v8) connection: Identify, heartbeats, Resume, reconnection,
//!   and the decision for each close code.
//! - UDP communication with the voice server: IP Discovery, building and parsing RTP packets,
//!   and transport encryption (`aead_aes256_gcm_rtpsize` and
//!   `aead_xchacha20_poly1305_rtpsize`).
//! - E2EE (the DAVE protocol): joining the MLS group, key rotation, and encrypting and
//!   decrypting audio frames. MLS and the frame encryption itself are left to the davey crate.
//! - Send pacing (one frame every 20 ms), sending Speaking, and the silence frames before stopping.
//! - Delivering received audio together with who spoke (the SSRC-to-user mapping). Duplicate and
//!   stale packets are dropped.
//!
//! # Out of scope
//! - Converting between Opus and PCM (the audio crate's job). Opus frames are handled as is here.
//! - The main Gateway (oxicord-gateway's job). Sending the Voice State Update to join a VC and
//!   building a [`VoiceConfig`] from `VOICE_STATE_UPDATE` and `VOICE_SERVER_UPDATE` is done by
//!   the oxicord crate.
//! - Sending and receiving video (video RTP is skipped).
//! - Reordering and buffering received audio (a jitter buffer). Keep one on the caller's side if
//!   needed.
//!
//! # Usage
//! ```no_run
//! # async fn f() -> Result<(), Box<dyn std::error::Error>> {
//! use oxicord_model::{ChannelId, GuildId, UserId};
//! use oxicord_voice::{Voice, VoiceConfig, VoiceEvent, VoiceServer};
//!
//! // From the session_id of VOICE_STATE_UPDATE and the endpoint and token of VOICE_SERVER_UPDATE
//! let config = VoiceConfig::new(
//!     GuildId::new(1),
//!     ChannelId::new(2),
//!     UserId::new(3),
//!     "session_id",
//!     VoiceServer::new("xxx.discord.media:443", "voice token"),
//! );
//! let Voice { handle, mut events, task } = Voice::spawn(config);
//!
//! while let Some(event) = events.recv().await {
//!     if let VoiceEvent::Audio(audio) = event {
//!         // Send the heard voice (Opus) straight back
//!         handle.send_opus(audio.opus).await?;
//!     }
//! }
//! task.await??;
//! # Ok(()) }
//! ```
//!
//! # Behavior
//! - The connection runs in a single background tokio task and talks to the outside only
//!   through channels.
//! - Outgoing audio goes into a queue (one second's worth) and is sent one frame every 20 ms.
//!   When the queue runs empty, five silence frames are sent and sending stops.
//! - On disconnect, Resume is tried (keeping the UDP socket and keys); if that fails, it starts
//!   over from Identify. On close codes that are not reconnected (4014 kicked, 4021, 4022 call
//!   ended) the task ends.
//! - The sequence and timestamp of outgoing packets start from random values (as RTP requires).
//!   The nonce starts at 0 and increments by 1.
//! - Keys and tokens never appear in logs or `Debug` output.
//! - When connections keep getting closed right after connecting, the reconnect delay keeps
//!   growing (it reconnects without waiting only when a connection that lasted a while drops).
//! - Logs carry a `voice` span (with `guild_id`).
//!
//! # Features
//! - `aws-lc-rs` (on by default): the rustls crypto provider used by TLS. It is installed
//!   as the process-wide default before connecting, unless one is installed already (whoever
//!   installs first wins). To use another provider (such as ring), turn it off and install that
//!   one with `rustls::crypto::CryptoProvider::install_default` before connecting.
//! - `testing`: a fake voice server for tests (the `testing` module). Used by the oxicord
//!   crate's tests.

#![doc(
    html_logo_url = "https://raw.githubusercontent.com/scolor-dev/oxicord/main/assets/oxicord.svg",
    html_favicon_url = "https://raw.githubusercontent.com/scolor-dev/oxicord/main/assets/oxicord.svg"
)]
#![warn(missing_docs)]

// Compiles the examples in the README files as doctests.
#[cfg(doctest)]
#[doc = include_str!("../README.md")]
#[doc = include_str!("../README.ja.md")]
struct ReadmeDoctests;

mod config;
mod connection;
pub mod crypto;
mod dave;
mod error;
mod event;
mod handle;
pub mod ip_discovery;
pub mod pacing;
pub mod packet;
pub mod rtp;
#[cfg(any(test, feature = "testing"))]
#[doc(hidden)]
pub mod testing;
#[cfg(test)]
mod tests;
mod tls;

use tokio::sync::{mpsc, watch};
use tokio::task::JoinHandle;
use tracing::Instrument;

pub use config::{VoiceConfig, VoiceServer};
pub use crypto::{Cipher, CryptoError, SUPPORTED_MODES, choose_mode};
pub use dave::MAX_DAVE_PROTOCOL_VERSION;
// The encryption mode and key types live in oxicord-model (they appear in Voice Gateway messages).
// They are used together with [`Cipher`], so they are re-exported here too
pub use error::{ConnectionError, Error};
pub use event::{
    VoiceAudio, VoiceClientDisconnect, VoiceClientsConnect, VoiceDaveProtocolChanged,
    VoiceDisconnected, VoiceEvent, VoiceEvents, VoiceSessionReady, VoiceSpeaking,
};
pub use handle::{VoiceHandle, VoiceHandleError};
pub use ip_discovery::{Discovered, IpDiscoveryError, discover};
pub use oxicord_model::{EncryptionMode, SecretKey};
pub use pacing::{
    FRAME_DURATION, Pacer, SAMPLES_PER_FRAME, SILENCE_FRAME, SILENCE_FRAMES_BEFORE_STOP,
};
pub use packet::{AudioPacket, Incoming, Outgoing, PacketError, SequenceFilter, open};

/// A started voice connection.
#[derive(Debug)]
pub struct Voice {
    /// The handle that controls the connection (send audio, report server changes, close). Can be
    /// cloned and shared.
    pub handle: VoiceHandle,
    /// Events from the connection (such as other users' audio).
    pub events: VoiceEvents,
    /// The connection task. Ends with an [`Error`] on an unrecoverable disconnect (kicked, call
    /// ended, etc.), or `Ok(())` when closed normally.
    pub task: JoinHandle<Result<(), Error>>,
}

impl Voice {
    /// Starts the connection task. Connecting starts in the background, and
    /// [`VoiceEvent::Ready`] arrives once connected.
    #[must_use]
    pub fn spawn(config: VoiceConfig) -> Self {
        let (event_tx, events) = event::channel();
        let (frame_tx, frame_rx) = mpsc::channel(handle::FRAME_QUEUE);
        let (command_tx, command_rx) = mpsc::channel(handle::COMMAND_QUEUE);
        let (shutdown_tx, shutdown_rx) = watch::channel(false);
        // Each guild has its own connection, so tag the logs with the guild ID
        let span = tracing::info_span!("voice", guild_id = %config.guild_id);
        let runner = connection::Runner::new(config, event_tx, frame_rx, command_rx, shutdown_rx);
        let task = tokio::spawn(runner.run().instrument(span));
        Self {
            handle: VoiceHandle::new(frame_tx, command_tx, shutdown_tx),
            events,
            task,
        }
    }
}
