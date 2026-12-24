//! Send pacing: one frame every 20 ms.
//!
//! Discord audio is sent as 48 kHz, 20 ms Opus frames (960 samples). Sending too fast or too slow
//! makes the receiving side cut out or back up.

use std::time::Duration;

use tokio::time::Instant;

/// The length of one frame.
pub const FRAME_DURATION: Duration = Duration::from_millis(20);

/// The number of samples in one frame (48 kHz × 20 ms). The RTP timestamp advances by this much.
pub const SAMPLES_PER_FRAME: u32 = 960;

/// A silent Opus frame.
pub const SILENCE_FRAME: [u8; 3] = [0xF8, 0xFF, 0xFE];

/// The number of silence frames sent before stopping.
///
/// Stopping abruptly makes the receiver's Opus decoder try to interpolate across the gap until
/// sending resumes, which sounds wrong, so five silence frames are sent before stopping.
pub const SILENCE_FRAMES_BEFORE_STOP: usize = 5;

/// When the lag grows beyond this, frames are skipped instead of catching up (sending in a burst).
pub const MAX_LAG: Duration = Duration::from_millis(100);

/// A timer that signals when to send, every 20 ms.
///
/// Unlike tokio's `Interval`, it handles lag in two tiers.
/// - With a small lag (up to [`MAX_LAG`]), it catches up by firing back to back
///   (like `MissedTickBehavior::Burst`). The receiver's buffer absorbs a small lag.
/// - With a large lag (it was stalled, or nothing was sent for a while), it does not catch up but
///   restarts counting from now and returns the number of skipped frames. For those, only the
///   timestamp is advanced with [`Outgoing::skip_frames`](crate::Outgoing::skip_frames). Sending
///   them in a burst would make the receiver play them all at once, which is hard to listen to.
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
    /// Creates a pacer whose first tick comes immediately.
    #[must_use]
    pub fn new() -> Self {
        Self {
            next: Instant::now(),
        }
    }

    /// Waits until it is time to send the next frame. Returns the number of skipped frames
    /// (usually 0).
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
        // Three frames (60 ms) behind
        tokio::time::advance(Duration::from_millis(60)).await;
        // The missed ticks come back to back without waiting
        assert_eq!(p.tick().await, 0);
        assert_eq!(p.tick().await, 0);
        assert_eq!(p.tick().await, 0);
        assert_eq!(Instant::now() - start, Duration::from_millis(60));
        // Once caught up, every 20 ms again
        assert_eq!(p.tick().await, 0);
        assert_eq!(Instant::now() - start, Duration::from_millis(80));
    }

    #[tokio::test(start_paused = true)]
    async fn skips_after_a_long_pause() {
        let start = Instant::now();
        let mut p = Pacer::new();
        p.tick().await;
        // Stalled for one second
        tokio::time::advance(Duration::from_secs(1)).await;
        // 980 ms behind schedule (20 ms) = skip 49 frames and send right away
        assert_eq!(p.tick().await, 49);
        assert_eq!(Instant::now() - start, Duration::from_secs(1));
        // Every 20 ms from there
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
