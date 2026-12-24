//! Discord rate limits.
//!
//! - Per bucket: the response headers (`X-RateLimit-*`) tell the remaining count and reset time;
//!   when exhausted, wait until the reset. Requests to the same bucket are sent one at a time
//!   (the remaining count is unknown until the headers are seen).
//! - Global: requests with the bot token are limited to 50 per second in total.
//!   On a global 429, everything stops for the indicated time.
//! - Invalid requests: more than 10,000 401 / 403 / 429 responses in 10 minutes gets the IP banned.
//!   Sending stops on our side before that.

use std::collections::{HashMap, VecDeque};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use reqwest::StatusCode;
use reqwest::header::HeaderMap;
use serde::Deserialize;
use tokio::sync::{Mutex as AsyncMutex, OwnedMutexGuard};
use tokio::time::{Instant, sleep_until};

use crate::{Auth, Error, Route};

const GLOBAL_PER_SECOND: usize = 50;
const GLOBAL_WINDOW: Duration = Duration::from_secs(1);
const INVALID_WINDOW: Duration = Duration::from_secs(600);
/// Discord's limit is 10,000. Stop with some margin.
const INVALID_LIMIT: u32 = 8_000;
/// When the number of buckets exceeds this, discard buckets no longer in use. Categories grow
/// per major parameter (channel or interaction), so without discarding they grow forever.
const PRUNE_THRESHOLD: usize = 1024;
/// Log a warning each time the invalid request count reaches a multiple of this.
const INVALID_WARN_EVERY: u32 = 1000;
/// How long to wait when the remaining count is 0 but no reset time was given.
const MISSING_RESET_AFTER: Duration = Duration::from_secs(1);
/// How long to wait when a 429 did not say how long to wait.
const MISSING_RETRY_AFTER: Duration = Duration::from_secs(1);

/// The response headers used for rate limits.
mod header {
    pub(super) const BUCKET: &str = "x-ratelimit-bucket";
    pub(super) const REMAINING: &str = "x-ratelimit-remaining";
    pub(super) const RESET_AFTER: &str = "x-ratelimit-reset-after";
    pub(super) const SCOPE: &str = "x-ratelimit-scope";
    pub(super) const GLOBAL: &str = "x-ratelimit-global";
    pub(super) const RETRY_AFTER: &str = "retry-after";
}

#[derive(Default)]
pub(crate) struct RateLimiter {
    /// All state is guarded by one Mutex (every access is brief).
    state: Mutex<State>,
}

#[derive(Default)]
struct State {
    buckets: Buckets,
    global: GlobalWindow,
    invalid: InvalidCounter,
}

type SharedBucket = Arc<AsyncMutex<Bucket>>;

/// Per-bucket state.
#[derive(Default)]
struct Bucket {
    remaining: Option<u32>,
    reset_at: Option<Instant>,
}

impl Bucket {
    /// Whether it can be discarded safely (not exhausted and waiting for a reset).
    fn is_idle(&self, now: Instant) -> bool {
        self.reset_at.is_none_or(|t| t <= now)
    }

    fn set(&mut self, remaining: Option<u32>, reset_at: Option<Instant>) {
        if let Some(remaining) = remaining {
            self.remaining = Some(remaining);
        }
        if let Some(reset_at) = reset_at {
            self.reset_at = Some(reset_at);
        }
    }

    /// If exhausted, waits until the reset. If the reset has passed, forgets the remembered values.
    async fn wait_reset(&mut self, route: &Route) {
        let Some(reset_at) = self.reset_at else {
            return;
        };
        let now = Instant::now();
        if self.remaining == Some(0) && reset_at > now {
            tracing::debug!(route = ?route, wait = ?(reset_at - now), "bucket exhausted, waiting");
            sleep_until(reset_at).await;
        }
        if reset_at <= Instant::now() {
            *self = Self::default();
        }
    }
}

