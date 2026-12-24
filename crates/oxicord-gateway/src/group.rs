//! Runs multiple shards together.
//!
//! Each shard is an ordinary Gateway connection (each reconnects on its own and has separate
//! compression state); the group only does the following.
//! - Paces Identify for all shards with one [`IdentifyLimiter`].
//! - Merges events into one receiver ([`ShardEvents`]), tagged with the shard number.
//! - Sends commands to the shard chosen from the guild ID ([`ShardGroupHandle`]).
//! - When any shard stops unrecoverably, stops the other shards too.

use std::collections::BTreeMap;
use std::ops::Range;
use std::sync::Arc;

use oxicord_model::{GuildId, RequestGuildMembers, RequestSoundboardSounds, UpdatePresence};
use tokio::task::{JoinHandle, JoinSet};

use crate::channel::{self, EventSender, ShardEvents};
use crate::command::{Command, GatewayHandle, GatewayHandleError, Stopper, UpdateVoiceState};
use crate::config::GatewayConfig;
use crate::error::Error;
use crate::shard::{IdentifyLimiter, ShardError, ShardId, shard_for};

/// Which shards to run, and how many.
///
/// ```
/// use oxicord_gateway::Sharding;
///
/// // Two shards. If max_concurrency from `GET /gateway/bot` is 1, Identifies are spaced 5 seconds apart
/// let sharding = Sharding::new(2).max_concurrency(1);
/// assert!(sharding.validate().is_ok());
/// assert!(Sharding::new(0).validate().is_err());
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Sharding {
    total: u32,
    ids: Option<Range<u32>>,
    max_concurrency: u32,
}

impl Sharding {
    /// Runs all `total` shards, with a `max_concurrency` of 1.
    #[must_use]
    pub fn new(total: u32) -> Self {
        Self {
            total,
            ids: None,
            max_concurrency: 1,
        }
    }

    /// Sets how many can Identify at the same time (`session_start_limit.max_concurrency`
    /// from `GET /gateway/bot`). The default is 1.
    ///
    /// When [`GatewayConfig::identify_limiter`] is given, it takes precedence
    /// (this value is unused, and [`ShardGroup::spawn`] does not fail even if it is 0).
    #[must_use]
    pub fn max_concurrency(mut self, max_concurrency: u32) -> Self {
        self.max_concurrency = max_concurrency;
        self
    }

    /// Narrows the shards to run to a subset (when the rest run in other processes). The default is all.
    #[must_use]
    pub fn ids(mut self, ids: Range<u32>) -> Self {
        self.ids = Some(ids);
        self
    }

    /// Returns the shard count.
    #[must_use]
    pub fn total(&self) -> u32 {
        self.total
    }

    /// Checks whether the specification is valid. [`ShardGroup::spawn`] checks the same
    /// (except that when [`GatewayConfig::identify_limiter`] is given, `max_concurrency` is
    /// unused and therefore not checked).
    pub fn validate(&self) -> Result<(), ShardError> {
        self.checked_ids()?;
        if self.max_concurrency == 0 {
            return Err(ShardError::NoConcurrency);
        }
        Ok(())
    }

    /// Checks and returns the numbers of the shards to run (does not look at `max_concurrency`).
    fn checked_ids(&self) -> Result<Range<u32>, ShardError> {
        if self.total == 0 {
            return Err(ShardError::NoShards);
        }
        let ids = self.ids.clone().unwrap_or(0..self.total);
        if ids.is_empty() {
            return Err(ShardError::EmptyRange);
        }
        if ids.end > self.total {
            return Err(ShardError::OutOfRange {
                id: ids.end - 1,
                total: self.total,
            });
        }
        Ok(ids)
    }
}

/// A group of started shards.
pub struct ShardGroup {
    /// The handle for sending commands. It can be cloned and handed out.
    /// The shards shut down when all handles (including those of each shard) are dropped.
    pub handle: ShardGroupHandle,
    /// Received events from all shards.
    pub events: ShardEvents,
    /// The task watching all shards. When any shard ends because of an unrecoverable disconnect,
    /// it stops the other shards and then returns the first [`Error`] ([`Error::shard`] tells which
    /// shard). It returns `Ok(())` when all stopped normally.
    pub task: JoinHandle<Result<(), Error>>,
}

