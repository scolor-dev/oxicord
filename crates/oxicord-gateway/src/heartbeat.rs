//! Heartbeat send timing, ACKs, and round-trip time.

use std::time::{Duration, SystemTime, UNIX_EPOCH};

use tokio::time::Instant;

/// Tracks heartbeat send timing, ACKs, and round-trip time.
#[derive(Debug)]
pub(crate) struct Heartbeat {
    interval: Duration,
    next: Instant,
    /// When the last heartbeat was sent. `None` once the ACK has come back.
    in_flight: Option<Instant>,
}

impl Heartbeat {
    /// The first heartbeat is sent after `interval * jitter` (per Discord's spec).
    pub fn new(interval: Duration) -> Self {
        Self {
            interval,
            next: Instant::now() + interval.mul_f64(jitter()),
            in_flight: None,
        }
    }

    pub fn deadline(&self) -> Instant {
        self.next
    }

    /// Returns whether the previous heartbeat has been acknowledged.
    /// If it is time to send the next one and no ACK has come back, the connection is dead (zombie).
    pub fn is_acked(&self) -> bool {
        self.in_flight.is_none()
    }

    /// Records a send. The next regular send is one interval from now.
    ///
    /// When sent while one is still awaiting an ACK (requested by op 1), the time of the first send
    /// is kept. Overwriting it would make the round-trip time look shorter on the ACK for the earlier one.
    pub fn on_sent(&mut self) {
        let now = Instant::now();
        self.in_flight.get_or_insert(now);
        self.next = now + self.interval;
    }

    /// Records a received ACK. Returns the round-trip time.
    pub fn on_ack(&mut self) -> Option<Duration> {
        self.in_flight.take().map(|sent| sent.elapsed())
    }
}

/// A value in [0.0, 1.0). Random quality does not matter, so it is derived from the clock.
pub(crate) fn jitter() -> f64 {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.subsec_nanos());
    f64::from(nanos) / 1_000_000_000.0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn jitter_in_range() {
        assert!((0.0..1.0).contains(&jitter()));
    }

    #[tokio::test(start_paused = true)]
    async fn tracks_ack_and_latency() {
        let mut hb = Heartbeat::new(Duration::from_secs(40));
        assert!(hb.deadline() <= Instant::now() + Duration::from_secs(40));
        assert!(hb.is_acked());
        hb.on_sent();
        assert!(!hb.is_acked());
        assert_eq!(hb.deadline(), Instant::now() + Duration::from_secs(40));
        tokio::time::advance(Duration::from_millis(120)).await;
        assert_eq!(hb.on_ack(), Some(Duration::from_millis(120)));
        assert!(hb.is_acked());
        // An unrequested ACK is not counted
        assert_eq!(hb.on_ack(), None);
    }

    #[tokio::test(start_paused = true)]
    async fn requested_heartbeat_keeps_first_send_time() {
        let mut hb = Heartbeat::new(Duration::from_secs(40));
        hb.on_sent();
        tokio::time::advance(Duration::from_millis(100)).await;
        // Requested by op 1 and sent while still awaiting an ACK
        hb.on_sent();
        assert_eq!(hb.deadline(), Instant::now() + Duration::from_secs(40));
        assert!(!hb.is_acked());
        tokio::time::advance(Duration::from_millis(10)).await;
        // Counted from the first send
        assert_eq!(hb.on_ack(), Some(Duration::from_millis(110)));
        assert!(hb.is_acked());
    }
}
