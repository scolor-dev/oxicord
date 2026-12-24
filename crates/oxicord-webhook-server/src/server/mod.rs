//! The built-in HTTP server (`server` feature).
//!
//! It receives with hyper (HTTP/1) and runs as a tokio task in the same process. It is connected
//! to the outside by channels.
//!
//! # How connections are closed (lingering close)
//! Answering before the body has been fully read (404 / 405 / 413, etc.) leaves the unread body
//! in the socket. Closing as is makes the kernel send an RST, and the peer may lose even the
//! response it has already received. So hyper is not allowed to close the socket; after the
//! response only the sending side is closed (FIN), the rest is read and discarded, then the
//! socket is closed. Discarding is limited to [`LINGER_TIMEOUT`] and [`LINGER_LIMIT`].

mod config;
mod incoming;
mod service;

#[cfg(test)]
mod tests;

use std::future::{Future, poll_fn};
use std::io;
use std::net::SocketAddr;
use std::pin::Pin;
use std::sync::Arc;
use std::time::Duration;

use hyper::server::conn::http1;
use hyper::service::service_fn;
use hyper_util::rt::{TokioIo, TokioTimer};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream, ToSocketAddrs};
use tokio::sync::{mpsc, watch};
use tokio::task::JoinHandle;

use service::State;

pub use config::{TimeoutAction, WebhookServerConfig};
pub use incoming::{Incoming, Late, PendingInteraction, Responder, WebhookServerEvents};

/// The time limit for reading and discarding what the peer still sends after the response.
const LINGER_TIMEOUT: Duration = Duration::from_secs(2);
/// The limit on bytes read and discarded after the response.
const LINGER_LIMIT: u64 = 16 * 1024 * 1024;
/// The size of the buffer used for discarding.
const LINGER_BUFFER: usize = 8192;
/// How long to wait before accepting again after failing to accept a connection.
const ACCEPT_RETRY_DELAY: Duration = Duration::from_millis(100);

/// A started server.
pub struct WebhookServer {
    /// The handle for stopping the server and learning the listening address. Can be cloned and
    /// passed around. The server stops when every handle is dropped.
    pub handle: WebhookServerHandle,
    /// What arrives.
    pub events: WebhookServerEvents,
    /// The server task itself. Ends when stopped.
    pub task: JoinHandle<()>,
}

impl WebhookServer {
    /// Starts listening on `addr`. Fails if it cannot listen.
    pub async fn bind(addr: impl ToSocketAddrs, config: WebhookServerConfig) -> io::Result<Self> {
        let listener = TcpListener::bind(addr).await?;
        Self::serve(listener, config)
    }

    /// Starts with an already-listening `listener`.
    pub fn serve(listener: TcpListener, config: WebhookServerConfig) -> io::Result<Self> {
        let local_addr = listener.local_addr()?;
        let (events_tx, events) = incoming::channel();
        let (shutdown_tx, shutdown_rx) = watch::channel(false);
        let state = Arc::new(State {
            config,
            events: events_tx,
        });
        tracing::info!(%local_addr, "webhook server listening");
        let task = tokio::spawn(run(listener, state, shutdown_rx));
        Ok(Self {
            handle: WebhookServerHandle {
                shutdown: Arc::new(shutdown_tx),
                local_addr,
            },
            events,
            task,
        })
    }
}

/// The server handle.
#[derive(Debug, Clone)]
pub struct WebhookServerHandle {
    shutdown: Arc<watch::Sender<bool>>,
    local_addr: SocketAddr,
}

impl WebhookServerHandle {
    /// Stops the server. It stops accepting new connections, waits up to
    /// [`WebhookServerConfig::shutdown_timeout`] for in-flight requests to finish, then the task
    /// ends.
    pub fn shutdown(&self) {
        self.shutdown.send_replace(true);
    }

    /// The listening address (reveals the actual port when port 0 was given).
    #[must_use]
    pub fn local_addr(&self) -> SocketAddr {
        self.local_addr
    }
}

/// Waits for the stop signal (or for every handle to be dropped).
async fn stopped(shutdown: &mut watch::Receiver<bool>) {
    // `Err` means every handle was dropped. Treat that as a stop signal too
    let _ = shutdown.wait_for(|stop| *stop).await;
}

async fn run(listener: TcpListener, state: Arc<State>, mut shutdown: watch::Receiver<bool>) {
    // Each connection task holds a copy. When all are dropped, no connections are in flight
    let (alive, mut all_done) = mpsc::channel::<()>(1);
    loop {
        let accepted = tokio::select! {
            accepted = listener.accept() => accepted,
            () = stopped(&mut shutdown) => break,
        };
        let (stream, peer) = match accepted {
            Ok(accepted) => accepted,
            Err(e) => {
                // Out of file descriptors, etc. Wait a little and keep accepting
                tracing::warn!(
                    error = &e as &dyn std::error::Error,
                    "failed to accept connection"
                );
                tokio::time::sleep(ACCEPT_RETRY_DELAY).await;
                continue;
            }
        };
        let state = state.clone();
        let shutdown = shutdown.clone();
        let alive = alive.clone();
        tokio::spawn(async move {
            serve_connection(stream, peer, state, shutdown).await;
            drop(alive);
        });
    }
    drop(listener);
    drop(alive);
    tracing::info!("webhook server shutting down");
    tokio::select! {
        _ = all_done.recv() => {}
        () = tokio::time::sleep(state.config.shutdown_timeout) => {
            tracing::warn!("timed out waiting for in-flight requests");
        }
    }
}

/// Handles one connection. On the stop signal, answers the in-flight request, then closes.
async fn serve_connection(
    stream: TcpStream,
    peer: SocketAddr,
    state: Arc<State>,
    mut shutdown: watch::Receiver<bool>,
) {
    let header_read_timeout = state.config.header_read_timeout;
    // poll_without_shutdown requires an Unpin Future, so box it
    let service = service_fn(move |request| {
        let future: Pin<Box<dyn Future<Output = _> + Send>> =
            Box::pin(service::handle(state.clone(), request));
        future
    });
    let mut connection = http1::Builder::new()
        .timer(TokioTimer::new())
        .header_read_timeout(header_read_timeout)
        .serve_connection(TokioIo::new(stream), service);
    let mut stopping = false;
    let result = loop {
        tokio::select! {
            result = poll_fn(|cx| connection.poll_without_shutdown(cx)) => break result,
            () = stopped(&mut shutdown), if !stopping => {
                stopping = true;
                Pin::new(&mut connection).graceful_shutdown();
            }
        }
    };
    if let Err(e) = result {
        tracing::debug!(
            %peer,
            error = &e as &dyn std::error::Error,
            "connection ended with an error"
        );
    }
    let stream = connection.into_parts().io.into_inner();
    linger(stream).await;
}

/// Closes the sending side (FIN), reads and discards the rest until the peer closes, then closes.
async fn linger(mut stream: TcpStream) {
    if stream.shutdown().await.is_err() {
        return;
    }
    let drain = async {
        let mut buf = [0u8; LINGER_BUFFER];
        let mut total = 0u64;
        while total < LINGER_LIMIT {
            match stream.read(&mut buf).await {
                Ok(0) | Err(_) => break,
                Ok(n) => total += n as u64,
            }
        }
    };
    let _ = tokio::time::timeout(LINGER_TIMEOUT, drain).await;
}
