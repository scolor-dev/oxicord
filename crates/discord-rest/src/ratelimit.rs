//! Discord のレート制限。
//!
//! - bucket ごと: レスポンスヘッダ (`X-RateLimit-*`) で残り回数とリセット時刻を知り、
//!   使い切っていたらリセットまで待つ。同じ bucket へのリクエストは 1 件ずつ送る
//!   (ヘッダを見るまで残り回数が分からないため)。
//! - グローバル: ボットトークンでのリクエストは全体で 1 秒 50 回まで。
//!   グローバルの 429 を受けたら、指示された時間はすべて止める。
//! - 不正リクエスト: 401 / 403 / 429 が 10 分で 10,000 回を超えると IP ごと遮断される。
//!   その手前で自分から送るのをやめる。

use std::collections::{HashMap, VecDeque};
use std::sync::{Arc, Mutex};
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
/// 残り 0 なのにリセットまでの時間が来なかったときに待つ時間。
const MISSING_RESET_AFTER: Duration = Duration::from_secs(1);

#[derive(Default)]
pub(crate) struct RateLimiter {
    state: Mutex<State>,
}

#[derive(Default)]
struct State {
    /// ルートの区分 → bucket の区分 (`Discord が教えてくれた bucket ID + 主要パラメータ`)。
    hashes: HashMap<String, String>,
    /// bucket の区分 → 状態。区分は bucket ID が分かるまではルートの区分、分かったら
    /// `bucket ID + 主要パラメータ`。
    buckets: HashMap<String, Arc<AsyncMutex<Bucket>>>,
    /// bucket の数がこれ以上になったら次の掃除をする (0 なら [`PRUNE_THRESHOLD`])。
    prune_at: usize,
    /// 直近 1 秒に送った (送ってよいとした) 時刻。古い順。
    global_sent: VecDeque<Instant>,
    global_blocked_until: Option<Instant>,
    invalid_window_start: Option<Instant>,
    invalid_count: u32,
}

#[derive(Default)]
pub(crate) struct Bucket {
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
}

/// 1 件のリクエストを送ってよいという許可。レスポンスを受け取るまで持っておく。
pub(crate) struct Permit<'a> {
    limiter: &'a RateLimiter,
    route_key: String,
    major: String,
    bucket: OwnedMutexGuard<Bucket>,
    /// 同じ Discord の bucket を指す、`bucket` とは別の状態 (ほかのルートが先に
    /// bucket ID を知って作ったもの)。こちらにも同じ値を書く。
    alias: Option<Arc<AsyncMutex<Bucket>>>,
}

impl RateLimiter {
    pub(crate) async fn acquire(&self, route: &Route, auth: Auth) -> Result<Permit<'_>, Error> {
        self.check_invalid()?;

        let route_key = route.key();
        let bucket = {
            let mut state = self.state.lock().unwrap();
            if state.buckets.len() >= state.prune_at.max(PRUNE_THRESHOLD) {
                state.prune(Instant::now());
            }
            let key = match state.hashes.get(&route_key) {
                Some(key) => key.clone(),
                None => route_key.clone(),
            };
            state.buckets.entry(key).or_default().clone()
        };
        let mut bucket = bucket.lock_owned().await;