impl ShardGroup {
    /// Starts the shards. Connecting starts in the background, and each shard's Ready arrives on `events`.
    ///
    /// `config` is shared by all shards (only the shard number is swapped).
    /// Identify is paced with an [`IdentifyLimiter`], so even with many shards, not too many
    /// Identify at once.
    pub fn spawn(config: GatewayConfig, sharding: Sharding) -> Result<Self, ShardError> {
        let ids = sharding.checked_ids()?;
        // If max_concurrency is 0, this gives ShardError::NoConcurrency
        let limiter = match &config.identify_limiter {
            Some(limiter) => limiter.clone(),
            None => IdentifyLimiter::with_interval(
                sharding.max_concurrency,
                config.timings.identify_interval,
            )?,
        };

        let (tx, rx) = channel::channel();
        let mut runners = JoinSet::new();
        let mut handles = Vec::with_capacity(ids.len());
        for id in ids.clone() {
            let config = config
                .clone()
                .shard(ShardId::new(id, sharding.total)?)
                .identify_limiter(limiter.clone());
            let events = EventSender::Shard { id, tx: tx.clone() };
            let (handle, run) = crate::runner(config, events);
            runners.spawn(run);
            handles.push(handle);
        }
        let stoppers = handles.iter().map(GatewayHandle::stopper).collect();
        let task = tokio::spawn(supervise(runners, stoppers));
        Ok(Self {
            handle: ShardGroupHandle {
                total: sharding.total,
                first: ids.start,
                shards: handles.into(),
            },
            events: ShardEvents(rx),
            task,
        })
    }
}

/// Waits for the shard tasks to end. If one stops unrecoverably, stops the others too.
async fn supervise(
    mut runners: JoinSet<Result<(), Error>>,
    stoppers: Vec<Stopper>,
) -> Result<(), Error> {
    let mut failed = None;
    while let Some(joined) = runners.join_next().await {
        match joined {
            Ok(Ok(())) => {}
            Ok(Err(e)) => {
                if failed.is_none() {
                    tracing::error!(
                        error = &e as &dyn std::error::Error,
                        "a shard stopped; stopping the other shards"
                    );
                    for stopper in &stoppers {
                        stopper.shutdown();
                    }
                    failed = Some(e);
                }
            }
            // A shard panic becomes this task's panic as is (same as with a single connection)
            Err(e) if e.is_panic() => std::panic::resume_unwind(e.into_panic()),
            Err(_) => {}
        }
    }
    failed.map_or(Ok(()), Err)
}

/// A handle that sends commands to shards. It can be cloned and handed out.
///
/// Commands for a guild (Voice State Update, Request Guild Members, etc.) are sent to
/// the shard that guild's events arrive on (`(guild_id >> 22) % total`)
/// (Discord does not accept them on other shards).
#[derive(Debug, Clone)]
pub struct ShardGroupHandle {
    total: u32,
    /// The shard number of `shards[0]`.
    first: u32,
    shards: Arc<[GatewayHandle]>,
}

impl ShardGroupHandle {
    /// Returns the shard count (including those run in other processes).
    #[must_use]
    pub fn total(&self) -> u32 {
        self.total
    }

    /// Returns the numbers of the shards run by this group.
    #[must_use]
    pub fn ids(&self) -> Range<u32> {
        // The length was built from a u32 range, so it fits
        let len = u32::try_from(self.shards.len()).expect("shard count fits in u32");
        self.first..self.first + len
    }

    /// Selects a shard by number. Returns `None` if this group does not run it.
    #[must_use]
    pub fn shard(&self, id: u32) -> Option<&GatewayHandle> {
        let index = usize::try_from(id.checked_sub(self.first)?).ok()?;
        self.shards.get(index)
    }

    /// Returns the running shards in order, together with their numbers.
    pub fn iter(&self) -> impl Iterator<Item = (u32, &GatewayHandle)> {
        self.ids().zip(self.shards.iter())
    }

    /// Returns the number of the shard a guild's events arrive on. Things without a guild (DMs, etc.) get 0.
    #[must_use]
    pub fn shard_for(&self, guild_id: impl Into<Option<GuildId>>) -> u32 {
        shard_for(guild_id, self.total)
    }

    /// Returns the shard a guild's events arrive on, or `None` if this group does not run it.
    #[must_use]
    pub fn for_guild(&self, guild_id: impl Into<Option<GuildId>>) -> Option<&GatewayHandle> {
        self.shard(self.shard_for(guild_id))
    }

