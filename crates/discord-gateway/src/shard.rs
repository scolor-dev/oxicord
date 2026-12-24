//! シャードの番号、サーバーからシャードを選ぶ式、Identify の間隔の調整。
//!
//! <https://discord.com/developers/docs/events/gateway#sharding>

use std::collections::HashMap;
use std::fmt;
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use discord_model::GuildId;
use tokio::time::Instant;

/// Identify どうしの最小間隔 (Discord の上限は、同じ鍵のシャードで 5 秒に 1 回)。
pub(crate) const IDENTIFY_INTERVAL: Duration = Duration::from_secs(5);

/// シャーディングの指定が正しくない。
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
#[non_exhaustive]
pub enum ShardError {
    /// シャードの数が 0。1 以上にする。
    #[error("the number of shards must be at least 1")]
    NoShards,
    /// シャードの番号が数の範囲にない (番号は 0 から `total - 1` まで)。
    #[error("shard {id} is out of range for {total} shards")]
    OutOfRange {
        /// 範囲にないシャードの番号。
        id: u32,
        /// シャードの数。
        total: u32,
    },
    /// 動かすシャードの範囲が空。
    #[error("no shard to run")]
    EmptyRange,
    /// `max_concurrency` が 0。1 以上にする。
    #[error("max_concurrency must be at least 1")]
    NoConcurrency,
}

/// シャードの番号と数 (Identify の `shard: [id, total]`)。作るときに範囲を確かめる。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ShardId {
    id: u32,
    total: u32,
}

impl ShardId {
    /// `total` 個のうち `id` 番目 (0 から)。
    pub const fn new(id: u32, total: u32) -> Result<Self, ShardError> {
        if total == 0 {
            return Err(ShardError::NoShards);
        }
        if id >= total {
            return Err(ShardError::OutOfRange { id, total });
        }
        Ok(Self { id, total })
    }

    /// シャードの番号 (0 から)。
    #[must_use]
    pub const fn id(self) -> u32 {
        self.id
    }

    /// シャードの数。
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

/// サーバーのイベントが届くシャードの番号: `(guild_id >> 22) % total`。
///
/// サーバーのないもの (DM など、`None`) はシャード 0 に届く。
/// `total` が 0 なら 1 として扱う (0 で割らない)。
#[must_use]
pub fn shard_for(guild_id: impl Into<Option<GuildId>>, total: u32) -> u32 {
    let Some(guild_id) = guild_id.into() else {
        return 0;
    };
    let shard = (guild_id.get() >> 22) % u64::from(total.max(1));
    // total より小さいので u32 に収まる
    u32::try_from(shard).expect("shard is smaller than total")
}

/// Identify (新しいセッションの開始) の間隔を、シャードどうしで調整する。
///
/// Discord は `shard_id % max_concurrency` (rate limit key) が同じシャードには、
/// 5 秒に 1 回しか Identify を許さない。鍵の違うシャードは同時に Identify できる。
/// Resume はこの制限を受けないので、ここは通さない。
///
/// Clone すると同じ調整を共有する。同じ bot の Identify はすべて同じものを通す。
/// 複数の [`ShardGroup`](crate::ShardGroup) や [`Gateway`](crate::Gateway) を同じプロセスで
/// 動かすときは、[`GatewayConfig::identify_limiter`](crate::GatewayConfig::identify_limiter) で
/// 1 つを配る。プロセスをまたいだ調整はしない。
#[derive(Clone)]
pub struct IdentifyLimiter {
    inner: Arc<Inner>,
}

struct Inner {
    max_concurrency: u32,
    interval: Duration,
    /// 鍵ごとの、次に Identify してよい時刻。
    next: Mutex<HashMap<u32, Instant>>,
}

impl IdentifyLimiter {
    /// `GET /gateway/bot` の `session_start_limit.max_concurrency` から作る。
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

    /// 同時に Identify できる数 (作るときに渡したもの)。
    #[must_use]
    pub fn max_concurrency(&self) -> u32 {
        self.inner.max_concurrency
    }

    /// シャード `shard_id` が Identify してよい時刻を予約して返す。
    ///
    /// 同じ鍵の前の予約から間隔を空けた時刻 (空いていれば今)。予約した時刻に送らなくても
    /// (その前に接続が切れても) 予約は残る。間隔が広がるだけで、制限は破らない。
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
        // 下位 22 ビットは関係ない
        assert_eq!(shard_for(GuildId::new(1 << 22), 2), 1);
        assert_eq!(shard_for(GuildId::new((1 << 22) - 1), 2), 0);
        // 実際の ID
        let id = GuildId::new(197_038_439_483_310_086);
        assert_eq!(shard_for(id, 1), 0);
        assert_eq!(
            u64::from(shard_for(id, 16)),
            (197_038_439_483_310_086 >> 22) % 16
        );
        // サーバーのないもの (DM など) はシャード 0
        assert_eq!(shard_for(None, 4), 0);
        // 0 で割らない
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

    /// 同じ鍵 (`shard_id % max_concurrency`) どうしは間隔を空け、違う鍵は同時に通す。
    #[tokio::test(start_paused = true)]
    async fn schedules_identify_by_bucket() {
        let interval = Duration::from_secs(5);
        let limiter = IdentifyLimiter::with_interval(2, interval).unwrap();
        let start = Instant::now();
        // シャード 0, 1 は鍵が違うので今すぐ。2 は 0 と、3 は 1 と同じ鍵なので 5 秒後。
        // 4 は 0, 2 と同じ鍵なので 10 秒後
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

        // 時間がたてば、予約のない鍵はまた今すぐ通る
        tokio::time::advance(Duration::from_secs(20)).await;
        let now = Instant::now();
        assert_eq!(limiter.reserve(1), now);
        assert_eq!(limiter.reserve(1), now + interval);
        // 鍵 0 の最後の予約 (10 秒) から 5 秒以上たっているので今すぐ
        assert_eq!(limiter.reserve(0), now);
    }

    /// 1 つの接続 (`max_concurrency` が 1) では、どの Identify も 5 秒あける。
    /// Clone は同じ予約を共有する。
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
