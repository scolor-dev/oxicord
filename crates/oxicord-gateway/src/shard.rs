//! Shard numbers, the formula choosing a shard from a guild, and Identify pacing.
//!
//! <https://discord.com/developers/docs/events/gateway#sharding>

use std::collections::HashMap;
use std::fmt;
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use oxicord_model::GuildId;
use tokio::time::Instant;

/// The minimum interval between Identifies (Discord's limit is once per 5 seconds for shards with the same key).
pub(crate) const IDENTIFY_INTERVAL: Duration = Duration::from_secs(5);

/// The sharding specification is invalid.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
#[non_exhaustive]
pub enum ShardError {
    /// The shard count is 0. It must be at least 1.
    #[error("the number of shards must be at least 1")]
    NoShards,
    /// The shard number is out of range for the count (numbers go from 0 to `total - 1`).
    #[error("shard {id} is out of range for {total} shards")]
    OutOfRange {
        /// The out-of-range shard number.
        id: u32,
        /// The shard count.
        total: u32,
    },
    /// The range of shards to run is empty.
    #[error("no shard to run")]
    EmptyRange,
    /// `max_concurrency` is 0. It must be at least 1.
    #[error("max_concurrency must be at least 1")]
    NoConcurrency,
}

/// A shard number and count (`shard: [id, total]` in Identify). The range is checked on creation.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ShardId {
    id: u32,
    total: u32,
}

impl ShardId {
    /// Creates the `id`-th (from 0) of `total` shards.
    pub const fn new(id: u32, total: u32) -> Result<Self, ShardError> {
        if total == 0 {
            return Err(ShardError::NoShards);
        }
        if id >= total {
            return Err(ShardError::OutOfRange { id, total });
        }
        Ok(Self { id, total })
    }

    /// Returns the shard number (from 0).
    #[must_use]
    pub const fn id(self) -> u32 {
        self.id
    }

    /// Returns the shard count.
    #[must_use]
    pub const fn total(self) -> u32 {
        self.total
    }
}

impl fmt::Display for ShardId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "[{}, {}]", self.id, self.total)
    }
}

/// Returns the number of the shard a guild's events arrive on: `(guild_id >> 22) % total`.
///
/// Things without a guild (DMs, etc., `None`) arrive on shard 0.
/// A `total` of 0 is treated as 1 (no division by 0).
#[must_use]
pub fn shard_for(guild_id: impl Into<Option<GuildId>>, total: u32) -> u32 {
    let Some(guild_id) = guild_id.into() else {
        return 0;
    };
    let shard = (guild_id.get() >> 22) % u64::from(total.max(1));
    // Smaller than total, so it fits in a u32
    u32::try_from(shard).expect("shard is smaller than total")
}

/// Paces Identify (starting a new session) across shards.
///
/// Discord allows only one Identify per 5 seconds for shards with the same `shard_id % max_concurrency`
/// (rate limit key). Shards with different keys can Identify at the same time.
/// Resume is not subject to this limit, so it does not go through here.
///
/// Clones share the same pacing. All Identifies of the same bot go through the same one.
/// When running multiple [`ShardGroup`](crate::ShardGroup)s or [`Gateway`](crate::Gateway)s in the same process,
/// hand out one via [`GatewayConfig::identify_limiter`](crate::GatewayConfig::identify_limiter).
/// No coordination happens across processes.
#[derive(Clone)]
pub struct IdentifyLimiter {
    inner: Arc<Inner>,
}

struct Inner {
    max_concurrency: u32,
    interval: Duration,
    /// For each key, the time when the next Identify is allowed.
    next: Mutex<HashMap<u32, Instant>>,
}

impl IdentifyLimiter {
    /// Creates a limiter from `session_start_limit.max_concurrency` of `GET /gateway/bot`.
    pub fn new(max_concurrency: u32) -> Result<Self, ShardError> {
        Self::with_interval(max_concurrency, IDENTIFY_INTERVAL)
    }

    pub(crate) fn with_interval(
        max_concurrency: u32,
        interval: Duration,
    ) -> Result<Self, ShardError> {
        if max_concurrency == 0 {
            return Err(ShardError::NoConcurrency);
        }
        Ok(Self {
            inner: Arc::new(Inner {
                max_concurrency,
                interval,
                next: Mutex::new(HashMap::new()),
            }),
        })
    }

    /// Returns how many can Identify at the same time (the value given on creation).
    #[must_use]
    pub fn max_concurrency(&self) -> u32 {
        self.inner.max_concurrency
    }

