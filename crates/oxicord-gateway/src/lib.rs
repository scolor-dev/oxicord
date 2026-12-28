//! Discord's main Gateway (WebSocket).
//!
//! # Responsibilities
//! - Connection, Identify, heartbeats, Resume, and reconnection, including the decision for each close code.
//! - Turns received Dispatches into typed events and forwards them.
//! - Accepts commands to send to the Gateway (Voice State Update, Presence Update, etc.).
//! - Sharding: runs multiple connections (shards) together ([`ShardGroup`]).
//!   This includes pacing Identify (`max_concurrency`), merging events, and choosing the shard
//!   to send a command to from a guild ID.
//!
//! From the outside, only a "handle that sends commands" and an "event receiver" are visible.
//! Reconnection is handled internally; only changes in the connection state are reported as events.
//!
//! # Out of scope
//! - HTTP (the job of oxicord-rest). The URL to connect to, the recommended shard count, and `max_concurrency`
//!   are obtained from `GET /gateway/bot` and passed via [`GatewayConfig::url`] and [`Sharding`]
//!   (if no URL is given, the default URL is used).
//! - Voice connections (the job of oxicord-voice). This crate only forwards the events needed to join a voice channel.
//! - Deciding what to do with events (the job of the app).
//! - Caching.
//! - Coordinating shards across processes (sharing the Identify interval, etc.). Running only
//!   some of the shards within one process ([`Sharding::ids`]) is supported.
//!
//! # Usage
//! ```no_run
//! # async fn f() -> Result<(), Box<dyn std::error::Error>> {
//! use oxicord_gateway::{Gateway, GatewayConfig, GatewayEvent, Intents};
//!
//! let config = GatewayConfig::new("token", Intents::GUILDS | Intents::GUILD_MESSAGES);
//! let Gateway { handle, mut events, task } = Gateway::spawn(config);
//!
//! while let Some(event) = events.recv().await {
//!     match event {
//!         GatewayEvent::Ready(ready) => println!("logged in as {}", ready.user.username),
//!         GatewayEvent::Dispatch(d) if d.name == "MESSAGE_CREATE" => println!("{}", d.raw()),
//!         _ => {}
//!     }
//! }
//! # handle.shutdown();
//! task.await??;
//! # Ok(()) }
//! ```
//!
//! With shards:
//! ```no_run
//! # async fn f() -> Result<(), Box<dyn std::error::Error>> {
//! use oxicord_gateway::{GatewayConfig, GatewayEvent, Intents, ShardGroup, Sharding};
//!
//! let config = GatewayConfig::new("token", Intents::GUILDS | Intents::GUILD_VOICE_STATES);
//! // The shard count and max_concurrency are available from GET /gateway/bot
//! let ShardGroup { handle, mut events, task } =
//!     ShardGroup::spawn(config, Sharding::new(2).max_concurrency(1))?;
//!
//! while let Some(e) = events.recv().await {
//!     if let GatewayEvent::Ready(ready) = e.event {
//!         println!("shard {} ready as {}", e.shard, ready.user.username);
//!     }
//! }
//! // Commands for a guild are sent to that guild's shard
//! # let update: oxicord_gateway::UpdateVoiceState = todo!();
//! handle.update_voice_state(update).await?;
//! # handle.shutdown();
//! task.await??;
//! # Ok(()) }
//! ```
//!
//! # Behavior
//! - The Gateway is a single tokio task running in the background and talks to the outside only through channels.
//! - The event channel is unbounded (so that heartbeats do not stop even if the receiving side stalls).
//! - Commands are sent after Ready / Resumed. Discord's send limit is 120 per 60 seconds;
//!   to leave room for heartbeats and Identify / Resume, commands are limited to 115 per 60 seconds.
//! - The reconnection delay is 0, 1, 2, 4 … 60 seconds (reset to 0 after a connection that lasted 30 seconds or more).
//! - Identify is limited to once per 5 seconds among connections with the same `shard_id % max_concurrency`
//!   (rate limit key) ([`IdentifyLimiter`]). A single connection gets once per 5 seconds. The wait happens after
//!   Hello, and heartbeats are still sent while waiting. Resume does not wait.
//! - Connecting is given up after 30 seconds and a single send after 10 seconds, followed by a reconnect.
//! - Tokens and sent contents never appear in logs or errors.
//! - Transport compression is selected with [`GatewayConfig::compression`].
//!   The default is no compression. `zlib-stream` and `zstd-stream` are supported; both keep using one
//!   decompression state per connection and recreate it on every reconnect. A decompression failure causes a reconnect.
//! - The payload format (`encoding`) is selected with [`GatewayConfig::encoding`]. The default is JSON.
//!   With ETF ([`Encoding::Etf`]), payloads are received as binary and converted to JSON internally before reading
//!   (integers larger than 2^53 - 1, i.e. snowflake IDs and the like, become strings, the same shape as when
//!   received as JSON). Outgoing payloads are ETF too (map keys are binaries). Works with both transport compression
//!   and shards. Payloads that cannot be read as ETF are dropped, like unreadable JSON.
//! - Payload compression (`compress: true` in Identify) is not supported (a deliberate decision).
//!   It is never set in Identify. It cannot be used together with transport compression, does not work
//!   with ETF, and only compresses some payloads, so use transport compression to reduce
//!   traffic.
//! - Each shard is an ordinary connection; reconnection and compression state are per shard.
//!   One shard disconnecting does not affect the others. Only when a shard stops because of an
//!   unrecoverable disconnect (an invalid token, etc.) are the other shards stopped too.
//! - Shard events are merged into one receiver and tagged with the number of the shard they arrived on
//!   ([`ShardEvent`]). Events without a guild (DMs, etc.) arrive on shard 0.
//! - With a shard count of 1, `shard` is not set in Identify (equivalent to `[0, 1]`).
//!
//! # Features
//! - `zlib-stream` (enabled by default): enables [`Compression::ZlibStream`] (flate2).
//! - `zstd-stream` (enabled by default): enables [`Compression::ZstdStream`] (zstd).
//! - `etf` (enabled by default): enables [`Encoding::Etf`]. ETF reading and writing are written in this crate,
//!   so no dependencies are added (a small implementation handling only the terms Discord uses).
//! - `aws-lc-rs` (enabled by default): the rustls crypto provider used by TLS. It is installed
//!   as the process-wide default before connecting, unless one is installed already (whoever
//!   installs first wins). To use another provider (such as ring), turn it off and install that
//!   one with `rustls::crypto::CryptoProvider::install_default` before connecting.
//! - `testing`: a fake Gateway for tests (the `testing` module). Used by the tests of the oxicord crate.
//!
//! Unused features can be disabled with `default-features = false`.

