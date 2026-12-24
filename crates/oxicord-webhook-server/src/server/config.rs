//! Settings for the built-in server.

use std::time::Duration;

use crate::verify::Verifier;

/// What the server returns instead when time runs out without the app answering an interaction.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
#[non_exhaustive]
pub enum TimeoutAction {
    /// Returns 500 (the default). The user sees "The application did not respond".
    ///
    /// The missing answer is visible as is, so gaps get noticed.
    #[default]
    Fail,
    /// Defers instead (says the answer comes later).
    ///
    /// Returns "thinking" (`DEFERRED_CHANNEL_MESSAGE_WITH_SOURCE`) for commands and modals,
    /// `DEFERRED_UPDATE_MESSAGE` for components and empty choices for autocomplete
    /// (autocomplete cannot be deferred). Returns 500 for any other kind.
    ///
    /// The app answers later with a followup or by editing the original response over REST
    /// (oxicord-rest), within 15 minutes. Otherwise the user keeps seeing "thinking".
    Defer,
}

/// The default path of the interaction endpoint.
const DEFAULT_INTERACTIONS_PATH: &str = "/interactions";
/// The default path of the Webhook Events endpoint.
const DEFAULT_EVENTS_PATH: &str = "/events";
/// The default body size limit (1 MiB).
const DEFAULT_BODY_LIMIT: usize = 1024 * 1024;
/// The default time to wait for the app's answer. Shorter than Discord's 3-second cutoff by the
/// network time.
const DEFAULT_RESPONSE_TIMEOUT: Duration = Duration::from_millis(2500);
/// The default time to finish reading the request head (headers).
const DEFAULT_HEADER_READ_TIMEOUT: Duration = Duration::from_secs(10);
/// The default time to finish reading the body.
const DEFAULT_BODY_READ_TIMEOUT: Duration = Duration::from_secs(10);
/// The default time to wait for in-flight requests to finish on shutdown.
const DEFAULT_SHUTDOWN_TIMEOUT: Duration = Duration::from_secs(5);

/// Settings for the built-in server.
#[derive(Debug, Clone)]
pub struct WebhookServerConfig {
    pub(crate) verifier: Verifier,
    pub(crate) interactions_path: Option<String>,
    pub(crate) events_path: Option<String>,
    pub(crate) body_limit: usize,
    pub(crate) response_timeout: Duration,
    pub(crate) on_timeout: TimeoutAction,
    pub(crate) header_read_timeout: Duration,
    pub(crate) body_read_timeout: Duration,
    pub(crate) shutdown_timeout: Duration,
}

impl WebhookServerConfig {
    /// The default settings: endpoints at `/interactions` and `/events`, bodies up to 1 MiB,
    /// waiting 2.5 seconds for the app's answer and returning 500 if none comes.
    #[must_use]
    pub fn new(verifier: Verifier) -> Self {
        Self {
            verifier,
            interactions_path: Some(DEFAULT_INTERACTIONS_PATH.into()),
            events_path: Some(DEFAULT_EVENTS_PATH.into()),
            body_limit: DEFAULT_BODY_LIMIT,
            response_timeout: DEFAULT_RESPONSE_TIMEOUT,
            on_timeout: TimeoutAction::Fail,
            header_read_timeout: DEFAULT_HEADER_READ_TIMEOUT,
            body_read_timeout: DEFAULT_BODY_READ_TIMEOUT,
            shutdown_timeout: DEFAULT_SHUTDOWN_TIMEOUT,
        }
    }

    /// The path of the interaction endpoint (starts with `/`; `/interactions` by default).
    /// `None` disables it (404).
    #[must_use]
    pub fn interactions_path(mut self, path: Option<&str>) -> Self {
        self.interactions_path = path.map(normalize);
        self
    }

    /// The path of the Webhook Events endpoint (starts with `/`; `/events` by default).
    /// `None` disables it (404).
    #[must_use]
    pub fn events_path(mut self, path: Option<&str>) -> Self {
        self.events_path = path.map(normalize);
        self
    }

    /// The body size limit (bytes; 1 MiB by default). 413 when exceeded.
    #[must_use]
    pub fn body_limit(mut self, limit: usize) -> Self {
        self.body_limit = limit;
        self
    }

    /// How long to wait for the app's answer after an interaction arrives (2.5 seconds by default).
    ///
    /// Discord gives up at 3 seconds, so keep it shorter (leaving time for the request and the
    /// response to travel).
    #[must_use]
    pub fn response_timeout(mut self, timeout: Duration) -> Self {
        self.response_timeout = timeout;
        self
    }

    /// What to return when [`response_timeout`](Self::response_timeout) passes without the app
    /// answering ([`TimeoutAction::Fail`] by default).
    #[must_use]
    pub fn on_timeout(mut self, action: TimeoutAction) -> Self {
        self.on_timeout = action;
        self
    }

    /// The time to finish reading the request head (headers) (10 seconds by default). The
    /// connection is closed when exceeded.
    #[must_use]
    pub fn header_read_timeout(mut self, timeout: Duration) -> Self {
        self.header_read_timeout = timeout;
        self
    }

    /// The time to finish reading the body (10 seconds by default). 408 when exceeded.
    #[must_use]
    pub fn body_read_timeout(mut self, timeout: Duration) -> Self {
        self.body_read_timeout = timeout;
        self
    }

    /// The time to wait for in-flight requests to finish on shutdown (5 seconds by default).
    #[must_use]
    pub fn shutdown_timeout(mut self, timeout: Duration) -> Self {
        self.shutdown_timeout = timeout;
        self
    }
}

/// Prepends `/`.
fn normalize(path: &str) -> String {
    if path.starts_with('/') {
        path.to_owned()
    } else {
        format!("/{path}")
    }
}