        if let Some(reset_at) = bucket.reset_at {
            if bucket.remaining == Some(0) && reset_at > Instant::now() {
                tracing::debug!(route = ?route, wait = ?(reset_at - Instant::now()), "bucket exhausted, waiting");
                sleep_until(reset_at).await;
            }
            if reset_at <= Instant::now() {
                bucket.remaining = None;
                bucket.reset_at = None;
            }
        }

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
            let wait_until = {
                let mut s = self.state.lock().unwrap();
                let now = Instant::now();
                match s.global_blocked_until {
                    Some(until) if until > now => Some(until),
                    _ => {
                        s.global_blocked_until = None;
                        // 区切りの固定された窓だと、境目をまたいで 1 秒に 100 回送れてしまう。
                        // 直近 1 秒の送信時刻を覚えておく (スライディングウィンドウ)。
                        while s
                            .global_sent
                            .front()
                            .is_some_and(|&t| t + GLOBAL_WINDOW <= now)
                        {
                            s.global_sent.pop_front();
                        }
                        if s.global_sent.len() < GLOBAL_PER_SECOND {
                            s.global_sent.push_back(now);
                            None
                        } else {
                            s.global_sent.front().map(|&t| t + GLOBAL_WINDOW)
                        }
                    }
                }
            };
            match wait_until {
                Some(t) => sleep_until(t).await,
                None => return,
            }
        }
    }

    fn check_invalid(&self) -> Result<(), Error> {
        let s = self.state.lock().unwrap();
        let now = Instant::now();
        if let Some(start) = s.invalid_window_start
            && now < start + INVALID_WINDOW
            && s.invalid_count >= INVALID_LIMIT
        {
            return Err(Error::InvalidRequestLimit {
                resets_in: start + INVALID_WINDOW - now,
            });
        }
        Ok(())
    }

    fn count_invalid(&self) {
        let mut s = self.state.lock().unwrap();
        let now = Instant::now();
        if !s
            .invalid_window_start
            .is_some_and(|start| now < start + INVALID_WINDOW)
        {
            s.invalid_window_start = Some(now);
            s.invalid_count = 0;
        }
        s.invalid_count += 1;
        if s.invalid_count.is_multiple_of(1000) {
            tracing::warn!(
                count = s.invalid_count,
                "many invalid requests (401/403/429) in the last 10 minutes"
            );
        }
    }
}

impl State {
    /// 使われておらず、リセット待ちでもない bucket を捨てる。
    fn prune(&mut self, now: Instant) {
        let before = self.buckets.len();
        // bucket ID が変わると、同じ状態が map の 2 か所から指されることがある
        let mut in_map: HashMap<*const AsyncMutex<Bucket>, usize> = HashMap::new();
        for bucket in self.buckets.values() {
            *in_map.entry(Arc::as_ptr(bucket)).or_default() += 1;
        }
        self.buckets.retain(|_, bucket| {
            // map のほかに持ち主がいる = 送信中か、acquire で待っている
            Arc::strong_count(bucket) > in_map[&Arc::as_ptr(bucket)]
                || bucket.try_lock().map_or(true, |b| !b.is_idle(now))
        });
        // 捨てた bucket を指すルートは、また bucket ID を知るところからやり直す
        let buckets = &self.buckets;
        self.hashes.retain(|_, key| buckets.contains_key(key));
        // 捨てられないものばかりのときに毎回掃除しないよう、次の掃除までの間を空ける
        self.prune_at = self.buckets.len().saturating_mul(2);
        tracing::debug!(
            before,
            after = self.buckets.len(),
            "pruned idle rate limit buckets"
        );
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
            let mut s = self.limiter.state.lock().unwrap();
            let own = OwnedMutexGuard::mutex(&self.bucket);
            let shared = s.buckets.entry(key.clone()).or_insert_with(|| own.clone());
            // 別のルートが先に同じ bucket を作っていたら、そちらにも今回の値を書く
            // (以降の acquire はそちらを使うため)
            self.alias = (!Arc::ptr_eq(shared, own)).then(|| shared.clone());
            if s.hashes.get(&self.route_key) != Some(&key) {
                s.hashes.insert(self.route_key.clone(), key);
            }
            // bucket ID が分かったので、ルートの区分での状態はもう使わない
            // (残すと同じ状態が 2 か所から指され、掃除で使用中かどうかを見分けられない)
            s.buckets.remove(&self.route_key);
        }

        let now = Instant::now();
        let mut reset_at = info.reset_after.map(|d| now + d);
        if reset_at.is_none()
            && info.remaining == Some(0)
            && !self.bucket.reset_at.is_some_and(|t| t > now)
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
        #[derive(Deserialize)]
        struct Body {
            retry_after: f64,
            #[serde(default)]
            global: bool,
        }

        let parsed = serde_json::from_slice::<Body>(body).ok();
        let retry_after = parsed
            .as_ref()
            .and_then(|b| Duration::try_from_secs_f64(b.retry_after).ok())
            .or_else(|| {
                header_f64(headers, "retry-after").and_then(|s| Duration::try_from_secs_f64(s).ok())
            })
            .unwrap_or(Duration::from_secs(1));
        let scope = headers
            .get("x-ratelimit-scope")
            .and_then(|v| v.to_str().ok())
            .unwrap_or("");
        let global = parsed.is_some_and(|b| b.global)
            || headers.contains_key("x-ratelimit-global")
            || scope == "global";