#![doc(
    html_logo_url = "https://raw.githubusercontent.com/scolor-dev/oxicord/main/assets/oxicord.svg",
    html_favicon_url = "https://raw.githubusercontent.com/scolor-dev/oxicord/main/assets/oxicord.svg"
)]
#![warn(missing_docs)]
// The docs link to the compression and ETF items, which are absent without their features
#![cfg_attr(
    not(all(feature = "zlib-stream", feature = "zstd-stream", feature = "etf")),
    allow(rustdoc::broken_intra_doc_links)
)]

// Compiles the examples in the README files as doctests.
#[cfg(doctest)]
#[doc = include_str!("../README.md")]
#[doc = include_str!("../README.ja.md")]
struct ReadmeDoctests;

mod channel;
mod close_code;
mod codec;
mod command;
mod compression;
mod config;
mod connection;
mod error;
#[cfg(feature = "etf")]
mod etf;
mod event;
mod group;
mod heartbeat;
mod payload;
mod ratelimit;
mod session;
mod shard;
#[cfg(any(test, feature = "testing"))]
#[doc(hidden)]
pub mod testing;
#[cfg(test)]
mod tests;
mod tls;

use tokio::sync::{mpsc, watch};
use tokio::task::JoinHandle;
use tracing::Instrument;

use crate::channel::EventSender;

pub use channel::{GatewayEvents, ShardEvent, ShardEvents};
pub use codec::Encoding;
pub use command::{Command, GatewayHandle, GatewayHandleError, UpdateVoiceState};
pub use compression::Compression;
pub use config::{DEFAULT_URL, GatewayConfig};
pub use error::Error;
pub use event::{Dispatch, GatewayDisconnected, GatewayEvent};
pub use group::{ShardGroup, ShardGroupHandle, Sharding};

// The types for command contents, presence, and Intents live in oxicord-model (they are also used for receiving and REST,
// and are checked against the official docs there). They are used together with commands, so they are re-exported here too
pub use oxicord_model::{
    Activity, ActivityKind, Intents, RequestChannelInfo, RequestGuildMembers,
    RequestSoundboardSounds, Status, UpdatePresence,
};

pub use shard::{IdentifyLimiter, ShardError, ShardId, shard_for};

/// The length of the command queue. When it is full, [`GatewayHandle::send`] waits until there is room.
const COMMAND_QUEUE: usize = 64;

/// A started Gateway.
pub struct Gateway {
    /// The handle for sending commands. It can be cloned and handed out.
    /// The Gateway shuts down when all handles are dropped.
    pub handle: GatewayHandle,
    /// Received events.
    pub events: GatewayEvents,
    /// The Gateway task itself. When it ends because of an unrecoverable disconnect (an invalid token, etc.),
    /// it returns an [`Error`] (the close code and reason). It returns `Ok(())` when stopped normally.
    pub task: JoinHandle<Result<(), Error>>,
}

impl Gateway {
    /// Starts the Gateway task. Connecting starts in the background, and Ready arrives on `events`.
    #[must_use]
    pub fn spawn(config: GatewayConfig) -> Self {
        let (event_tx, events) = channel::channel();
        let (handle, run) = runner(config, EventSender::Single(event_tx));
        Self {
            handle,
            events: GatewayEvents(events),
            task: tokio::spawn(run),
        }
    }
}

/// Builds a single connection. Spawning the returned future starts it.
fn runner(
    config: GatewayConfig,
    events: EventSender,
) -> (
    GatewayHandle,
    impl Future<Output = Result<(), Error>> + Send + 'static,
) {
    let (command_tx, command_rx) = mpsc::channel(COMMAND_QUEUE);
    let (shutdown_tx, shutdown_rx) = watch::channel(false);
    let (latency_tx, latency_rx) = watch::channel(None);
    // For a shard, tag logs with the shard number
    let span = match config.shard {
        Some(shard) => tracing::info_span!("shard", id = shard.id()),
        None => tracing::Span::none(),
    };
    let runner = connection::Runner::new(config, events, command_rx, shutdown_rx, latency_tx);
    (
        GatewayHandle::new(command_tx, shutdown_tx, latency_rx),
        runner.run().instrument(span),
    )
}
