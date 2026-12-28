//! The facade through which an app works with a Discord bot.
//!
//! The app deals with everything Discord-related only through this crate and does not
//! touch the lower crates (oxicord-gateway / oxicord-rest / oxicord-voice) directly.
//!
//! # Responsibilities
//! - Starting the bot: takes the token and intents, then builds and connects the lower crates.
//! - Providing the interface the app sees: receiving events, REST operations, joining voice
//!   channels. Events are turned into oxicord-model types ([`DispatchEvent`]) when received,
//!   then handed over.
//! - Bundling the steps that cannot be done without spanning several lower crates.
//!   Example: joining a voice channel = send Voice State Update to the Gateway →
//!   wait until both `VOICE_STATE_UPDATE` and `VOICE_SERVER_UPDATE` have arrived →
//!   hand them to oxicord-voice and connect.
//! - Deciding the number of shards: from the [`Shards`] setting, the recommended number from
//!   `GET /gateway/bot` and `max_concurrency`, then starting the oxicord-gateway shards together.
//!   Commands aimed at a guild (joining or leaving a voice channel, etc.) are sent to that
//!   guild's shard.
//!
//! # Out of scope
//! - The protocols themselves. Connecting, heartbeats, rate limits, encryption, etc. are the
//!   lower crates' job.
//! - Deciding what the bot does. Which commands to answer and how, whose messages to react
//!   to, etc. are the app's job.
//! - Holding state or caches. The app keeps whatever it needs.
//! - Rewording the lower crates' types. oxicord-model types are exposed as they are.
//!
//! # Criteria for adding something here
//! Add only what fits one of the following.
//! 1. Something the app needs to work with the bot, which hides the lower crates from the app.
//! 2. Steps that span several lower crates.
//!
//! Anything else goes in a lower crate or in the app.
//!
//! # Voice channels
//! With the `voice` feature (on by default), [`Discord::join`] joins a voice channel. It sends Voice State Update to the Gateway, waits until
//! its own `VOICE_STATE_UPDATE` and `VOICE_SERVER_UPDATE` have both arrived, then connects with
//! oxicord-voice. The returned [`Voice`] sends and receives audio (Opus). If the voice server
//! changes after connecting (`VOICE_SERVER_UPDATE` arrives again), the connection is told and
//! reconnects. [`Discord::leave`] leaves.
//!
//! Events are received by a background task and then passed to [`Events`], so awaiting `join`
//! while handling an event does not block.
//!
//! # Shards
//! The default is a single connection ([`Shards::Single`]). [`Builder::shards`] chooses
//! [`Shards::Fixed`] (a set number) or [`Shards::Recommended`] (the number Discord recommends).
//! Identify is spaced out to match `max_concurrency`, so startup proceeds gradually
//! (5 seconds per shard if `max_concurrency` is 1).
//!
//! - Events from all shards arrive in one [`Events`]. [`Events::recv_with_shard`] tells which
//!   shard each came from. `Ready` / `Resumed` / `Disconnected` are per shard.
//! - [`Discord::join`] / [`Discord::leave`] send to that guild's shard. Other commands are sent
//!   with [`Discord::shards`] (which picks the destination) or [`Discord::gateway_for`].
//! - [`Discord::gateway`] is shard 0 (the shard that receives events without a guild, such as DMs).
//!
//! # Gateway transport
//! [`Builder::compression`] selects transport compression (zlib-stream / zstd-stream), and
//! [`Builder::encoding`] selects the payload format (JSON / ETF). Whichever is chosen, the events
//! that arrive are the same. Payload compression (Identify's `compress`) is not supported.
//!
//! # Features
//! All are on by default. Each passes through to the lower crates; turn off what is
//! unused with `default-features = false`.
//! - `voice`: joining voice channels ([`Discord::join`] / [`Discord::leave`] and the
//!   oxicord-voice types). Without it, oxicord-voice and its dependencies are not built.
//! - `zlib-stream` / `zstd-stream`: the transport compressions of [`Compression`].
//! - `etf`: [`Encoding::Etf`].
//! - `aws-lc-rs`: the rustls crypto provider used by TLS. It is installed as the process-wide
//!   default on start, unless one is installed already (whoever installs first wins). To use
//!   another provider (such as ring), turn it off and install that one with
//!   `rustls::crypto::CryptoProvider::install_default` before starting (otherwise
//!   [`Builder::start`] fails with [`StartError::Build`]).
//! - `oauth2`: the `OAuth2` token URL endpoints in [`endpoints`]
//!   (`CreateOauth2Token`, `RevokeOauth2Token`).
//!
//! # Usage
//! ```no_run
//! # async fn f() -> Result<(), Box<dyn std::error::Error>> {
//! use oxicord::{DispatchEvent, Event, Intents, endpoints::GetMyUser};
//!
//! let oxicord::Bot { discord, mut events, task } = oxicord::builder("token")
//!     .intents(Intents::GUILDS | Intents::GUILD_MESSAGES | Intents::MESSAGE_CONTENT)
//!     .start()
//!     .await?;
//!
//! while let Some(event) = events.recv().await {
//!     match event {
//!         Event::Ready(ready) => {
//!             let me = discord.rest().send(&GetMyUser).await?;
//!             println!("{} / {}", ready.user.username, me.id);
//!         }
//!         Event::Dispatch(DispatchEvent::MessageCreate(message)) => {
//!             println!("{}: {}", message.author.username, message.content);
//!             discord.shutdown();
//!         }
//!         _ => {}
//!     }
//! }
//! task.await??;
//! # Ok(()) }
//! ```
//!
//! To use two shards, just set the number at startup:
//! ```no_run
//! # async fn f() -> Result<(), Box<dyn std::error::Error>> {
//! use oxicord::{Event, Shards};
//!
//! let oxicord::Bot { discord, mut events, task } = oxicord::builder("token")
//!     .shards(Shards::Fixed(2))
//!     .start()
//!     .await?;
//! while let Some(e) = events.recv_with_shard().await {
//!     if let Event::Ready(_) = e.event {
//!         println!("shard {} is ready", e.shard);
//!     }
//! }
//! # discord.shutdown();
//! task.await??;
//! # Ok(()) }
//! ```

