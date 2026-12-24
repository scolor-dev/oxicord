//! ハートビートの送信タイミング、ACK、往復時間。

use std::time::{Duration, SystemTime, UNIX_EPOCH};

use tokio::time::Instant;

/// ハートビートの送信タイミング、ACK、往復時間の管理。
#[derive(Debug)]
pub(crate) struct Heartbeat {
    interval: Duration,
    next: Instant,
    /// 最後に送った時刻。ACK が返ってきたら `None`。
    in_flight: Option<Instant>,
}

impl Heartbeat {
    /// 最初の 1 回は `interval * jitter` 後に送る (Discord の仕様)。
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

    /// 前回のハートビートに ACK が返ってきているか。
    /// 返ってきていないまま次を送る時刻になったら、接続は死んでいる (zombie)。
    pub fn is_acked(&self) -> bool {
        self.in_flight.is_none()
    }

    /// 送った。次の定期送信は今から 1 間隔後。
    ///
    /// ACK 待ちのものがあるうちに送った (op 1 で求められた) ときは、最初に送った時刻を
    /// 残す。上書きすると、前のものへの ACK で往復時間が短く出てしまう。
    pub fn on_sent(&mut self) {
        let now = Instant::now();
        self.in_flight.get_or_insert(now);
        self.next = now + self.interval;
    }

    /// ACK を受け取った。往復にかかった時間を返す。
    pub fn on_ack(&mut self) -> Option<Duration> {
        self.in_flight.take().map(|sent| sent.elapsed())
    }
}

/// 0.0 以上 1.0 未満の値。乱数の質は要らないので時刻から作る。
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
        // 頼んでいない ACK は数えない
        assert_eq!(hb.on_ack(), None);
    }

    #[tokio::test(start_paused = true)]
    async fn requested_heartbeat_keeps_first_send_time() {
        let mut hb = Heartbeat::new(Duration::from_secs(40));
        hb.on_sent();
        tokio::time::advance(Duration::from_millis(100)).await;
        // ACK 待ちのまま op 1 で求められて送る
        hb.on_sent();
        assert_eq!(hb.deadline(), Instant::now() + Duration::from_secs(40));
        assert!(!hb.is_acked());
        tokio::time::advance(Duration::from_millis(10)).await;
        // 最初に送ったものから数える
        assert_eq!(hb.on_ack(), Some(Duration::from_millis(110)));
        assert!(hb.is_acked());
    }
}