    /// Reserves and returns the time when shard `shard_id` may Identify.
    ///
    /// This is one interval after the previous reservation for the same key (or now, if free). The reservation
    /// stays even if nothing is sent at that time (e.g. the connection drops first). The interval only widens; the limit is never broken.
    pub(crate) fn reserve(&self, shard_id: u32) -> Instant {
        let key = shard_id % self.inner.max_concurrency;
        let now = Instant::now();
        let mut next = self
            .inner
            .next
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        let at = next.get(&key).map_or(now, |&t| t.max(now));
        next.insert(key, at + self.inner.interval);
        at
    }
}

impl fmt::Debug for IdentifyLimiter {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("IdentifyLimiter")
            .field("max_concurrency", &self.inner.max_concurrency)
            .field("interval", &self.inner.interval)
            .finish_non_exhaustive()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_shard_id() {
        let s = ShardId::new(1, 2).unwrap();
        assert_eq!((s.id(), s.total()), (1, 2));
        assert_eq!(s.to_string(), "[1, 2]");
        assert_eq!(ShardId::new(0, 0), Err(ShardError::NoShards));
        assert_eq!(
            ShardId::new(2, 2),
            Err(ShardError::OutOfRange { id: 2, total: 2 })
        );
    }

    #[test]
    fn routes_guilds_to_shards() {
        // (guild_id >> 22) % total
        let guild = |shard_bits: u64| GuildId::new((shard_bits << 22) | 0x3F_FFFF);
        assert_eq!(shard_for(guild(0), 2), 0);
        assert_eq!(shard_for(guild(1), 2), 1);
        assert_eq!(shard_for(guild(2), 2), 0);
        assert_eq!(shard_for(guild(7), 3), 1);
        // The lower 22 bits do not matter
        assert_eq!(shard_for(GuildId::new(1 << 22), 2), 1);
        assert_eq!(shard_for(GuildId::new((1 << 22) - 1), 2), 0);
        // A real ID
        let id = GuildId::new(197_038_439_483_310_086);
        assert_eq!(shard_for(id, 1), 0);
        assert_eq!(
            u64::from(shard_for(id, 16)),
            (197_038_439_483_310_086 >> 22) % 16
        );
        // Things without a guild (DMs, etc.) go to shard 0
        assert_eq!(shard_for(None, 4), 0);
        // No division by 0
        assert_eq!(shard_for(guild(5), 0), 0);
    }

    #[test]
    fn rejects_zero_concurrency() {
        assert_eq!(
            IdentifyLimiter::new(0).err(),
            Some(ShardError::NoConcurrency)
        );
        assert_eq!(IdentifyLimiter::new(16).unwrap().max_concurrency(), 16);
    }

    /// Same keys (`shard_id % max_concurrency`) are spaced apart; different keys pass at the same time.
    #[tokio::test(start_paused = true)]
    async fn schedules_identify_by_bucket() {
        let interval = Duration::from_secs(5);
        let limiter = IdentifyLimiter::with_interval(2, interval).unwrap();
        let start = Instant::now();
        // Shards 0 and 1 have different keys, so they pass now. 2 shares a key with 0, and 3 with 1, so 5 seconds later.
        // 4 shares a key with 0 and 2, so 10 seconds later
        let slots: Vec<Duration> = (0..5).map(|shard| limiter.reserve(shard) - start).collect();
        assert_eq!(
            slots,
            [
                Duration::ZERO,
                Duration::ZERO,
                interval,
                interval,
                interval * 2
            ]
        );

        // As time passes, keys without reservations pass immediately again
        tokio::time::advance(Duration::from_secs(20)).await;
        let now = Instant::now();
        assert_eq!(limiter.reserve(1), now);
        assert_eq!(limiter.reserve(1), now + interval);
        // At least 5 seconds have passed since key 0's last reservation (10 seconds), so it passes now
        assert_eq!(limiter.reserve(0), now);
    }

    /// With a single connection (`max_concurrency` of 1), every Identify is spaced 5 seconds apart.
    /// Clones share the same reservations.
    #[tokio::test(start_paused = true)]
    async fn single_bucket_is_shared_by_clones() {
        let interval = Duration::from_secs(5);
        let a = IdentifyLimiter::with_interval(1, interval).unwrap();
        let b = a.clone();
        let start = Instant::now();
        assert_eq!(a.reserve(0), start);
        assert_eq!(b.reserve(3), start + interval);
        tokio::time::advance(Duration::from_secs(1)).await;
        assert_eq!(a.reserve(0), start + interval * 2);
    }
}