#![doc(
    html_logo_url = "https://raw.githubusercontent.com/scolor-dev/oxicord/main/assets/oxicord.svg",
    html_favicon_url = "https://raw.githubusercontent.com/scolor-dev/oxicord/main/assets/oxicord.svg"
)]
#![warn(missing_docs)]
// The crate docs link to the voice and transport items, which are absent without their features
#![cfg_attr(
    not(all(
        feature = "voice",
        feature = "zlib-stream",
        feature = "zstd-stream",
        feature = "etf"
    )),
    allow(rustdoc::broken_intra_doc_links)
)]

// Compiles the examples in the README files as doctests.
#[cfg(doctest)]
#[doc = include_str!("../README.md")]
#[doc = include_str!("../README.ja.md")]
struct ReadmeDoctests;

use std::fmt;
use std::sync::Arc;
use std::sync::atomic::AtomicUsize;
use std::time::Duration;

use oxicord_gateway::{GatewayConfig, ShardGroup, Sharding};
#[cfg(feature = "voice")]
use oxicord_model::ChannelId;
use oxicord_model::{GuildId, Token};
use oxicord_rest::endpoints::GetBotGateway;
use tokio::sync::mpsc;
use tokio::task::JoinHandle;

mod event;
#[cfg(feature = "voice")]
mod voice;

pub use event::{Event, Events, ShardEvent, Undecodable};
pub use oxicord_gateway::{
    Activity, ActivityKind, Command, Compression, Dispatch, Encoding, Error as GatewayError,
    GatewayDisconnected, GatewayHandle, GatewayHandleError, Intents, RequestChannelInfo,
    RequestGuildMembers, RequestSoundboardSounds, ShardError, ShardGroupHandle, Status,
    UpdatePresence, UpdateVoiceState, shard_for,
};
pub use oxicord_model as model;