    fn route(&self, guild_id: GuildId) -> Result<&GatewayHandle, GatewayHandleError> {
        let id = self.shard_for(guild_id);
        self.shard(id)
            .ok_or(GatewayHandleError::ShardNotRunning(id))
    }

    /// Sends a command to the shard it should go to.
    ///
    /// - Commands for a guild: to that guild's shard.
    /// - Request Soundboard Sounds: guilds are split by shard and sent to each.
    /// - Update Presence: to all shards (presence is per shard).
    ///
    /// If a target shard is not running, returns [`GatewayHandleError::ShardNotRunning`]
    /// (nothing is sent).
    /// Commands sent to multiple shards (Update Presence and Request Soundboard Sounds) are still
    /// sent to the rest even if some shards have stopped, and the error of the first failing shard
    /// ([`GatewayHandleError::Closed`]) is returned.
    pub async fn send(&self, command: Command) -> Result<(), GatewayHandleError> {
        match command {
            Command::UpdatePresence(presence) => self.update_presence(presence).await,
            Command::UpdateVoiceState(update) => self.update_voice_state(update).await,
            Command::RequestGuildMembers(request) => self.request_guild_members(request).await,
            Command::RequestChannelInfo(request) => {
                self.route(request.guild_id)?
                    .send(Command::RequestChannelInfo(request))
                    .await
            }
            Command::RequestSoundboardSounds(request) => {
                let mut by_shard: BTreeMap<u32, Vec<GuildId>> = BTreeMap::new();
                for guild_id in request.guild_ids {
                    by_shard
                        .entry(self.shard_for(guild_id))
                        .or_default()
                        .push(guild_id);
                }
                // Check every target first (so it never fails after sending partway)
                if let Some(&id) = by_shard.keys().find(|&&id| self.shard(id).is_none()) {
                    return Err(GatewayHandleError::ShardNotRunning(id));
                }
                let mut result = Ok(());
                for (id, guild_ids) in by_shard {
                    let command =
                        Command::RequestSoundboardSounds(RequestSoundboardSounds { guild_ids });
                    let sent = self.shard(id).expect("checked above").send(command).await;
                    if result.is_ok() {
                        result = sent;
                    }
                }
                result
            }
        }
    }

    /// Changes the presence of all shards.
    ///
    /// Still sent to the rest even if some shards have stopped, and the error of the first failing shard
    /// ([`GatewayHandleError::Closed`]) is returned.
    pub async fn update_presence(
        &self,
        presence: UpdatePresence,
    ) -> Result<(), GatewayHandleError> {
        let mut result = Ok(());
        for (_, shard) in self.iter() {
            let sent = shard.update_presence(presence.clone()).await;
            if result.is_ok() {
                result = sent;
            }
        }
        result
    }

    /// Joins, moves between, or leaves voice channels. Sent to the guild's shard.
    pub async fn update_voice_state(
        &self,
        update: UpdateVoiceState,
    ) -> Result<(), GatewayHandleError> {
        self.route(update.guild_id)?
            .update_voice_state(update)
            .await
    }

    /// Requests guild members. Sent to the guild's shard.
    pub async fn request_guild_members(
        &self,
        request: RequestGuildMembers,
    ) -> Result<(), GatewayHandleError> {
        self.route(request.guild_id)?
            .request_guild_members(request)
            .await
    }

    /// Closes all shards gracefully and ends them. To stop just one, select it with
    /// [`shard`](Self::shard) and call [`GatewayHandle::shutdown`].
    pub fn shutdown(&self) {
        for shard in self.shards.iter() {
            shard.shutdown();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_sharding() {
        assert_eq!(Sharding::new(2).checked_ids(), Ok(0..2));
        // max_concurrency is unused when identify_limiter is given, so the number check ignores it
        assert_eq!(Sharding::new(2).max_concurrency(0).checked_ids(), Ok(0..2));
        assert_eq!(Sharding::new(4).ids(2..4).checked_ids(), Ok(2..4));
        assert_eq!(Sharding::new(0).validate(), Err(ShardError::NoShards));
        assert_eq!(
            Sharding::new(2).max_concurrency(0).validate(),
            Err(ShardError::NoConcurrency)
        );
        assert_eq!(
            Sharding::new(2).ids(1..1).validate(),
            Err(ShardError::EmptyRange)
        );
        assert_eq!(
            Sharding::new(2).ids(1..3).validate(),
            Err(ShardError::OutOfRange { id: 2, total: 2 })
        );
    }
}
