//! Gateway の送信制限 (コマンドを送る回数の調整)。

use std::collections::VecDeque;
use std::time::Duration;

use tokio::time::Instant;

/// 送信制限を数える時間の幅。
const WINDOW: Duration = Duration::from_secs(60);

/// [`WINDOW`] の間にコマンドを送ってよい回数。Discord の上限 (120 回) のうち、
/// ハートビート (最短 41 秒ごとでも 2 回) と Identify / Resume の分を残す。
const COMMAND_LIMIT: usize = 115;

/// Gateway の送信制限 (60 秒あたり 120 回、超えると 4008 で切られる)。
///
/// ハートビートは必ず送れるように、コマンドにはそれより少ない上限をかける。
#[derive(Debug)]
pub(crate) struct RateLimiter {
    window: Duration,
    command_limit: usize,
    sent: VecDeque<Instant>,
}

impl RateLimiter {
    pub fn new() -> Self {
        Self::with_limits(WINDOW, COMMAND_LIMIT)
    }

    fn with_limits(window: Duration, command_limit: usize) -> Self {
        Self {
            window,
            command_limit,
            sent: VecDeque::new(),
        }
    }

    fn prune(&mut self) {
        let now = Instant::now();
        while let Some(&front) = self.sent.front() {
            if now.duration_since(front) >= self.window {
                self.sent.pop_front();
            } else {
                break;
            }
        }
    }

    /// 送信したことを記録する。ハートビートも Identify もここを通す。
    pub fn record(&mut self) {
        self.prune();
        self.sent.push_back(Instant::now());
    }

    /// コマンドを今送れるか。
    pub fn has_command_capacity(&mut self) -> bool {
        self.prune();
        self.sent.len() < self.command_limit
    }

    /// 次に枠が空く時刻。
    pub fn next_free(&self) -> Instant {
        self.sent
            .front()
            .map_or_else(Instant::now, |&t| t + self.window)
    }

    /// 接続し直したら数え直す (制限は接続ごと)。
    pub fn reset(&mut self) {
        self.sent.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test(start_paused = true)]
    async fn limits_commands_within_window() {
        let mut rl = RateLimiter::with_limits(Duration::from_secs(60), 2);
        assert!(rl.has_command_capacity());
        rl.record();
        tokio::time::advance(Duration::from_secs(10)).await;
        rl.record();
        assert!(!rl.has_command_capacity());
        assert_eq!(rl.next_free(), Instant::now() + Duration::from_secs(50));

        tokio::time::advance(Duration::from_secs(50)).await;
        assert!(rl.has_command_capacity());
        rl.reset();
        assert!(rl.sent.is_empty());
    }
}