// The event types live in model, but they are written in every match, so they are also
// available from here
pub use oxicord_model::{DispatchEvent, DispatchEventName};

#[cfg(feature = "voice")]
pub use voice::JoinError;
// The voice connection exposes the oxicord-voice types as they are
#[cfg(feature = "voice")]
pub use oxicord_voice::{
    Error as VoiceError, Voice, VoiceAudio, VoiceClientDisconnect, VoiceClientsConnect,
    VoiceDaveProtocolChanged, VoiceDisconnected, VoiceEvent, VoiceEvents, VoiceHandle,
    VoiceHandleError, VoiceSessionReady, VoiceSpeaking,
};
// Endpoints live only in oxicord-rest (every operation on Discord goes through it).
// So Route / Body / Auth are not exported. Request is exported so that it can be written
// in the bounds of functions that take an endpoint
pub use oxicord_rest::{
    BuildError as RestBuildError, Error as RestError, Request, Rest, StatusCode, endpoints,
};

/// Warns when the remaining identifies fall below "this many per shard".
///
/// Each reconnection that starts over from Identify uses one, so this aims to leave room for a
/// few reconnections per shard (the value has no firm basis).
const IDENTIFIES_PER_SHARD_TO_KEEP: u32 = 10;
/// Also warns when the remaining identifies fall below "one in this many" of the daily total.
const IDENTIFY_LIMIT_FRACTION_TO_KEEP: u32 = 10;

/// Starts preparing to start the bot.
#[must_use]
pub fn builder(token: impl Into<Token>) -> Builder {
    Builder {
        token: token.into(),
        intents: Intents::GUILDS,
        presence: None,
        compression: Compression::None,
        encoding: Encoding::Json,
        shards: Shards::Single,
        api_base: None,
    }
}

/// How many shards to use.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
#[non_exhaustive]
pub enum Shards {
    /// A single connection (no sharding). The default.
    #[default]
    Single,
    /// A set number (1 or more). It may exceed Discord's recommendation.
    Fixed(u32),
    /// The number Discord recommends (`shards` from `GET /gateway/bot`).
    Recommended,
}

/// Startup settings.
pub struct Builder {
    token: Token,
    intents: Intents,
    presence: Option<UpdatePresence>,
    compression: Compression,
    encoding: Encoding,
    shards: Shards,
    /// The REST base URL (for tests).
    api_base: Option<String>,
}

impl fmt::Debug for Builder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Builder")
            .field("token", &self.token)
            .field("intents", &self.intents)
            .field("presence", &self.presence)
            .field("compression", &self.compression)
            .field("encoding", &self.encoding)
            .field("shards", &self.shards)
            .finish_non_exhaustive()
    }
}

impl Builder {
    /// The kinds of events to receive (only GUILDS by default).
    #[must_use]
    pub fn intents(mut self, intents: Intents) -> Self {
        self.intents = intents;
        self
    }

    /// The presence when connecting.
    #[must_use]
    pub fn presence(mut self, presence: UpdatePresence) -> Self {
        self.presence = Some(presence);
        self
    }

    /// Gateway transport compression (no compression by default). Reduces incoming traffic.
    #[must_use]
    pub fn compression(mut self, compression: Compression) -> Self {
        self.compression = compression;
        self
    }

    /// The Gateway payload format (JSON by default). [`Encoding::Etf`] exchanges ETF.
    ///
    /// Either way, the events that arrive ([`Event`]) are the same. It can be combined with
    /// compression ([`compression`](Self::compression)) and shards.
    #[must_use]
    pub fn encoding(mut self, encoding: Encoding) -> Self {
        self.encoding = encoding;
        self
    }

    /// The number of shards (a single connection by default).
    #[must_use]
    pub fn shards(mut self, shards: Shards) -> Self {
        self.shards = shards;
        self
    }

