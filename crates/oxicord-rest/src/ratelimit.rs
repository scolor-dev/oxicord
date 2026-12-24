//! Discord のレート制限。
//!
//! - bucket ごと: レスポンスヘッダ (`X-RateLimit-*`) で残り回数とリセット時刻を知り、
//!   使い切っていたらリセットまで待つ。同じ bucket へのリクエストは 1 件ずつ送る
//!   (ヘッダを見るまで残り回数が分からないため)。
//! - グローバル: bot のトークンでのリクエストは全体で 1 秒 50 回まで。
//!   グローバルの 429 を受けたら、指示された時間はすべて止める。
//! - 不正リクエスト: 401 / 403 / 429 が 10 分で 10,000 回を超えると IP ごと遮断される。
//!   その手前で自分から送るのをやめる。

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
/// Discord の上限は 10,000。余裕を持たせて止める。
const INVALID_LIMIT: u32 = 8_000;
/// bucket の数がこれを超えたら、使い終わった bucket を捨てる。
/// 区分は主要パラメータ (チャンネルや interaction) ごとに増えるので、捨てないと増え続ける。
const PRUNE_THRESHOLD: usize = 1024;
/// 不正リクエストがこの数の倍数になるたびに、警告のログを出す。
const INVALID_WARN_EVERY: u32 = 1000;
/// 残り 0 なのにリセットまでの時間が来なかったときに待つ時間。
const MISSING_RESET_AFTER: Duration = Duration::from_secs(1);
/// 429 で待つ時間が分からなかったときに待つ時間。
const MISSING_RETRY_AFTER: Duration = Duration::from_secs(1);

/// レート制限に使うレスポンスヘッダ。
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
    /// 状態はまとめて 1 つの Mutex で守る (どれも短い間しか触らない)。
    state: Mutex<State>,
}

#[derive(Default)]
struct State {
    buckets: Buckets,
    global: GlobalWindow,
    invalid: InvalidCounter,
}

type SharedBucket = Arc<AsyncMutex<Bucket>>;

/// bucket ごとの状態。
#[derive(Default)]
struct Bucket {
    remaining: Option<u32>,
    reset_at: Option<Instant>,
}

impl Bucket {
    /// 捨てても困らないか (使い切ったままリセット待ちでない)。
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

    /// 使い切っていたらリセットまで待つ。リセットを過ぎていたら、覚えていた値を忘れる。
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

/// ルートと bucket の対応と、bucket の状態の置き場。
#[derive(Default)]
struct Buckets {
    /// ルートの区分 → bucket の区分 (`Discord が教えてくれた bucket ID + 主要パラメータ`)。
    hashes: HashMap<String, String>,
    /// bucket の区分 → 状態。区分は bucket ID が分かるまではルートの区分、分かったら
    /// `bucket ID + 主要パラメータ`。
    by_key: HashMap<String, SharedBucket>,
    /// bucket の数がこれ以上になったら次の掃除をする。ただし [`PRUNE_THRESHOLD`] より
    /// 小さければ [`PRUNE_THRESHOLD`] を使う (掃除する前は 0)。
    prune_at: usize,
}

impl Buckets {
    /// ルートの bucket を返す。なければ作る。数が増えすぎていたら先に掃除する。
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

    /// ルートの bucket の区分が `key` だと分かった。
    ///
    /// 別のルートが先に同じ bucket の状態を作っていたら、それ (`own` とは別の状態) を返す。
    fn link(&mut self, route_key: &str, key: String, own: &SharedBucket) -> Option<SharedBucket> {
        let shared = self
            .by_key
            .entry(key.clone())
            .or_insert_with(|| own.clone());
        let alias = (!Arc::ptr_eq(shared, own)).then(|| shared.clone());
        if self.hashes.get(route_key) != Some(&key) {
            self.hashes.insert(route_key.to_owned(), key);
        }
        // bucket ID が分かったので、ルートの区分での状態はもう使わない
        // (残すと同じ状態が 2 か所から指され、掃除で使用中かどうかを見分けられない)
        self.by_key.remove(route_key);
        alias
    }

