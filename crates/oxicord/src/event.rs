//! The receiver that hands over Gateway events in typed form.
//!
//! oxicord-gateway passes Dispatch on as "name and raw JSON" (so that unused events need not be
//! parsed). The app wants every event typed, so here they are turned into [`DispatchEvent`] when
//! received, then handed over.
//! A background task ([`pump`]) does the receiving and also shows events to the voice join steps
//! (with the `voice` feature).
//!
//! Which shard an event came from is omitted by [`Events::recv`] and available from
//! [`Events::recv_with_shard`] (always shard 0 with a single connection).

use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use oxicord_gateway::{Dispatch, GatewayDisconnected, GatewayEvent, ShardEvents};
use oxicord_model::{DispatchEvent, Ready};
use tokio::sync::mpsc;

#[cfg(feature = "voice")]
use crate::voice::VoiceRouter;

/// An event from the Gateway.
///
/// With shards, connection events (`Ready` / `Resumed` / `Disconnected`) arrive per shard.
/// [`Events::recv_with_shard`] tells which shard each belongs to.
#[derive(Debug, Clone)]
#[non_exhaustive]
pub enum Event {
    /// A new session started (Identify succeeded). Arrives per shard.
    Ready(Box<Ready>),
    /// A dropped session was resumed. Missed events have arrived before this.
    Resumed,
    /// The connection dropped. The Gateway reconnects on its own (other shards are unaffected).
    Disconnected(GatewayDisconnected),
    /// Any other Dispatch (op 0), typed.
    ///
    /// Event names that are not typed yet (unknown) become [`DispatchEvent::Unknown`], holding
    /// the name and the JSON body as they are.
    Dispatch(DispatchEvent),
    /// The event name is known, but the body did not fit the type.
    ///
    /// Happens when Discord changes the shape of a field, for example. A warning is also logged.
    /// The body can be seen with [`Dispatch::raw`].
    Undecodable(Undecodable),
}

/// An event tagged with the shard it came from (received with [`Events::recv_with_shard`]).
#[derive(Debug, Clone)]
pub struct ShardEvent {
    /// The number of the shard it arrived on (from 0). Events without a guild (DMs, etc.) arrive on
    /// shard 0.
    pub shard: u32,
    /// The event that arrived.
    pub event: Event,
}

/// A Dispatch that could not be typed.
#[derive(Debug, Clone)]
pub struct Undecodable {
    /// The event as it arrived (name, sequence number, JSON body).
    pub dispatch: Dispatch,
    /// Why it could not be typed (the serde error description).
    pub error: String,
}

impl Event {
    /// Types a Gateway event. Returns `None` if the Gateway has gained a kind of event this crate
    /// does not know.
    fn from_gateway(event: GatewayEvent) -> Option<Self> {
        Some(match event {
            GatewayEvent::Ready(ready) => Self::Ready(ready),
            GatewayEvent::Resumed => Self::Resumed,
            GatewayEvent::Disconnected(d) => Self::Disconnected(d),
            GatewayEvent::Dispatch(dispatch) => match dispatch.event() {
                Ok(event) => Self::Dispatch(event),
                Err(e) => {
                    tracing::warn!(
                        event = %dispatch.name,
                        seq = dispatch.seq,
                        error = &e as &dyn std::error::Error,
                        "failed to decode a gateway event"
                    );
                    Self::Undecodable(Undecodable {
                        dispatch,
                        error: e.to_string(),
                    })
                }
            },
            other => {
                tracing::warn!(?other, "skipping a gateway event this crate does not know");
                return None;
            }
        })
    }
}

/// Warns every this many events.
const BACKLOG_WARN_STEP: usize = 1000;

/// The task that types Gateway events and passes them to the app's receiver.
///
/// It also shows them here to the waiting in voice joins ([`Discord::join`](crate::Discord::join)).
/// It is a separate task from the app's receiver so that the join steps progress even when the
/// app is not reading events (for example, while awaiting `join` inside event handling).
pub(crate) async fn pump(
    mut gateway: ShardEvents,
    tx: mpsc::UnboundedSender<ShardEvent>,
    backlog: Arc<AtomicUsize>,
    #[cfg(feature = "voice")] voice: Arc<VoiceRouter>,
) {
    while let Some(oxicord_gateway::ShardEvent { shard, event }) = gateway.recv().await {
        let Some(event) = Event::from_gateway(event) else {
            continue;
        };
        #[cfg(feature = "voice")]
        voice.observe(&event).await;
        let pending = backlog.fetch_add(1, Ordering::Relaxed) + 1;
        if tx.send(ShardEvent { shard, event }).is_err() {
            // The app dropped the receiver. Keep reading for the voice steps
            backlog.fetch_sub(1, Ordering::Relaxed);
            continue;
        }
        if pending.is_multiple_of(BACKLOG_WARN_STEP) {
            tracing::warn!(
                pending,
                "typed events are piling up; is the receiver stuck?"
            );
        }
    }
}

/// The receiver of events from the Gateway.
#[derive(Debug)]
pub struct Events {
    rx: mpsc::UnboundedReceiver<ShardEvent>,
    backlog: Arc<AtomicUsize>,
}

impl Events {
    pub(crate) fn new(rx: mpsc::UnboundedReceiver<ShardEvent>, backlog: Arc<AtomicUsize>) -> Self {
        Self { rx, backlog }
    }

    /// Waits for the next event. Returns `None` when the Gateway task (all shards) ends.
    ///
    /// Omits which shard it came from. Use [`recv_with_shard`](Self::recv_with_shard) to know.
    pub async fn recv(&mut self) -> Option<Event> {
        Some(self.recv_with_shard().await?.event)
    }

    /// Waits for the next event together with the number of the shard it arrived on.
    pub async fn recv_with_shard(&mut self) -> Option<ShardEvent> {
        let event = self.rx.recv().await?;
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
        Some(event)
    }

    /// The number of events not yet received.
    #[must_use]
    pub fn pending(&self) -> usize {
        self.backlog.load(Ordering::Relaxed)
    }
}