/// The mapping from routes to buckets, and where bucket state lives.
#[derive(Default)]
struct Buckets {
    /// Route category -> bucket category (`bucket ID given by Discord + major parameter`).
    hashes: HashMap<String, String>,
    /// Bucket category -> state. The category is the route category until the bucket ID is
    /// known, then `bucket ID + major parameter`.
    by_key: HashMap<String, SharedBucket>,
    /// The next pruning happens once the number of buckets reaches this. If it is smaller than
    /// [`PRUNE_THRESHOLD`], [`PRUNE_THRESHOLD`] is used instead (0 before the first pruning).
    prune_at: usize,
}

impl Buckets {
    /// Returns the route's bucket, creating it if absent. Prunes first if there are too many.
    fn get(&mut self, route_key: &str, now: Instant) -> SharedBucket {
        if self.by_key.len() >= self.prune_at.max(PRUNE_THRESHOLD) {
            self.prune(now);
        }
        let key = self.hashes.get(route_key).map_or(route_key, String::as_str);
        if let Some(bucket) = self.by_key.get(key) {
            return bucket.clone();
        }
        let bucket = SharedBucket::default();
        self.by_key.insert(key.to_owned(), bucket.clone());
        bucket
    }

    /// Records that the route's bucket category is `key`.
    ///
    /// If another route already created state for the same bucket, returns it (state separate from `own`).
    fn link(&mut self, route_key: &str, key: String, own: &SharedBucket) -> Option<SharedBucket> {
        let shared = self
            .by_key
            .entry(key.clone())
            .or_insert_with(|| own.clone());
        let alias = (!Arc::ptr_eq(shared, own)).then(|| shared.clone());
        if self.hashes.get(route_key) != Some(&key) {
            self.hashes.insert(route_key.to_owned(), key);
        }
        // The bucket ID is known, so the state under the route category is no longer used
        // (keeping it would leave the same state referenced from two places, and pruning could not tell whether it is in use)
        self.by_key.remove(route_key);
        alias
    }

    /// Discards buckets that are not in use and not waiting for a reset.
    fn prune(&mut self, now: Instant) {
        let before = self.by_key.len();
        // When a bucket ID changes, the same state may be referenced from two places in the map
        let mut in_map: HashMap<*const AsyncMutex<Bucket>, usize> = HashMap::new();
        for bucket in self.by_key.values() {
            *in_map.entry(Arc::as_ptr(bucket)).or_default() += 1;
        }
        self.by_key.retain(|_, bucket| {
            // An owner besides the map = sending, or waiting in acquire
            Arc::strong_count(bucket) > in_map[&Arc::as_ptr(bucket)]
                || bucket.try_lock().map_or(true, |b| !b.is_idle(now))
        });
        // Routes pointing to a discarded bucket start over by learning the bucket ID again
        let by_key = &self.by_key;
        self.hashes.retain(|_, key| by_key.contains_key(key));
        // Space out the next pruning, so it does not run every time when nothing can be discarded
        self.prune_at = self.by_key.len().saturating_mul(2);
        tracing::debug!(
            before,
            after = self.by_key.len(),
            "pruned idle rate limit buckets"
        );
    }
}

/// The global limit (50 per second, and the global 429).
#[derive(Default)]
struct GlobalWindow {
    /// The times sent (allowed to send) within the last second, oldest first.
    ///
    /// A fixed window would allow 100 sends in one second across a boundary, so the send
    /// times within the last second are remembered (a sliding window).
    sent: VecDeque<Instant>,
    blocked_until: Option<Instant>,
}

impl GlobalWindow {
    /// If sending is allowed now, counts one send and returns None. Otherwise returns how long to wait.
    fn try_take(&mut self, now: Instant) -> Option<Instant> {
        if let Some(until) = self.blocked_until.filter(|&t| t > now) {
            return Some(until);
        }
        self.blocked_until = None;
        while self.sent.front().is_some_and(|&t| t + GLOBAL_WINDOW <= now) {
            self.sent.pop_front();
        }
        if self.sent.len() >= GLOBAL_PER_SECOND {
            return self.sent.front().map(|&t| t + GLOBAL_WINDOW);
        }
        self.sent.push_back(now);
        None
    }
}

