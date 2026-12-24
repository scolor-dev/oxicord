//! 送信のペース: 20 ms ごとに 1 フレームずつ送る。
//!
//! Discord の音声は 48 kHz・20 ms の Opus フレーム (960 サンプル) で送る。
//! 早すぎても遅すぎても、受け取る側で途切れたり詰まったりする。

use std::time::Duration;

use tokio::time::Instant;

/// 1 フレームの長さ。
pub const FRAME_DURATION: Duration = Duration::from_millis(20);

/// 1 フレームのサンプル数 (48 kHz × 20 ms)。RTP の timestamp はこの分ずつ進める。
pub const SAMPLES_PER_FRAME: u32 = 960;

/// 無音の Opus フレーム。
pub const SILENCE_FRAME: [u8; 3] = [0xF8, 0xFF, 0xFE];

/// 送るのをやめる前に送る無音のフレームの数。
///
/// いきなり止めると、受け取る側の Opus が次に送り始めたときとの間を補おうとして
/// おかしな音になるので、無音を 5 つ送ってから止める。
pub const SILENCE_FRAMES_BEFORE_STOP: usize = 5;

/// 遅れがこれより大きくなったら、追いつこうとせず (まとめて送らず) 飛ばす。
pub const MAX_LAG: Duration = Duration::from_millis(100);

/// 20 ms ごとに送る時刻を知らせるタイマー。
///
/// tokio の `Interval` と違い、遅れたときの扱いを 2 段にしている。
/// - 少し ([`MAX_LAG`] まで) 遅れたら、間を空けずに続けて送って追いつく
///   (`MissedTickBehavior::Burst` と同じ)。少しの遅れなら、受け取る側のバッファが吸収する。
/// - 大きく遅れたら (止まっていた・しばらく送っていなかった)、追いつかずに今から数え直し、
///   飛ばしたフレームの数を返す。その分は [`Outgoing::skip_frames`](crate::Outgoing::skip_frames)
///   で timestamp だけ進める。まとめて送ると、受け取る側で一気に再生されて聞きづらいため。
#[derive(Debug)]
pub struct Pacer {
    next: Instant,
}

impl Default for Pacer {
    fn default() -> Self {
        Self::new()
    }
}

impl Pacer {
    /// 最初の tick はすぐに来る。
    #[must_use]
    pub fn new() -> Self {
        Self {
            next: Instant::now(),
        }
    }

    /// 次のフレームを送る時刻まで待つ。飛ばしたフレームの数を返す (ふつうは 0)。
    pub async fn tick(&mut self) -> u32 {
        tokio::time::sleep_until(self.next).await;
        let now = Instant::now();
        let lag = now.saturating_duration_since(self.next);
        if lag > MAX_LAG {
            let skipped = lag.as_millis() / FRAME_DURATION.as_millis();
            self.next = now + FRAME_DURATION;
            u32::try_from(skipped).unwrap_or(u32::MAX)
        } else {
            self.next += FRAME_DURATION;
            0
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test(start_paused = true)]
    async fn ticks_every_20ms() {
        let start = Instant::now();
        let mut p = Pacer::new();
        for i in 0..5u32 {
            assert_eq!(p.tick().await, 0);
            assert_eq!(Instant::now() - start, FRAME_DURATION * i);
        }
    }

    #[tokio::test(start_paused = true)]
    async fn catches_up_after_a_small_delay() {
        let start = Instant::now();
        let mut p = Pacer::new();
        p.tick().await;
        // 3 フレーム分 (60 ms) 遅れた
        tokio::time::advance(Duration::from_millis(60)).await;
        // 遅れていた分は待たずに続けて来る
        assert_eq!(p.tick().await, 0);
        assert_eq!(p.tick().await, 0);
        assert_eq!(p.tick().await, 0);
        assert_eq!(Instant::now() - start, Duration::from_millis(60));
        // 追いついたら、また 20 ms ごと
        assert_eq!(p.tick().await, 0);
        assert_eq!(Instant::now() - start, Duration::from_millis(80));
    }

    #[tokio::test(start_paused = true)]
    async fn skips_after_a_long_pause() {
        let start = Instant::now();
        let mut p = Pacer::new();
        p.tick().await;
        // 1 秒止まっていた
        tokio::time::advance(Duration::from_secs(1)).await;
        // 予定 (20 ms) から 980 ms 遅れ = 49 フレーム分を飛ばし、すぐに送る
        assert_eq!(p.tick().await, 49);
        assert_eq!(Instant::now() - start, Duration::from_secs(1));
        // そこから 20 ms ごと
        assert_eq!(p.tick().await, 0);
        assert_eq!(Instant::now() - start, Duration::from_millis(1020));
    }

    #[test]
    fn constants_match_the_docs() {
        assert_eq!(SILENCE_FRAME, [0xF8, 0xFF, 0xFE]);
        assert_eq!(SILENCE_FRAMES_BEFORE_STOP, 5);
        assert_eq!(SAMPLES_PER_FRAME, 48_000 / 50);
    }
}