        let until = Instant::now() + retry_after;
        if global {
            self.limiter.state.lock().unwrap().global_blocked_until = Some(until);
        }
        // グローバルでも bucket を止める。Auth::None のルートはグローバルの待ちを見ないので、
        // そうしないと待たずに再試行してしまう
        self.set(Some(0), Some(until));
        // shared (リソース側の共有制限) は不正リクエストに数えられない
        if scope != "shared" {
            self.limiter.count_invalid();
        }
        tracing::warn!(global, scope, ?retry_after, "rate limited (429)");
        retry_after
    }
}

struct BucketHeaders {
    bucket: Option<String>,
    remaining: Option<u32>,
    reset_after: Option<Duration>,
}

impl BucketHeaders {
    fn parse(headers: &HeaderMap) -> Self {
        Self {
            bucket: headers
                .get("x-ratelimit-bucket")
                .and_then(|v| v.to_str().ok())
                .map(str::to_owned),
            remaining: headers
                .get("x-ratelimit-remaining")
                .and_then(|v| v.to_str().ok())
                .and_then(|s| s.parse().ok()),
            reset_after: header_f64(headers, "x-ratelimit-reset-after")
                .and_then(|s| Duration::try_from_secs_f64(s).ok()),
        }
    }
}

fn header_f64(headers: &HeaderMap, name: &str) -> Option<f64> {
    headers.get(name)?.to_str().ok()?.parse().ok()
}

#[cfg(test)]
mod tests {
    use super::*;
    use reqwest::Method;
    use reqwest::header::HeaderValue;

    fn route() -> Route {
        Route::new(
            Method::POST,
            "/channels/{channel_id}/messages",
            "/channels/1/messages",
        )
        .major(1)
    }

    fn headers(pairs: &[(&'static str, &str)]) -> HeaderMap {
        let mut h = HeaderMap::new();
        for (k, v) in pairs {
            h.insert(*k, HeaderValue::from_str(v).unwrap());
        }
        h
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
        let other = Route::new(
            Method::PATCH,
            "/channels/{channel_id}/messages/{message_id}",
            "/channels/1/messages/9",
        )
        .major(1);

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

        let other = Route::new(Method::GET, "/users/@me", "/users/@me");
        let start = Instant::now();
        let _permit = limiter.acquire(&other, Auth::Bot).await.unwrap();
        assert!(Instant::now() - start >= Duration::from_secs(3));
    }

    #[tokio::test(start_paused = true)]
    async fn global_limit_is_50_per_second() {
        let limiter = RateLimiter::default();
        let start = Instant::now();
        for i in 0..51 {
            let r = Route::new(Method::GET, "/x", format!("/x/{i}")).major(i);
            drop(limiter.acquire(&r, Auth::Bot).await.unwrap());
        }
        assert!(Instant::now() - start >= Duration::from_secs(1));
    }

    fn edit_route() -> Route {
        Route::new(
            Method::PATCH,
            "/channels/{channel_id}/messages/{message_id}",
            "/channels/1/messages/9",
        )
        .major(1)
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
        let get = |i: usize| Route::new(Method::GET, "/x", format!("/x/{i}")).major(i);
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
            let r = Route::new(
                Method::POST,
                "/interactions/{interaction_id}/{interaction_token}/callback",
                format!("/interactions/{i}/token/callback"),
            )
            .major(i);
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
            let s = limiter.state.lock().unwrap();
            assert!(
                s.buckets.len() <= PRUNE_THRESHOLD * 2,
                "{}",
                s.buckets.len()
            );
            assert!(s.hashes.values().all(|key| s.buckets.contains_key(key)));
            assert!(s.buckets.contains_key("abc 1"));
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
            let r = Route::new(Method::GET, "/x", format!("/x/{i}")).major(i);
            drop(limiter.acquire(&r, Auth::None).await.unwrap());
        }
        let s = limiter.state.lock().unwrap();
        assert!(s.buckets.contains_key(&route().key()));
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
}
