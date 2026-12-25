//! What the server hands to the app.

use std::fmt;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use oxicord_model::{Interaction, InteractionResponse};
use tokio::sync::{mpsc, oneshot};
use tokio::time::Instant;

use crate::request::ReceivedEvent;

/// What arrived at the server (signature verified and typed).
///
/// The server answers `PING`, so it never comes here.
#[derive(Debug)]
#[non_exhaustive]
pub enum Incoming {
    /// An interaction. Answer it with [`PendingInteraction::respond`].
    Interaction(PendingInteraction),
    /// A Webhook Events event. The server has already returned 204.
    Event(ReceivedEvent),
}

/// An interaction waiting for an answer.
///
/// If not answered by [`Responder::deadline`], the server answers instead
/// ([`TimeoutAction`](crate::TimeoutAction)). Dropping it without answering makes the server
/// return 500 at once.
#[derive(Debug)]
pub struct PendingInteraction {
    /// The interaction that arrived.
    pub interaction: Box<Interaction>,
    /// The responder.
    pub responder: Responder,
}

impl PendingInteraction {
    /// Answers ([`Responder::respond`]).
    pub fn respond(self, response: InteractionResponse) -> Result<(), Late> {
        self.responder.respond(response)
    }
}

/// Answers an interaction (usable only once).
pub struct Responder {
    pub(crate) tx: oneshot::Sender<InteractionResponse>,
    pub(crate) deadline: Instant,
}

impl Responder {
    /// Answers as the HTTP response.
    ///
    /// If the server has already answered because of the timeout (or Discord closed the
    /// connection), the given response is returned in [`Late`]. In that case answer over REST
    /// (with `TimeoutAction::Defer`, by a followup or by editing the original response; with
    /// `Fail`, the interaction has already failed).
    pub fn respond(self, response: InteractionResponse) -> Result<(), Late> {
        self.tx.send(response).map_err(|response| Late {
            response: Box::new(response),
        })
    }

    /// The time at which the server answers instead.
    #[must_use]
    pub fn deadline(&self) -> Instant {
        self.deadline
    }

    /// Whether it can still be answered (not timed out, connection not closed).
    #[must_use]
    pub fn is_open(&self) -> bool {
        !self.tx.is_closed() && Instant::now() < self.deadline
    }
}

impl fmt::Debug for Responder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Responder")
            .field("deadline", &self.deadline)
            .finish_non_exhaustive()
    }
}

/// The answer was too late. Returns the given response as is.
#[derive(Debug, Clone, PartialEq, thiserror::Error)]
#[error("too late to respond over HTTP (timed out or the connection closed)")]
#[non_exhaustive]
pub struct Late {
    /// The given response (usable when answering over REST).
    pub response: Box<InteractionResponse>,
}

/// Warns every this many items.
const BACKLOG_WARN_STEP: usize = 1000;

/// Creates the channel from the server to the app.
pub(crate) fn channel() -> (IncomingSender, WebhookServerEvents) {
    let (tx, rx) = mpsc::unbounded_channel();
    let backlog = Arc::new(AtomicUsize::new(0));
    (
        IncomingSender {
            tx,
            backlog: backlog.clone(),
        },
        WebhookServerEvents { rx, backlog },
    )
}

/// The sender the server uses to pass what arrived to the app. Warns every so many items when
/// the receiving side is stuck.
pub(crate) struct IncomingSender {
    tx: mpsc::UnboundedSender<Incoming>,
    backlog: Arc<AtomicUsize>,
}

impl IncomingSender {
    /// Returns `false` if the receiver is gone.
    pub(crate) fn send(&self, item: Incoming) -> bool {
        // Count first, then send. Counting after sending lets the receiving side read and
        // decrement in between, which can take the count below 0
        let pending = self.backlog.fetch_add(1, Ordering::Relaxed) + 1;
        if self.tx.send(item).is_err() {
            self.backlog.fetch_sub(1, Ordering::Relaxed);
            return false;
        }
        if pending.is_multiple_of(BACKLOG_WARN_STEP) {
            tracing::warn!(
                pending,
                "webhook requests are piling up; is the receiver stuck?"
            );
        }
        true
    }
}

/// The receiver of what arrived at the server.
///
/// Unbounded (only verified items, that is, those Discord sent, go in).
/// If items pile up unreceived, a warning is logged every so many.
/// Once it is dropped, the server returns 503 to subsequent requests.
#[derive(Debug)]
pub struct WebhookServerEvents {
    rx: mpsc::UnboundedReceiver<Incoming>,
    backlog: Arc<AtomicUsize>,
}

impl WebhookServerEvents {
    /// The next item that arrived. `None` once the server stops.
    pub async fn recv(&mut self) -> Option<Incoming> {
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

    /// The number of items not yet received.
    #[must_use]
    pub fn pending(&self) -> usize {
        self.backlog.load(Ordering::Relaxed)
    }
}