    /// Starts the bot.
    ///
    /// Checks the Gateway URL, the recommended number of shards and the remaining identifies
    /// over REST, then starts the Gateway (shards). An invalid token fails here (found out before
    /// starting the Gateway and being disconnected with 4004).
    pub async fn start(self) -> Result<Bot, StartError> {
        // Return errors that can be found before calling REST first
        if let Shards::Fixed(n) = self.shards {
            Sharding::new(n).validate().map_err(StartError::Shards)?;
        }
        let rest = match &self.api_base {
            Some(base) => Rest::with_base(self.token.clone(), base.clone()),
            None => Rest::new(self.token.clone()),
        }
        .map_err(|e| match e {
            RestBuildError::InvalidToken => StartError::InvalidToken,
            other => StartError::Build(other),
        })?;

        let info = rest.send(&GetBotGateway).await.map_err(|e| {
            if e.is_unauthorized() {
                StartError::InvalidToken
            } else {
                StartError::Rest(e)
            }
        })?;
        let limit = &info.session_start_limit;
        let shards = match self.shards {
            Shards::Single => 1,
            Shards::Fixed(n) => n,
            // Run at least one even if 0 is returned
            Shards::Recommended => info.shards.max(1),
        };
        tracing::info!(
            remaining = limit.remaining,
            total = limit.total,
            max_concurrency = limit.max_concurrency,
            recommended_shards = info.shards,
            shards,
            "identify limit"
        );
        // Startup alone identifies once per shard. If there are not enough, they would run out
        // partway, so do not start (identifying after they run out can reset the token)
        if limit.remaining < shards {
            return Err(StartError::SessionLimit {
                resets_in: Duration::from_millis(limit.reset_after),
            });
        }
        // Reconnections (starting over from Identify) also use them, so report when few are left
        let low = shards
            .saturating_mul(IDENTIFIES_PER_SHARD_TO_KEEP)
            .max(limit.total / IDENTIFY_LIMIT_FRACTION_TO_KEEP);
        if limit.remaining < low {
            tracing::warn!(
                remaining = limit.remaining,
                total = limit.total,
                resets_in = ?Duration::from_millis(limit.reset_after),
                "few identifies are left"
            );
        }
        if shards < info.shards {
            tracing::warn!(
                recommended = info.shards,
                shards,
                "running fewer shards than Discord recommends"
            );
        }
        // Treat 0 as 1 (Identify is impossible with 0)
        let sharding = Sharding::new(shards).max_concurrency(limit.max_concurrency.max(1));

        let mut config = GatewayConfig::new(self.token, self.intents)
            .url(info.url)
            .compression(self.compression)
            .encoding(self.encoding);
        if let Some(presence) = self.presence {
            config = config.presence(presence);
        }
        let ShardGroup {
            handle,
            events,
            task,
        } = ShardGroup::spawn(config, sharding).map_err(StartError::Shards)?;

        #[cfg(feature = "voice")]
        let voice = Arc::new(voice::VoiceRouter::new());
        let (tx, rx) = mpsc::unbounded_channel();
        let backlog = Arc::new(AtomicUsize::new(0));
        tokio::spawn(event::pump(
            events,
            tx,
            backlog.clone(),
            #[cfg(feature = "voice")]
            voice.clone(),
        ));

        Ok(Bot {
            discord: Discord {
                rest,
                shards: handle,
                #[cfg(feature = "voice")]
                voice,
            },
            events: Events::new(rx, backlog),
            task,
        })
    }
}

/// A started bot.
pub struct Bot {
    /// The handle for operating on Discord. Can be cloned and passed around.
    pub discord: Discord,
    /// Events from the Gateway (from all shards).
    pub events: Events,
    /// The Gateway task. Returns `Err` when it ends on an unrecoverable disconnection (invalid
    /// token, disallowed intents, etc.). With shards, if any one of them does, the others are
    /// stopped too and `Err` is returned ([`GatewayError::shard`] tells which shard).
    /// Returns `Ok(())` when shut down normally.
    pub task: JoinHandle<Result<(), GatewayError>>,
}

