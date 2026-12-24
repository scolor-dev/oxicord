//! The Gateway send limit (pacing how many commands are sent).

use std::collections::VecDeque;
use std::time::Duration;

use tokio::time::Instant;

/// The time window over which the send limit is counted.
const WINDOW: Duration = Duration::from_secs(60);

/// How many commands may be sent within [`WINDOW`]. Of Discord's limit (120), this leaves room for
/// heartbeats (2 even at the shortest interval of 41 seconds) and Identify / Resume.
const COMMAND_LIMIT: usize = 115;

/// The Gateway send limit (120 per 60 seconds; exceeding it gets the connection closed with 4008).
///
/// Commands get a lower limit so that heartbeats can always be sent.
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

    /// Records a send. Heartbeats and Identify go through here too.
    pub fn record(&mut self) {
        self.prune();
        self.sent.push_back(Instant::now());
    }

    /// Returns whether a command can be sent now.
    pub fn has_command_capacity(&mut self) -> bool {
        self.prune();
        self.sent.len() < self.command_limit
    }

    /// Returns the time when the next slot frees up.
    pub fn next_free(&self) -> Instant {
        self.sent
            .front()
            .map_or_else(Instant::now, |&t| t + self.window)
    }

    /// Starts counting over after reconnecting (the limit is per connection).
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