    /// 使われておらず、リセット待ちでもない bucket を捨てる。
    fn prune(&mut self, now: Instant) {
        let before = self.by_key.len();
        // bucket ID が変わると、同じ状態が map の 2 か所から指されることがある
        let mut in_map: HashMap<*const AsyncMutex<Bucket>, usize> = HashMap::new();
        for bucket in self.by_key.values() {
            *in_map.entry(Arc::as_ptr(bucket)).or_default() += 1;
        }
        self.by_key.retain(|_, bucket| {
            // map のほかに持ち主がいる = 送信中か、acquire で待っている
            Arc::strong_count(bucket) > in_map[&Arc::as_ptr(bucket)]
                || bucket.try_lock().map_or(true, |b| !b.is_idle(now))
        });
        // 捨てた bucket を指すルートは、また bucket ID を知るところからやり直す
        let by_key = &self.by_key;
        self.hashes.retain(|_, key| by_key.contains_key(key));
        // 捨てられないものばかりのときに毎回掃除しないよう、次の掃除までの間を空ける
        self.prune_at = self.by_key.len().saturating_mul(2);
        tracing::debug!(
            before,
            after = self.by_key.len(),
            "pruned idle rate limit buckets"
        );
    }
}

/// グローバルの制限 (1 秒 50 回と、グローバルの 429)。
#[derive(Default)]
struct GlobalWindow {
    /// 直近 1 秒に送った (送ってよいとした) 時刻。古い順。
    ///
    /// 区切りの固定された窓だと、境目をまたいで 1 秒に 100 回送れてしまうので、
    /// 直近 1 秒の送信時刻を覚えておく (スライディングウィンドウ)。
    sent: VecDeque<Instant>,
    blocked_until: Option<Instant>,
}

impl GlobalWindow {
    /// 今送ってよければ 1 回分を数えて None を返す。だめならいつまで待つかを返す。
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

/// 不正リクエスト (401 / 403 / 429) の数。
#[derive(Default)]
struct InvalidCounter {
    window_start: Option<Instant>,
    count: u32,
}

impl InvalidCounter {
    /// 今の窓が終わる時刻。窓がない (終わった) なら None。
    fn window_end(&self, now: Instant) -> Option<Instant> {
        self.window_start
            .map(|start| start + INVALID_WINDOW)
            .filter(|&end| now < end)
    }

    /// 上限に達していたら、窓が終わるまでの時間を返す。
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

/// 1 件のリクエストを送ってよいという許可。レスポンスを受け取るまで持っておく。
pub(crate) struct Permit<'a> {
    limiter: &'a RateLimiter,
    route_key: String,
    major: String,
    bucket: OwnedMutexGuard<Bucket>,
    /// 同じ Discord の bucket を指す、`bucket` とは別の状態 (ほかのルートが先に
    /// bucket ID を知って作ったもの)。こちらにも同じ値を書く。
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
            // ロックは文の終わりで外れる (待つ間は持たない)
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