/// The count of invalid requests (401 / 403 / 429).
#[derive(Default)]
struct InvalidCounter {
    window_start: Option<Instant>,
    count: u32,
}

impl InvalidCounter {
    /// When the current window ends. None if there is no window (it has ended).
    fn window_end(&self, now: Instant) -> Option<Instant> {
        self.window_start
            .map(|start| start + INVALID_WINDOW)
            .filter(|&end| now < end)
    }

    /// If the limit is reached, returns the time until the window ends.
    fn check(&self, now: Instant) -> Result<(), Duration> {
        match self.window_end(now) {
            Some(end) if self.count >= INVALID_LIMIT => Err(end - now),
            _ => Ok(()),
        }
    }

    fn record(&mut self, now: Instant) {
        if self.window_end(now).is_none() {
            self.window_start = Some(now);
            self.count = 0;
        }
        self.count += 1;
        if self.count.is_multiple_of(INVALID_WARN_EVERY) {
            tracing::warn!(
                count = self.count,
                "many invalid requests (401/403/429) in the last 10 minutes"
            );
        }
    }
}

/// Permission to send one request. Held until the response is received.
pub(crate) struct Permit<'a> {
    limiter: &'a RateLimiter,
    route_key: String,
    major: String,
    bucket: OwnedMutexGuard<Bucket>,
    /// State separate from `bucket` that points to the same Discord bucket (created by another
    /// route that learned the bucket ID first). The same values are written here too.
    alias: Option<SharedBucket>,
}