/// The handle for operating on Discord. Cloning is cheap.
#[derive(Clone)]
pub struct Discord {
    rest: Rest,
    shards: ShardGroupHandle,
    #[cfg(feature = "voice")]
    voice: Arc<voice::VoiceRouter>,
}

impl fmt::Debug for Discord {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Discord")
            .field("rest", &self.rest)
            .field("shards", &self.shards)
            .finish_non_exhaustive()
    }
}

impl Discord {
    /// The REST API. Used as `discord.rest().send(&endpoints::…)`.
    #[must_use]
    pub fn rest(&self) -> &Rest {
        &self.rest
    }

    /// Commands to shard 0 (presence, joining or leaving voice channels, etc.).
    ///
    /// With a single connection this is all that is needed. With shards, send commands aimed at
    /// a guild with [`gateway_for`](Self::gateway_for) or [`shards`](Self::shards)
    /// (Discord does not accept them on another shard).
    #[must_use]
    pub fn gateway(&self) -> &GatewayHandle {
        self.shards.shard(0).expect("oxicord runs every shard id")
    }

    /// Commands to the shard that receives the guild's events. Without a guild (`None`), shard 0.
    #[must_use]
    pub fn gateway_for(&self, guild_id: impl Into<Option<GuildId>>) -> &GatewayHandle {
        self.shards
            .for_guild(guild_id)
            .expect("oxicord runs every shard id")
    }

    /// All shards. [`ShardGroupHandle::send`] picks the destination of a command and sends it
    /// (presence goes to every shard).
    #[must_use]
    pub fn shards(&self) -> &ShardGroupHandle {
        &self.shards
    }

    /// Joins a voice channel (the `voice` feature). If already in a voice channel of the same guild, that connection is
    /// closed and the channel is joined again.
    ///
    /// Waits until Discord assigns a voice server (up to 10 seconds), then starts connecting and
    /// returns. It is not yet connected when this returns; [`VoiceEvent::Ready`] arrives once it
    /// is.
    /// If the connection task ends unrecoverably (kicked, etc.), call `join` again to rejoin.
    #[cfg(feature = "voice")]
    pub async fn join(&self, guild_id: GuildId, channel_id: ChannelId) -> Result<Voice, JoinError> {
        self.voice
            .join(
                self.gateway_for(guild_id),
                guild_id,
                channel_id,
                voice::JOIN_TIMEOUT,
            )
            .await
    }

    /// Leaves the voice channel (closes the connection and sends Voice State Update to the
    /// Gateway). The `voice` feature.
    #[cfg(feature = "voice")]
    pub async fn leave(&self, guild_id: GuildId) -> Result<(), GatewayHandleError> {
        self.voice.leave(self.gateway_for(guild_id), guild_id).await
    }

    /// Closes the Gateway (all shards) normally. `Bot::task` ends with `Ok(())`.
    pub fn shutdown(&self) {
        self.shards.shutdown();
    }
}

/// Why the bot could not start.
///
/// The display describes only this layer; follow the underlying error with `source()`.
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum StartError {
    /// The token is invalid. It contains characters that cannot go in an HTTP header (control
    /// characters such as newlines), or Discord rejected it (401).
    #[error("the token is invalid")]
    InvalidToken,
    /// The REST HTTP client could not be created (TLS initialization failed, etc.).
    /// Unrelated to the token.
    #[error("failed to set up the REST client")]
    Build(#[source] RestBuildError),
    /// The remaining identifies (per 24 hours) are fewer than the number of shards to start.
    #[error("identify limit is exhausted; it resets in {resets_in:?}")]
    SessionLimit {
        /// The time until the remaining count resets.
        resets_in: Duration,
    },
    /// The shard setting is invalid (the number is 0, etc.).
    #[error("invalid sharding")]
    Shards(#[source] ShardError),
    /// The check over REST failed.
    #[error("failed to fetch gateway info")]
    Rest(#[source] RestError),
}

#[cfg(test)]
mod tests;