    /// 状態を借りる。ほかの所で panic して Mutex が poisoned でも続ける
    /// (中身は数と時刻だけで、途中の書きかけが残っても困らない)。
    fn state(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

impl Permit<'_> {
    /// レスポンスを受けて状態を更新し、許可を返す。
    ///
    /// 429 なら待つべき時間を返す (実際に待つのは次の acquire)。
    /// 401 / 403 / 429 は不正リクエストとして数える (shared の 429 は除く)。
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

    /// レスポンスヘッダから bucket の状態を更新する。
    fn update(&mut self, headers: &HeaderMap) {
        let info = BucketHeaders::parse(headers);
        if let Some(hash) = &info.bucket {
            let key = format!("{hash} {}", self.major);
            let own = OwnedMutexGuard::mutex(&self.bucket);
            // 別のルートが先に同じ bucket を作っていたら、そちらにも今回の値を書く
            // (以降の acquire はそちらを使うため)
            self.alias = self.limiter.state().buckets.link(&self.route_key, key, own);
        }

        let now = Instant::now();
        let mut reset_at = info.reset_after.map(|d| now + d);
        if reset_at.is_none()
            && info.remaining == Some(0)
            && self.bucket.reset_at.is_none_or(|t| t <= now)
        {
            // 残り 0 なのにいつ戻るか分からない。待たずに送り続けると 429 になるので少し待つ
            reset_at = Some(now + MISSING_RESET_AFTER);
        }
        self.set(info.remaining, reset_at);
    }

    /// 自分の bucket と、同じ bucket を指す別の状態の両方に書く。
    fn set(&mut self, remaining: Option<u32>, reset_at: Option<Instant>) {
        self.bucket.set(remaining, reset_at);
        // 別の状態がいま使われている (送信中) なら、そのレスポンスで更新されるので任せる
        if let Some(alias) = &self.alias
            && let Ok(mut other) = alias.try_lock()
        {
            other.set(remaining, reset_at);
        }
    }

    /// 429 を受けたときの処理。待つべき時間を返す。
    fn rate_limited(&mut self, headers: &HeaderMap, body: &[u8]) -> Duration {
        let info = RateLimited::parse(headers, body);
        let until = Instant::now() + info.retry_after;
        {
            let mut state = self.limiter.state();
            if info.global {
                state.global.blocked_until = Some(until);
            }
            // shared (リソース側の共有制限) は不正リクエストに数えられない
            if info.scope != "shared" {
                state.invalid.record(Instant::now());
            }
        }
        // グローバルでも bucket を止める。Auth::None のルートはグローバルの待ちを見ないので、
        // そうしないと待たずに再試行してしまう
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

/// 毎回のレスポンスについてくる bucket の情報。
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

/// 429 の中身。
struct RateLimited<'a> {
    retry_after: Duration,
    global: bool,
    /// `user` / `global` / `shared`。分からなければ空。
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

/// 秒数 (小数あり) のヘッダ。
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
        // other はまだ hash を知らないので、最初は自分の区分で通る
        let mut permit = limiter.acquire(&other, Auth::Bot).await.unwrap();
        permit.update(&headers(&[("x-ratelimit-bucket", "shared-hash")]));
        drop(permit);

        // 以降は同じ bucket (使い切り) として待たされる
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
        // route() が先に bucket ID を知る (まだ余裕がある)
        let mut permit = limiter.acquire(&route(), Auth::Bot).await.unwrap();
        permit.update(&headers(&[
            ("x-ratelimit-bucket", "shared-hash"),
            ("x-ratelimit-remaining", "4"),
            ("x-ratelimit-reset-after", "5"),
        ]));
        drop(permit);

        // 後から同じ bucket だと分かったルートのレスポンスで使い切る
        let mut permit = limiter.acquire(&edit_route(), Auth::Bot).await.unwrap();
        permit.update(&headers(&[
            ("x-ratelimit-bucket", "shared-hash"),
            ("x-ratelimit-remaining", "0"),
            ("x-ratelimit-reset-after", "2"),
        ]));
        drop(permit);

        // 先に知っていたルートも、使い切った状態を見て待つ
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
        // 0.9 秒の時点から 99 回。直近 1 秒に 50 回までなので、最後は 1.9 秒以降になる
        for i in 1..100 {
            drop(limiter.acquire(&get(i), Auth::Bot).await.unwrap());
        }
        assert!(Instant::now() - start >= Duration::from_millis(1900));
    }

    #[tokio::test(start_paused = true)]
    async fn prunes_idle_buckets() {
        let limiter = RateLimiter::default();
        // 使い切ってリセット待ちの bucket は捨てない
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

        // 残した bucket は引き続き守られる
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

        // 窓が終わったら、数え直す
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
        // 51 回目は、最初の 1 回が窓から出るまで待つ
        assert_eq!(global.try_take(start), Some(start + GLOBAL_WINDOW));
        // 待たされた分は数えない
        assert_eq!(global.sent.len(), GLOBAL_PER_SECOND);
        // 1 秒たつと、古い 50 回は窓から出る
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
        // 止められている間は数えない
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

        // 最初に知ったルートの状態が、bucket ID の区分になる
        assert!(buckets.link("route a", "hash 1".into(), &a).is_none());
        assert!(!buckets.by_key.contains_key("route a"));
        assert!(Arc::ptr_eq(&a, &buckets.get("route a", now)));

        // 後から同じ bucket だと分かったルートは、先にあった状態を別名として受け取る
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
        // 余裕があるうちは待たずに、値も残す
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
        // 本文の retry_after と global を優先する
        let h = headers(&[("retry-after", "9"), ("x-ratelimit-scope", "user")]);
        let info = RateLimited::parse(&h, br#"{"retry_after":0.5,"global":false}"#);
        assert_eq!(info.retry_after, Duration::from_millis(500));
        assert!(!info.global);
        assert_eq!(info.scope, "user");

        // 本文が読めなければヘッダから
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