impl RateLimiter {
    pub(crate) async fn acquire(&self, route: &Route, auth: Auth<'_>) -> Result<Permit<'_>, Error> {
        self.state()
            .invalid
            .check(Instant::now())
            .map_err(|resets_in| Error::InvalidRequestLimit { resets_in })?;

        let route_key = route.key();
        let bucket = self.state().buckets.get(&route_key, Instant::now());
        let mut bucket = bucket.lock_owned().await;
        bucket.wait_reset(route).await;

        if auth == Auth::Bot {
            self.wait_global().await;
        }

        Ok(Permit {
            limiter: self,
            route_key,
            major: route.major.clone(),
            bucket,
            alias: None,
        })
    }

    async fn wait_global(&self) {
        loop {
            // The lock is released at the end of the statement (not held while waiting)
            let wait_until = self.state().global.try_take(Instant::now());
            match wait_until {
                Some(t) => sleep_until(t).await,
                None => return,
            }
        }
    }

    fn count_invalid(&self) {
        self.state().invalid.record(Instant::now());
    }

    /// Borrows the state. Continues even if the Mutex is poisoned by a panic elsewhere
    /// (it holds only counts and times, so a half-written update does no harm).
    fn state(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

impl Permit<'_> {
    /// Updates the state from the response and gives up the permit.
    ///
    /// On a 429, returns how long to wait (the actual wait happens in the next acquire).
    /// 401 / 403 / 429 count as invalid requests (except a shared 429).
    pub(crate) fn finish(
        mut self,
        status: StatusCode,
        headers: &HeaderMap,
        body: &[u8],
    ) -> Option<Duration> {
        self.update(headers);
        match status {
            StatusCode::TOO_MANY_REQUESTS => Some(self.rate_limited(headers, body)),
            StatusCode::UNAUTHORIZED | StatusCode::FORBIDDEN => {
                self.limiter.count_invalid();
                None
            }
            _ => None,
        }
    }

    /// Updates the bucket state from the response headers.
    fn update(&mut self, headers: &HeaderMap) {
        let info = BucketHeaders::parse(headers);
        if let Some(hash) = &info.bucket {
            let key = format!("{hash} {}", self.major);
            let own = OwnedMutexGuard::mutex(&self.bucket);
            // If another route already created the same bucket, write this response's values there too
            // (later acquires use that one)
            self.alias = self.limiter.state().buckets.link(&self.route_key, key, own);
        }

        let now = Instant::now();
        let mut reset_at = info.reset_after.map(|d| now + d);
        if reset_at.is_none()
            && info.remaining == Some(0)
            && self.bucket.reset_at.is_none_or(|t| t <= now)
        {
            // Remaining is 0 but the reset time is unknown. Sending on without waiting gives a 429, so wait a little
            reset_at = Some(now + MISSING_RESET_AFTER);
        }
        self.set(info.remaining, reset_at);
    }

    /// Writes to both our bucket and the other state pointing to the same bucket.
    fn set(&mut self, remaining: Option<u32>, reset_at: Option<Instant>) {
        self.bucket.set(remaining, reset_at);
        // If the other state is in use now (sending), its response will update it, so leave it
        if let Some(alias) = &self.alias
            && let Ok(mut other) = alias.try_lock()
        {
            other.set(remaining, reset_at);
        }
    }

    /// Handles a 429. Returns how long to wait.
    fn rate_limited(&mut self, headers: &HeaderMap, body: &[u8]) -> Duration {
        let info = RateLimited::parse(headers, body);
        let until = Instant::now() + info.retry_after;
        {
            let mut state = self.limiter.state();
            if info.global {
                state.global.blocked_until = Some(until);
            }
            // shared (a shared per-resource limit) does not count as an invalid request
            if info.scope != "shared" {
                state.invalid.record(Instant::now());
            }
        }
        // Stop the bucket on a global 429 too. Auth::None routes do not look at the global wait,
        // so otherwise they would retry without waiting
        self.set(Some(0), Some(until));
        tracing::warn!(
            global = info.global,
            scope = info.scope,
            retry_after = ?info.retry_after,
            "rate limited (429)"
        );
        info.retry_after
    }
}

/// The bucket information that comes with every response.
struct BucketHeaders {
    bucket: Option<String>,
    remaining: Option<u32>,
    reset_after: Option<Duration>,
}

impl BucketHeaders {
    fn parse(headers: &HeaderMap) -> Self {
        Self {
            bucket: header_str(headers, header::BUCKET).map(str::to_owned),
            remaining: header_str(headers, header::REMAINING).and_then(|s| s.parse().ok()),
            reset_after: header_secs(headers, header::RESET_AFTER),
        }
    }
}

/// The body of a 429.
struct RateLimited<'a> {
    retry_after: Duration,
    global: bool,
    /// `user` / `global` / `shared`. Empty if unknown.
    scope: &'a str,
}

impl<'a> RateLimited<'a> {
    fn parse(headers: &'a HeaderMap, body: &[u8]) -> Self {
        #[derive(Deserialize)]
        struct Body {
            retry_after: f64,
            #[serde(default)]
            global: bool,
        }

        let body = serde_json::from_slice::<Body>(body).ok();
        let scope = header_str(headers, header::SCOPE).unwrap_or("");
        Self {
            retry_after: body
                .as_ref()
                .and_then(|b| Duration::try_from_secs_f64(b.retry_after).ok())
                .or_else(|| header_secs(headers, header::RETRY_AFTER))
                .unwrap_or(MISSING_RETRY_AFTER),
            global: body.is_some_and(|b| b.global)
                || headers.contains_key(header::GLOBAL)
                || scope == "global",
            scope,
        }
    }
}

fn header_str<'a>(headers: &'a HeaderMap, name: &str) -> Option<&'a str> {
    headers.get(name)?.to_str().ok()
}

