//! The channel that receives events from the Gateway.
//!
//! Its capacity is unbounded so that heartbeats never stop. If the receiving side stalls,
//! events pile up, so a warning is logged every fixed number of events.
//!
//! A single connection is received with [`GatewayEvents`]; multiple shards with [`ShardEvents`].
//! With shards, all shards send to one channel.

use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use tokio::sync::mpsc;

use crate::event::GatewayEvent;

/// A warning is logged every this many events.
const BACKLOG_WARN_STEP: usize = 1000;

pub(crate) fn channel<T>() -> (Sender<T>, Receiver<T>) {
    let (tx, rx) = mpsc::unbounded_channel();
    let backlog = Arc::new(AtomicUsize::new(0));
    (
        Sender {
            tx,
            backlog: backlog.clone(),
        },
        Receiver { rx, backlog },
    )
}

pub(crate) struct Sender<T> {
    tx: mpsc::UnboundedSender<T>,
    backlog: Arc<AtomicUsize>,
}

// The sender can be cloned even if T is not Clone (derive would require T: Clone)
impl<T> Clone for Sender<T> {
    fn clone(&self) -> Self {
        Self {
            tx: self.tx.clone(),
            backlog: self.backlog.clone(),
        }
    }
}

impl<T> Sender<T> {
    /// Returns `false` if the receiver is gone.
    pub fn send(&self, item: T) -> bool {
        // Count first, then push. Counting after pushing lets the receiving side read and
        // decrement in between, which can make the count go below 0
        let pending = self.backlog.fetch_add(1, Ordering::Relaxed) + 1;
        if self.tx.send(item).is_err() {
            self.backlog.fetch_sub(1, Ordering::Relaxed);
            return false;
        }
        if pending.is_multiple_of(BACKLOG_WARN_STEP) {
            tracing::warn!(
                pending,
                "gateway events are piling up; is the receiver stuck?"
            );
        }
        true
    }
}

#[derive(Debug)]
pub(crate) struct Receiver<T> {
    rx: mpsc::UnboundedReceiver<T>,
    backlog: Arc<AtomicUsize>,
}

impl<T> Receiver<T> {
    async fn recv(&mut self) -> Option<T> {
        let item = self.rx.recv().await?;
        // Never decrement below 0, just in case. A loop instead of fetch_update,
        // which newer Rust deprecates; its replacement try_update is newer than the MSRV
        let mut n = self.backlog.load(Ordering::Relaxed);
        while n > 0 {
            match self
                .backlog
                .compare_exchange_weak(n, n - 1, Ordering::Relaxed, Ordering::Relaxed)
            {
                Ok(_) => break,
                Err(actual) => n = actual,
            }
        }
        Some(item)
    }

    fn pending(&self) -> usize {
        self.backlog.load(Ordering::Relaxed)
    }
}

/// Where a connection (Runner) sends events. With shards, events are tagged with the shard number.
pub(crate) enum EventSender {
    Single(Sender<GatewayEvent>),
    Shard { id: u32, tx: Sender<ShardEvent> },
}

impl EventSender {
    /// Returns `false` if the receiver is gone.
    pub fn send(&self, event: GatewayEvent) -> bool {
        match self {
            Self::Single(tx) => tx.send(event),
            Self::Shard { id, tx } => tx.send(ShardEvent { shard: *id, event }),
        }
    }
}

/// The receiver of events from the Gateway.
#[derive(Debug)]
pub struct GatewayEvents(pub(crate) Receiver<GatewayEvent>);

impl GatewayEvents {
    /// Waits for the next event. Returns `None` once the Gateway task has ended.
    pub async fn recv(&mut self) -> Option<GatewayEvent> {
        self.0.recv().await
    }

    /// Returns the number of events not yet received.
    #[must_use]
    pub fn pending(&self) -> usize {
        self.0.pending()
    }
}

/// An event tagged with the shard it arrived on.
#[derive(Debug, Clone)]
pub struct ShardEvent {
    /// The number of the shard it arrived on (from 0).
    pub shard: u32,
    /// The received event.
    pub event: GatewayEvent,
}

/// A receiver merging the events from all shards.
///
/// Events from the same shard are in arrival order. The order across shards is unspecified.
#[derive(Debug)]
pub struct ShardEvents(pub(crate) Receiver<ShardEvent>);

impl ShardEvents {
    /// Waits for the next event. Returns `None` once the tasks of all shards have ended.
    pub async fn recv(&mut self) -> Option<ShardEvent> {
        self.0.recv().await
    }

    /// Returns the number of events not yet received (the total over all shards).
    #[must_use]
    pub fn pending(&self) -> usize {
        self.0.pending()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn tracks_backlog() {
        let (tx, rx) = channel();
        let mut rx = GatewayEvents(rx);
        assert!(tx.send(GatewayEvent::Resumed));
        assert!(tx.send(GatewayEvent::Resumed));
        assert_eq!(rx.pending(), 2);
        rx.recv().await.unwrap();
        assert_eq!(rx.pending(), 1);
        drop(rx);
        assert!(!tx.send(GatewayEvent::Resumed));
    }

    /// Even if the sender stops right after "pushing into the channel" and the receiver reads first,
    /// the count does not go below 0 (previously the usize wrapped around here and panicked in debug builds).
    #[tokio::test]
    async fn backlog_does_not_underflow_when_receiver_wins_the_race() {
        let (tx, mut rx) = channel();
        // Reproduces the middle of Sender::send (before counting)
        tx.tx.send(GatewayEvent::Resumed).unwrap();
        rx.recv().await.unwrap();
        assert_eq!(rx.pending(), 0);
        // Counting still works normally afterwards
        assert!(tx.send(GatewayEvent::Resumed));
        assert_eq!(rx.pending(), 1);
    }

    /// A shard sender tags events with its number and sends to the same receiver.
    #[tokio::test]
    async fn shard_senders_tag_events() {
        let (tx, rx) = channel();
        let mut rx = ShardEvents(rx);
        let a = EventSender::Shard {
            id: 0,
            tx: tx.clone(),
        };
        let b = EventSender::Shard { id: 1, tx };
        assert!(b.send(GatewayEvent::Resumed));
        assert!(a.send(GatewayEvent::Resumed));
        assert_eq!(rx.pending(), 2);
        assert_eq!(rx.recv().await.unwrap().shard, 1);
        assert_eq!(rx.recv().await.unwrap().shard, 0);
        drop(rx);
        assert!(!a.send(GatewayEvent::Resumed));
    }
}