/// A header holding seconds (with fractions).
fn header_secs(headers: &HeaderMap, name: &str) -> Option<Duration> {
    let secs = header_str(headers, name)?.parse().ok()?;
    Duration::try_from_secs_f64(secs).ok()
}

#[cfg(test)]
mod tests {
    use reqwest::header::HeaderValue;

    use super::*;
    use crate::route::route;

    fn route() -> Route {
        route!(POST "/channels/{channel_id}/messages", channel_id = 1)
    }

    fn edit_route() -> Route {
        route!(
            PATCH "/channels/{channel_id}/messages/{message_id}",
            channel_id = 1,
            message_id = 9,
        )
    }

    fn headers(pairs: &[(&'static str, &str)]) -> HeaderMap {
        let mut h = HeaderMap::new();
        for (k, v) in pairs {
            h.insert(*k, HeaderValue::from_str(v).unwrap());
        }
        h
    }

    #[tokio::test(start_paused = true)]
    async fn keeps_working_after_the_state_mutex_is_poisoned() {
        let limiter = RateLimiter::default();
        std::thread::scope(|s| {
            let poisoned = s
                .spawn(|| {
                    let _guard = limiter.state.lock().unwrap();
                    panic!("poison the state mutex");
                })
                .join();
            assert!(poisoned.is_err());
        });
        assert!(limiter.state.is_poisoned());

        let permit = limiter.acquire(&route(), Auth::Bot).await.unwrap();
        permit.finish(StatusCode::UNAUTHORIZED, &HeaderMap::new(), b"");
        assert_eq!(limiter.state().invalid.count, 1);
    }

    #[tokio::test(start_paused = true)]
    async fn waits_when_bucket_is_exhausted() {
        let limiter = RateLimiter::default();
        let mut permit = limiter.acquire(&route(), Auth::Bot).await.unwrap();
        permit.update(&headers(&[
            ("x-ratelimit-bucket", "abc"),
            ("x-ratelimit-remaining", "0"),
            ("x-ratelimit-reset-after", "2.5"),
        ]));
        drop(permit);

        let start = Instant::now();
        let _permit = limiter.acquire(&route(), Auth::Bot).await.unwrap();
        assert!(Instant::now() - start >= Duration::from_millis(2500));
    }

    #[tokio::test(start_paused = true)]
    async fn routes_sharing_a_bucket_hash_share_state() {
        let limiter = RateLimiter::default();
        let other = edit_route();

        let mut permit = limiter.acquire(&route(), Auth::Bot).await.unwrap();
        permit.update(&headers(&[
            ("x-ratelimit-bucket", "shared-hash"),
            ("x-ratelimit-remaining", "0"),
            ("x-ratelimit-reset-after", "1"),
        ]));
        drop(permit);
        // other does not know the hash yet, so at first it goes through under its own category
        let mut permit = limiter.acquire(&other, Auth::Bot).await.unwrap();
        permit.update(&headers(&[("x-ratelimit-bucket", "shared-hash")]));
        drop(permit);

        // From then on it waits as the same (exhausted) bucket
        let start = Instant::now();
        let _permit = limiter.acquire(&other, Auth::Bot).await.unwrap();
        assert!(Instant::now() - start >= Duration::from_secs(1));
    }

    #[tokio::test(start_paused = true)]
    async fn global_429_blocks_every_route() {
        let limiter = RateLimiter::default();
        let mut permit = limiter.acquire(&route(), Auth::Bot).await.unwrap();
        let wait = permit.rate_limited(
            &headers(&[
                ("x-ratelimit-global", "true"),
                ("x-ratelimit-scope", "global"),
            ]),
            br#"{"message":"You are being rate limited.","retry_after":3.0,"global":true}"#,
        );
        assert_eq!(wait, Duration::from_secs(3));
        drop(permit);

        let other = route!(GET "/users/@me");
        let start = Instant::now();
        let _permit = limiter.acquire(&other, Auth::Bot).await.unwrap();
        assert!(Instant::now() - start >= Duration::from_secs(3));
    }

    #[tokio::test(start_paused = true)]
    async fn global_limit_is_50_per_second() {
        let limiter = RateLimiter::default();
        let start = Instant::now();
        for i in 0..51 {
            let r = route!(GET "/channels/{channel_id}", channel_id = i);
            drop(limiter.acquire(&r, Auth::Bot).await.unwrap());
        }
        assert!(Instant::now() - start >= Duration::from_secs(1));
    }

    #[tokio::test(start_paused = true)]
    async fn late_route_propagates_state_to_shared_bucket() {
        let limiter = RateLimiter::default();
        // route() learns the bucket ID first (there is still room)
        let mut permit = limiter.acquire(&route(), Auth::Bot).await.unwrap();
        permit.update(&headers(&[
            ("x-ratelimit-bucket", "shared-hash"),
            ("x-ratelimit-remaining", "4"),
            ("x-ratelimit-reset-after", "5"),
        ]));
        drop(permit);

        // The response of the route that later turned out to share the bucket exhausts it
        let mut permit = limiter.acquire(&edit_route(), Auth::Bot).await.unwrap();
        permit.update(&headers(&[
            ("x-ratelimit-bucket", "shared-hash"),
            ("x-ratelimit-remaining", "0"),
            ("x-ratelimit-reset-after", "2"),
        ]));
        drop(permit);

        // The route that knew first also sees the exhausted state and waits
        let start = Instant::now();
        let _permit = limiter.acquire(&route(), Auth::Bot).await.unwrap();
        assert!(Instant::now() - start >= Duration::from_secs(2));
    }

    #[tokio::test(start_paused = true)]
    async fn waits_when_remaining_is_zero_without_reset_after() {
        let limiter = RateLimiter::default();
        let mut permit = limiter.acquire(&route(), Auth::Bot).await.unwrap();
        permit.update(&headers(&[("x-ratelimit-remaining", "0")]));
        drop(permit);

        let start = Instant::now();
        let _permit = limiter.acquire(&route(), Auth::Bot).await.unwrap();
        assert!(Instant::now() - start >= MISSING_RESET_AFTER);
    }

    #[tokio::test(start_paused = true)]
    async fn global_429_on_unauthenticated_route_still_waits() {
        let limiter = RateLimiter::default();
        let mut permit = limiter.acquire(&route(), Auth::None).await.unwrap();
        permit.rate_limited(
            &headers(&[("x-ratelimit-global", "true")]),
            br#"{"retry_after":2.0,"global":true}"#,
        );
        drop(permit);

        let start = Instant::now();
        let _permit = limiter.acquire(&route(), Auth::None).await.unwrap();
        assert!(Instant::now() - start >= Duration::from_secs(2));
    }

    #[tokio::test(start_paused = true)]
    async fn global_limit_does_not_burst_across_window_edge() {
        let limiter = RateLimiter::default();
        let get = |i: usize| route!(GET "/channels/{channel_id}", channel_id = i);
        let start = Instant::now();
        drop(limiter.acquire(&get(0), Auth::Bot).await.unwrap());
        tokio::time::advance(Duration::from_millis(900)).await;
        // 99 sends from 0.9 s. At most 50 within the last second, so the last one is at 1.9 s or later
        for i in 1..100 {
            drop(limiter.acquire(&get(i), Auth::Bot).await.unwrap());
        }
        assert!(Instant::now() - start >= Duration::from_millis(1900));
    }

    #[tokio::test(start_paused = true)]
    async fn prunes_idle_buckets() {
        let limiter = RateLimiter::default();
        // An exhausted bucket waiting for its reset is not discarded
        let mut permit = limiter.acquire(&route(), Auth::None).await.unwrap();
        permit.update(&headers(&[
            ("x-ratelimit-bucket", "abc"),
            ("x-ratelimit-remaining", "0"),
            ("x-ratelimit-reset-after", "60"),
        ]));
        drop(permit);

        for i in 0..PRUNE_THRESHOLD * 3 {
            let r = route!(
                POST "/interactions/{interaction_id}/{interaction_token}/callback",
                interaction_id = i,
                interaction_token = "token",
            );
            let mut permit = limiter.acquire(&r, Auth::None).await.unwrap();
            permit.update(&headers(&[
                ("x-ratelimit-bucket", "interaction"),
                ("x-ratelimit-remaining", "4"),
                ("x-ratelimit-reset-after", "1"),
            ]));
            drop(permit);
            tokio::time::advance(Duration::from_millis(10)).await;
        }

        {
            let s = &limiter.state().buckets;
            assert!(s.by_key.len() <= PRUNE_THRESHOLD * 2, "{}", s.by_key.len());
            assert!(s.hashes.values().all(|key| s.by_key.contains_key(key)));
            assert!(s.by_key.contains_key("abc 1"));
            assert_eq!(
                s.hashes.get(&route().key()).map(String::as_str),
                Some("abc 1")
            );
        }

        // The kept bucket is still respected
        tokio::time::advance(Duration::from_secs(20)).await;
        let start = Instant::now();
        let _permit = limiter.acquire(&route(), Auth::None).await.unwrap();
        assert!(Instant::now() - start >= Duration::from_secs(1));
    }

    #[tokio::test(start_paused = true)]
    async fn does_not_prune_buckets_in_use() {
        let limiter = RateLimiter::default();
        let held = limiter.acquire(&route(), Auth::None).await.unwrap();
        for i in 0..PRUNE_THRESHOLD + 1 {
            let r = route!(GET "/channels/{channel_id}", channel_id = i);
            drop(limiter.acquire(&r, Auth::None).await.unwrap());
        }
        let s = limiter.state();
        assert!(s.buckets.by_key.contains_key(&route().key()));
        drop(s);
        drop(held);
    }

    #[tokio::test(start_paused = true)]
    async fn stops_before_invalid_request_ban() {
        let limiter = RateLimiter::default();
        for _ in 0..INVALID_LIMIT {
            limiter.count_invalid();
        }
        let err = limiter.acquire(&route(), Auth::Bot).await.err().unwrap();
        assert!(matches!(err, Error::InvalidRequestLimit { .. }));
    }

    #[test]
    fn invalid_counter_stops_at_the_limit_until_the_window_ends() {
        let start = Instant::now();
        let mut counter = InvalidCounter::default();
        assert_eq!(counter.check(start), Ok(()));
        for _ in 0..INVALID_LIMIT - 1 {
            counter.record(start);
        }
        assert_eq!(counter.check(start), Ok(()));
        counter.record(start);
        let later = start + Duration::from_secs(100);
        assert_eq!(
            counter.check(later),
            Err(INVALID_WINDOW.saturating_sub(Duration::from_secs(100)))
        );

        // When the window ends, counting starts over
        let next = start + INVALID_WINDOW;
        assert_eq!(counter.check(next), Ok(()));
        counter.record(next);
        assert_eq!(counter.count, 1);
        assert_eq!(counter.window_start, Some(next));
    }

    #[test]
    fn global_window_allows_50_in_any_second() {
        let start = Instant::now();
        let mut global = GlobalWindow::default();
        for _ in 0..GLOBAL_PER_SECOND {
            assert_eq!(global.try_take(start), None);
        }
        // The 51st waits until the first one leaves the window
        assert_eq!(global.try_take(start), Some(start + GLOBAL_WINDOW));
        // The attempt told to wait is not counted
        assert_eq!(global.sent.len(), GLOBAL_PER_SECOND);
        // After 1 second, the old 50 leave the window
        assert_eq!(global.try_take(start + GLOBAL_WINDOW), None);
        assert_eq!(global.sent.len(), 1);
    }

    #[test]
    fn global_window_waits_while_blocked() {
        let start = Instant::now();
        let mut global = GlobalWindow {
            blocked_until: Some(start + Duration::from_secs(2)),
            ..Default::default()
        };
        assert_eq!(global.try_take(start), Some(start + Duration::from_secs(2)));
        // Not counted while blocked
        assert!(global.sent.is_empty());
        assert_eq!(global.try_take(start + Duration::from_secs(2)), None);
        assert_eq!(global.blocked_until, None);
    }

    #[test]
    fn buckets_follow_the_bucket_id() {
        let now = Instant::now();
        let mut buckets = Buckets::default();
        let a = buckets.get("route a", now);
        assert!(Arc::ptr_eq(&a, &buckets.get("route a", now)));

        // The state of the route that learned first becomes the bucket ID's category
        assert!(buckets.link("route a", "hash 1".into(), &a).is_none());
        assert!(!buckets.by_key.contains_key("route a"));
        assert!(Arc::ptr_eq(&a, &buckets.get("route a", now)));

        // A route that later turns out to share the bucket receives the existing state as an alias
        let b = buckets.get("route b", now);
        let alias = buckets.link("route b", "hash 1".into(), &b).unwrap();
        assert!(Arc::ptr_eq(&alias, &a));
        assert!(Arc::ptr_eq(&a, &buckets.get("route b", now)));
    }

    #[tokio::test(start_paused = true)]
    async fn bucket_forgets_state_after_reset() {
        let reset_at = Instant::now() + Duration::from_secs(1);
        let mut bucket = Bucket {
            remaining: Some(3),
            reset_at: Some(reset_at),
        };
        // While there is room, it does not wait, and the values are kept
        bucket.wait_reset(&route()).await;
        assert_eq!(Instant::now() + Duration::from_secs(1), reset_at);
        assert_eq!(bucket.remaining, Some(3));

        bucket.remaining = Some(0);
        bucket.wait_reset(&route()).await;
        assert_eq!(Instant::now(), reset_at);
        assert_eq!(bucket.remaining, None);
        assert_eq!(bucket.reset_at, None);
    }

    #[test]
    fn parses_headers() {
        let h = headers(&[
            ("x-ratelimit-bucket", "abc"),
            ("x-ratelimit-remaining", "4"),
            ("x-ratelimit-reset-after", "1.25"),
        ]);
        let info = BucketHeaders::parse(&h);
        assert_eq!(info.bucket.as_deref(), Some("abc"));
        assert_eq!(info.remaining, Some(4));
        assert_eq!(info.reset_after, Some(Duration::from_millis(1250)));

        let info = BucketHeaders::parse(&headers(&[
            ("x-ratelimit-remaining", "x"),
            ("x-ratelimit-reset-after", "-1"),
        ]));
        assert_eq!(info.bucket, None);
        assert_eq!(info.remaining, None);
        assert_eq!(info.reset_after, None);
    }

    #[test]
    fn parses_429() {
        // The body's retry_after and global take precedence
        let h = headers(&[("retry-after", "9"), ("x-ratelimit-scope", "user")]);
        let info = RateLimited::parse(&h, br#"{"retry_after":0.5,"global":false}"#);
        assert_eq!(info.retry_after, Duration::from_millis(500));
        assert!(!info.global);
        assert_eq!(info.scope, "user");

        // Fall back to the headers if the body cannot be read
        let h = headers(&[("retry-after", "2"), ("x-ratelimit-scope", "global")]);
        let info = RateLimited::parse(&h, b"<html>");
        assert_eq!(info.retry_after, Duration::from_secs(2));
        assert!(info.global);

        let h = headers(&[("x-ratelimit-global", "true")]);
        let info = RateLimited::parse(&h, b"");
        assert_eq!(info.retry_after, MISSING_RETRY_AFTER);
        assert!(info.global);
        assert_eq!(info.scope, "");
    }
}
