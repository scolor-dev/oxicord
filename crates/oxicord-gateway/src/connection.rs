//! Establishing connections, the receive loop, and reconnection.
//!
//! ```text
//! Connect ─▶ Hello(op10) ─▶ start heartbeats ─▶ Identify(op2) / Resume(op6)
//!                                                 │
//!                                          Ready / Resumed ─▶ Dispatch(op0) receive loop
//! ```
//!
//! When disconnected (closed by Discord, the transport cut, no ACK, op 7 / op 9),
//! it starts over with Resume or Identify depending on the close code. Only unrecoverable close codes
//! (an invalid token, etc.) end the task.
//!
//! The receive state ([`Decoder`]) is created per connection, and every binary message from Hello until
//! the disconnect goes through it (decompressing, and converting ETF to JSON). Outgoing payloads are put into
//! the chosen format with [`codec::message`] (text for JSON, binary for ETF).
//!
//! Identify is sent after reserving a time with the [`IdentifyLimiter`] (shards with the same key are
//! spaced 5 seconds apart). The wait happens after Hello, and heartbeats are still sent while waiting. Resume does not wait.

use std::time::Duration;

use futures_util::stream::{SplitSink, SplitStream};
use futures_util::{SinkExt, StreamExt};
use serde::Serialize;
use serde_json::value::RawValue;
use tokio::net::TcpStream;
use tokio::sync::{mpsc, watch};
use tokio::time::{Instant, sleep, sleep_until, timeout};
use tokio_tungstenite::tungstenite::protocol::CloseFrame;
use tokio_tungstenite::tungstenite::protocol::frame::coding::CloseCode;
use tokio_tungstenite::tungstenite::{self, Message as WsMessage};
use tokio_tungstenite::{MaybeTlsStream, WebSocketStream, connect_async};

use crate::channel::EventSender;
use crate::close_code::{CloseAction, classify};
use crate::codec::{self, DecodeError, Decoder};
use crate::command::Command;
use crate::config::GatewayConfig;
use crate::error::{ConnectionError, Error};
use crate::event::{Dispatch, GatewayDisconnected, GatewayEvent};
use crate::heartbeat::{Heartbeat, jitter};
use crate::payload::{self, Hello, Incoming, ReadySession, Resume, opcode};
use crate::ratelimit::RateLimiter;
use crate::session::Session;
use crate::shard::{IdentifyLimiter, ShardId};

type Ws = WebSocketStream<MaybeTlsStream<TcpStream>>;
type Sink = SplitSink<Ws, WsMessage>;
type Stream = SplitStream<Ws>;

/// Closing with 1000 / 1001 invalidates the session, so this code is used when we want to Resume.
const CLOSE_RESUMABLE: u16 = 4000;
/// The close code for a normal close (when shutting down).
const CLOSE_NORMAL: u16 = 1000;

/// `v` in the connection URL (the Gateway API version).
const API_VERSION: u8 = 10;

/// After this many consecutive failures to connect to the Resume URL, resume at the initial URL once.
const MAX_RESUME_CONNECT_FAILURES: u8 = 3;

/// The cap on how many times the reconnection delay is doubled (unit × 2^16). The attempt count keeps growing
/// even after reaching the cap (`backoff_max`), so the shift is capped to avoid overflow.
const MAX_BACKOFF_SHIFT: u32 = 16;

/// How a single connection ended.
#[derive(Debug, PartialEq, Eq)]
enum Outcome {
    /// Shutdown was requested, all handles were dropped, or there is no event receiver.
    /// We close with 1000.
    Shutdown,
    /// Reconnect. Whether to Resume is decided by the `Session`.
    Reconnect {
        closer: Closer,
        /// Wait at least this long before reconnecting (on op 9 Invalid Session).
        min_delay: Duration,
    },
}

/// Which side closes the connection when reconnecting.
#[derive(Debug, PartialEq, Eq)]
enum Closer {
    /// We close it (op 7 / op 9, no ACK). Closed with 4000 so that Resume is possible.
    Us,
    /// The peer closed it, or the transport was cut. We send nothing.
    Peer { code: Option<u16> },
}

impl Outcome {
    /// We close and reconnect.
    fn reconnect() -> Self {
        Self::Reconnect {
            closer: Closer::Us,
            min_delay: Duration::ZERO,
        }
    }

    /// The peer closed, so reconnect.
    fn closed_by_peer(code: Option<u16>) -> Self {
        Self::Reconnect {
            closer: Closer::Peer { code },
            min_delay: Duration::ZERO,
        }
    }
}

/// The result of a single connection.
struct Attempt {
    result: Result<Outcome, ConnectionError>,
    /// When Ready / Resumed was received. `None` if it ended before that.
    authenticated_at: Option<Instant>,
}

/// The state from receiving Hello until the connection ends.
struct Connected {
    heartbeat: Heartbeat,
    /// When Ready / Resumed was received.
    authenticated_at: Option<Instant>,
    /// The reserved Identify time. `Some` while not sent yet.
    identify_at: Option<Instant>,
}

/// Whichever of the things awaited in the receive loop came first.
enum Wake {
    Message(Option<Result<WsMessage, tungstenite::Error>>),
    HeartbeatDue,
    Command(Option<Command>),
    RateLimitFreed,
    IdentifyDue,
}

/// The receiver of shutdown requests.
///
/// Becomes `true` via [`GatewayHandle::shutdown`](crate::GatewayHandle::shutdown).
/// When all handles are dropped, the sender goes away, which is also treated as shutdown.
/// "All handles were dropped" is detected only here.
struct Shutdown(watch::Receiver<bool>);

impl Shutdown {
    /// Races `f` against a shutdown request. Returns `None` if shutdown comes first (`f` is dropped midway).
    async fn or_shutdown<F: Future>(&self, f: F) -> Option<F::Output> {
        let mut rx = self.0.clone();
        tokio::select! {
            output = f => Some(output),
            // Err means all senders (handles) were dropped
            _ = rx.wait_for(|&requested| requested) => None,
        }
    }
}

pub(crate) struct Runner {
    config: GatewayConfig,
    session: Session,
    resume_connect_failures: u8,
    events: EventSender,
    commands: mpsc::Receiver<Command>,
    shutdown: Shutdown,
    latency: watch::Sender<Option<Duration>>,
    limiter: RateLimiter,
    backoff: Backoff,
    identify: IdentifyLimiter,
    shard: Option<ShardId>,
}

impl Runner {
    pub fn new(
        config: GatewayConfig,
        events: EventSender,
        commands: mpsc::Receiver<Command>,
        shutdown: watch::Receiver<bool>,
        latency: watch::Sender<Option<Duration>>,
    ) -> Self {
        let backoff = Backoff::new(config.timings.backoff_unit, config.timings.backoff_max);
        // If none is given, use one for this connection alone (once per 5 seconds)
        let identify = config.identify_limiter.clone().unwrap_or_else(|| {
            IdentifyLimiter::with_interval(1, config.timings.identify_interval)
                .expect("max_concurrency is not zero")
        });
        let shard = config.shard;
        Self {
            config,
            session: Session::default(),
            resume_connect_failures: 0,
            events,
            commands,
            shutdown: Shutdown(shutdown),
            latency,
            limiter: RateLimiter::new(),
            backoff,
            identify,
            shard,
        }
    }

    pub async fn run(mut self) -> Result<(), Error> {
        let shard = self.shard.map(ShardId::id);
        let result = self.reconnect_loop().await.map_err(|e| e.with_shard(shard));
        match &result {
            Ok(()) => tracing::info!("gateway shut down"),
            Err(e) => tracing::error!(error = e as &dyn std::error::Error, "gateway stopped"),
        }
        result
    }

    /// Keeps reconnecting until shutdown or an unrecoverable disconnect.
    async fn reconnect_loop(&mut self) -> Result<(), Error> {
        let mut min_delay = Duration::ZERO;
        loop {
            // The longer of the reconnection delay and min_delay (the op 9 delay); never both.
            // The Identify interval is enforced after Hello by the IdentifyLimiter
            let delay = self.backoff.next_delay().max(min_delay);
            if !delay.is_zero() {
                tracing::debug!(?delay, "waiting before connecting");
                if self.shutdown.or_shutdown(sleep(delay)).await.is_none() {
                    return Ok(());
                }
            }

            self.limiter.reset();
            let Attempt {
                result,
                authenticated_at,
            } = self.connect_once().await;
            self.latency.send_replace(None);
            // Reset the delay only after a connection that lasted a while. When connections keep getting
            // closed right after Ready / Resumed (4008, etc.), this avoids reconnecting without a pause
            if authenticated_at.is_some_and(|at| at.elapsed() >= self.config.timings.stable_after) {
                self.backoff.reset();
            }

            let code;
            (code, min_delay) = match result {
                Ok(Outcome::Shutdown) => return Ok(()),
                Ok(Outcome::Reconnect { closer, min_delay }) => match closer {
                    Closer::Us => (None, min_delay),
                    Closer::Peer { code } => (code, min_delay),
                },
                Err(ConnectionError::Fatal(e)) => return Err(e),
                Err(e) => {
                    tracing::warn!(
                        error = &e as &dyn std::error::Error,
                        "gateway connection failed"
                    );
                    (None, Duration::ZERO)
                }
            };
            let resume = self.session.can_resume();
            tracing::info!(?code, resume, "reconnecting");
            if authenticated_at.is_some()
                && !self
                    .events
                    .send(GatewayEvent::Disconnected(GatewayDisconnected {
                        code,
                        resume,
                    }))
            {
                return Ok(());
            }
        }
    }

    /// Connects once and receives until disconnected. Closing happens only here.
    async fn connect_once(&mut self) -> Attempt {
        let connection = self.connect_for_session().await;
        let ws = match connection {
            Ok(Some(ws)) => ws,
            // A shutdown request (`Ok(None)`) or a connection failure. Nothing to close yet
            other => {
                return Attempt {
                    result: other.map(|_| Outcome::Shutdown),
                    authenticated_at: None,
                };
            }
        };
        let (mut sink, mut stream) = ws.split();
        // The decompression state is recreated per connection (it cannot continue from the previous one)
        let mut decoder = match Decoder::new(self.config.compression, self.config.encoding) {
            Ok(decoder) => decoder,
            Err(e) => {
                return Attempt {
                    result: Err(e.into()),
                    authenticated_at: None,
                };
            }
        };

        let mut connected = None;
        let result = match self.handshake(&mut sink, &mut stream, &mut decoder).await {
            Ok(Some(c)) => {
                let connected = connected.insert(c);
                self.receive(&mut sink, &mut stream, &mut decoder, connected)
                    .await
            }
            Ok(None) => Ok(Outcome::Shutdown),
            Err(e) => Err(e),
        };

        let close_code = match &result {
            Ok(Outcome::Shutdown) => Some(CLOSE_NORMAL),
            Ok(Outcome::Reconnect {
                closer: Closer::Us, ..
            }) => Some(CLOSE_RESUMABLE),
            // Nothing is sent when the peer closed, the connection dropped, or on errors
            _ => None,
        };
        if let Some(code) = close_code {
            self.close(&mut sink, code).await;
        }

        Attempt {
            result,
            authenticated_at: connected.and_then(|c| c.authenticated_at),
        }
    }

    /// Connects to the URL the session needs: the Resume URL while the session can be resumed,
    /// otherwise the initial URL.
    ///
    /// After repeated failures to reach the Resume URL, connects once to the initial URL instead,
    /// keeping the session: that connection still sends Resume. The session is never dropped here,
    /// so a network outage loses nothing. If Discord refuses the Resume (Invalid Session), the usual
    /// handling identifies. Discord asks for the Resume URL, so the count starts over and the next
    /// attempt goes back to it.
    async fn connect_for_session(&mut self) -> Result<Option<Ws>, ConnectionError> {
        let resume_url = match (&self.session.resume_url, self.session.can_resume()) {
            (Some(url), true) => url.clone(),
            _ => {
                self.resume_connect_failures = 0;
                return self.connect(&self.config.url).await;
            }
        };
        if self.resume_connect_failures < MAX_RESUME_CONNECT_FAILURES {
            let connection = self.connect(&resume_url).await;
            if connection.is_err() {
                self.resume_connect_failures += 1;
            } else {
                self.resume_connect_failures = 0;
            }
            return connection;
        }

        self.resume_connect_failures = 0;
        tracing::warn!("the resume gateway is unreachable; resuming at the initial one");
        self.connect(&self.config.url).await
    }

    /// Connects over WebSocket. Returns `None` on a shutdown request.
    async fn connect(&self, base: &str) -> Result<Option<Ws>, ConnectionError> {
        let mut url = format!(
            "{}/?v={API_VERSION}&encoding={}",
            base.trim_end_matches('/'),
            self.config.encoding.query()
        );
        if let Some(compress) = self.config.compression.query() {
            url.push_str("&compress=");
            url.push_str(compress);
        }
        tracing::debug!(%url, "connecting");

        // With an unresponsive peer, the OS default makes us wait minutes, so we set our own limit.
        // Shutdown requests are accepted while connecting too
        let connecting = timeout(self.config.timings.connect_timeout, connect_async(&url));
        let Some(result) = self.shutdown.or_shutdown(connecting).await else {
            return Ok(None);
        };
        let (ws, _) = result.map_err(|_| ConnectionError::Timeout("connecting"))??;
        Ok(Some(ws))
    }

    /// Waits for Hello, starts heartbeats, and sends Identify / Resume (Identify reserves a time
    /// and, if it has not come yet, is sent after waiting in the receive loop). Returns `None` on a shutdown request.
    async fn handshake(
        &mut self,
        sink: &mut Sink,
        stream: &mut Stream,
        decoder: &mut Decoder,
    ) -> Result<Option<Connected>, ConnectionError> {
        let waiting = timeout(
            self.config.timings.hello_timeout,
            read_hello(stream, decoder),
        );
        let Some(result) = self.shutdown.or_shutdown(waiting).await else {
            return Ok(None);
        };
        let hello = result.map_err(|_| ConnectionError::Timeout("waiting for Hello"))??;
        if hello.heartbeat_interval == 0 {
            return Err(ConnectionError::Protocol("heartbeat interval is zero"));
        }
        let heartbeat = Heartbeat::new(Duration::from_millis(hello.heartbeat_interval));
        tracing::debug!(interval_ms = hello.heartbeat_interval, "received Hello");

        let identify_at = self.authenticate(sink).await?;
        Ok(Some(Connected {
            heartbeat,
            authenticated_at: None,
            identify_at,
        }))
    }

    /// Receives until the connection ends. Closing is up to the caller.
    async fn receive(
        &mut self,
        sink: &mut Sink,
        stream: &mut Stream,
        decoder: &mut Decoder,
        connected: &mut Connected,
    ) -> Result<Outcome, ConnectionError> {
        // Once all handles are dropped, `None` keeps being returned, so stop waiting after that.
        // Shutdown itself is detected on the Shutdown side (the same handles hold its sender)
        let mut commands_open = true;
        loop {
            // Do not send commands until Ready / Resumed is received
            let authenticated = connected.authenticated_at.is_some();
            let has_capacity = self.limiter.has_command_capacity();
            let command_ready = commands_open && authenticated && has_capacity;
            let rate_limited = authenticated && !has_capacity;
            let next_free = self.limiter.next_free();
            let heartbeat_due = connected.heartbeat.deadline();
            let identify_pending = connected.identify_at.is_some();
            let identify_due = connected.identify_at.unwrap_or(heartbeat_due);

            // Only the waiting is raced against shutdown requests. Handling what was received (including sends)
            // is never interrupted
            let commands = &mut self.commands;
            let waiting = async {
                tokio::select! {
                    message = stream.next() => Wake::Message(message),
                    () = sleep_until(heartbeat_due) => Wake::HeartbeatDue,
                    command = commands.recv(), if command_ready => Wake::Command(command),
                    () = sleep_until(next_free), if rate_limited => Wake::RateLimitFreed,
                    () = sleep_until(identify_due), if identify_pending => Wake::IdentifyDue,
                }
            };
            let Some(wake) = self.shutdown.or_shutdown(waiting).await else {
                return Ok(Outcome::Shutdown);
            };

            match wake {
                Wake::Message(None) => {
                    tracing::warn!("gateway stream ended");
                    return Ok(Outcome::closed_by_peer(None));
                }
                Wake::Message(Some(message)) => match message? {
                    WsMessage::Text(text) => {
                        if let Some(outcome) = self.handle_payload(&text, sink, connected).await? {
                            return Ok(outcome);
                        }
                    }
                    WsMessage::Close(frame) => return self.on_close(frame),
                    // Compressed payloads and ETF arrive as binary. If decompression fails, reconnect.
                    // Payloads that decompress but cannot be read are dropped, like unreadable JSON
                    WsMessage::Binary(data) => match decoder.binary(&data) {
                        Ok(Some(text)) => {
                            if let Some(outcome) =
                                self.handle_payload(&text, sink, connected).await?
                            {
                                return Ok(outcome);
                            }
                        }
                        Ok(None) => {}
                        Err(DecodeError::Payload(e)) => {
                            tracing::warn!(
                                error = &e as &dyn std::error::Error,
                                len = data.len(),
                                "ignoring undecodable binary payload"
                            );
                        }
                        Err(e @ DecodeError::Decompress(_)) => return Err(e.into()),
                    },
                    _ => {}
                },
                Wake::HeartbeatDue => {
                    if !connected.heartbeat.is_acked() {
                        tracing::warn!("no heartbeat ACK; connection is a zombie");
                        return Ok(Outcome::reconnect());
                    }
                    self.send_heartbeat(sink, &mut connected.heartbeat).await?;
                }
                Wake::Command(None) => commands_open = false,
                Wake::Command(Some(command)) => {
                    tracing::debug!(op = command.opcode(), "sending command");
                    self.send(sink, command.opcode(), &command).await?;
                }
                Wake::RateLimitFreed => {}
                Wake::IdentifyDue => {
                    connected.identify_at = None;
                    self.send_identify(sink).await?;
                }
            }
        }
    }

    /// Sends Resume if possible. Otherwise reserves an Identify time and
    /// sends it immediately if it has come. If not yet, returns that time (sent after waiting in the receive loop).
    async fn authenticate(&mut self, sink: &mut Sink) -> Result<Option<Instant>, ConnectionError> {
        if let (Some(session_id), Some(seq)) = (&self.session.id, self.session.seq) {
            tracing::info!("resuming session");
            let resume = Resume {
                token: self.config.token.clone(),
                session_id: session_id.clone(),
                seq,
            };
            self.send(sink, opcode::RESUME, &resume).await?;
            return Ok(None);
        }
        self.session.clear();
        let at = self.identify.reserve(self.shard.map_or(0, ShardId::id));
        let wait = at.saturating_duration_since(Instant::now());
        if !wait.is_zero() {
            tracing::info!(?wait, "waiting for the identify rate limit");
            return Ok(Some(at));
        }
        self.send_identify(sink).await?;
        Ok(None)
    }

    async fn send_identify(&mut self, sink: &mut Sink) -> Result<(), ConnectionError> {
        tracing::info!(intents = ?self.config.intents, shard = ?self.shard, "identifying");
        let identify = payload::identify(
            &self.config.token,
            self.config.intents,
            self.config.presence.as_ref(),
            self.shard,
        );
        self.send(sink, opcode::IDENTIFY, &identify).await
    }

    /// Handles a received payload. Returns `Some` when the connection should end.
    async fn handle_payload(
        &mut self,
        text: &str,
        sink: &mut Sink,
        connected: &mut Connected,
    ) -> Result<Option<Outcome>, ConnectionError> {
        // Disconnecting over one unreadable payload could repeat forever, as Resume delivers it again.
        // Unreadable payloads are dropped and the connection is kept (contents are large and include personal messages, so they are not logged)
        let mut payload: Incoming = match serde_json::from_str(text) {
            Ok(payload) => payload,
            Err(e) => {
                tracing::warn!(
                    error = &e as &dyn std::error::Error,
                    len = text.len(),
                    "ignoring unreadable JSON payload"
                );
                return Ok(None);
            }
        };

        match payload.op {
            opcode::DISPATCH => {
                let (Some(name), Some(seq)) = (payload.t.take(), payload.s) else {
                    tracing::warn!("dispatch without name or seq");
                    return Ok(None);
                };
                self.session.seq = Some(seq);
                if matches!(name.as_str(), "READY" | "RESUMED") {
                    connected.authenticated_at = Some(Instant::now());
                }
                let event = self.on_dispatch(name, seq, payload);
                if !self.events.send(event) {
                    tracing::info!("event receiver dropped");
                    return Ok(Some(Outcome::Shutdown));
                }
            }
            opcode::HEARTBEAT => {
                // Send immediately when Discord requests it
                self.send_heartbeat(sink, &mut connected.heartbeat).await?;
            }
            opcode::HEARTBEAT_ACK => {
                if let Some(latency) = connected.heartbeat.on_ack() {
                    self.latency.send_replace(Some(latency));
                }
            }
            opcode::RECONNECT => {
                tracing::info!("server requested reconnect");
                return Ok(Some(Outcome::reconnect()));
            }
            opcode::INVALID_SESSION => {
                let resumable = payload.data::<bool>().unwrap_or(false);
                tracing::warn!(resumable, "invalid session");
                if !resumable {
                    self.session.clear();
                }
                // Wait a little before starting over, as Discord recommends (the waiting happens in run)
                let (min, max) = self.config.timings.invalid_session_delay;
                let min_delay = min + (max.saturating_sub(min)).mul_f64(jitter());
                return Ok(Some(Outcome::Reconnect {
                    closer: Closer::Us,
                    min_delay,
                }));
            }
            opcode::HELLO => tracing::debug!("ignoring extra Hello"),
            op => tracing::debug!(op, "unhandled opcode"),
        }
        Ok(None)
    }

    fn on_dispatch(&mut self, name: String, seq: u64, payload: Incoming) -> GatewayEvent {
        match name.as_str() {
            "READY" => {
                match payload.data::<ReadySession>() {
                    Ok(ready) => {
                        self.session.id = Some(ready.session_id);
                        self.session.resume_url = Some(ready.resume_gateway_url);
                    }
                    Err(e) => {
                        tracing::error!(
                            error = &e as &dyn std::error::Error,
                            "READY has no session info; resume is disabled"
                        );
                    }
                }
                tracing::info!("ready");
                match payload.data() {
                    Ok(ready) => return GatewayEvent::Ready(Box::new(ready)),
                    Err(e) => {
                        tracing::error!(
                            error = &e as &dyn std::error::Error,
                            "failed to decode READY; passing it as a dispatch"
                        );
                    }
                }
            }
            "RESUMED" => {
                tracing::info!("resumed");
                return GatewayEvent::Resumed;
            }
            _ => {}
        }
        let data = payload.d.unwrap_or_else(|| RawValue::NULL.to_owned());
        GatewayEvent::Dispatch(Dispatch::new(name, seq, data))
    }

    fn on_close(&mut self, frame: Option<CloseFrame>) -> Result<Outcome, ConnectionError> {
        let Some(frame) = frame else {
            tracing::warn!("gateway closed the connection without a code");
            return Ok(Outcome::closed_by_peer(None));
        };
        let code = u16::from(frame.code);
        let reason = frame.reason.to_string();
        tracing::warn!(code, %reason, "gateway closed the connection");

        match classify(code) {
            CloseAction::Resume => Ok(Outcome::closed_by_peer(Some(code))),
            CloseAction::Reidentify => {
                self.session.clear();
                Ok(Outcome::closed_by_peer(Some(code)))
            }
            CloseAction::Fatal => Err(Error::fatal(code, reason).into()),
        }
    }

    async fn send_heartbeat(
        &mut self,
        sink: &mut Sink,
        heartbeat: &mut Heartbeat,
    ) -> Result<(), ConnectionError> {
        let seq = self.session.seq;
        self.send(sink, opcode::HEARTBEAT, &seq).await?;
        heartbeat.on_sent();
        Ok(())
    }

    async fn send<T: Serialize>(
        &mut self,
        sink: &mut Sink,
        op: u8,
        d: &T,
    ) -> Result<(), ConnectionError> {
        let message = codec::message(self.config.encoding, op, d)?;
        self.send_raw(sink, message).await
    }

    /// Sent contents may include the token, so they are never logged.
    ///
    /// If the peer stops receiving and a send stalls, heartbeat monitoring stops too during that time,
    /// so the send is time-limited and treated as a failure (the connection is discarded and reestablished).
    async fn send_raw(
        &mut self,
        sink: &mut Sink,
        message: WsMessage,
    ) -> Result<(), ConnectionError> {
        self.limiter.record();
        timeout(self.config.timings.send_timeout, sink.send(message))
            .await
            .map_err(|_| ConnectionError::Timeout("sending"))??;
        Ok(())
    }

    /// Sends a close frame. The connection may already be cut or stalled, so
    /// failures are ignored, and the wait is limited to the same time as a send.
    async fn close(&self, sink: &mut Sink, code: u16) {
        let frame = CloseFrame {
            code: CloseCode::from(code),
            reason: "".into(),
        };
        let send = sink.send(WsMessage::Close(Some(frame)));
        if timeout(self.config.timings.send_timeout, send)
            .await
            .is_err()
        {
            tracing::debug!("timed out sending close frame");
        }
    }
}

async fn read_hello(stream: &mut Stream, decoder: &mut Decoder) -> Result<Hello, ConnectionError> {
    while let Some(message) = stream.next().await {
        let text = match message? {
            WsMessage::Text(text) => Some(String::from(text.as_str())),
            // With compression or ETF, Hello also arrives as binary. If Hello cannot be read, reconnect
            WsMessage::Binary(data) => decoder.binary(&data)?,
            WsMessage::Close(frame) => {
                // Even if closed before Hello, stop if the close code is fatal
                if let Some(frame) = frame {
                    let code = u16::from(frame.code);
                    if classify(code) == CloseAction::Fatal {
                        return Err(Error::fatal(code, frame.reason.to_string()).into());
                    }
                }
                return Err(ConnectionError::Protocol("closed before Hello"));
            }
            _ => None,
        };
        let Some(text) = text else { continue };
        let payload: Incoming = serde_json::from_str(&text)?;
        if payload.op == opcode::HELLO {
            return Ok(payload.data()?);
        }
        tracing::debug!(op = payload.op, "ignoring payload before Hello");
    }
    Err(ConnectionError::Protocol("stream ended before Hello"))
}

/// The reconnection delay: 0 → 1 → 2 → 4 … unit × 2^n, with a cap.
/// Reset when a connection that lasted a while after Ready / Resumed drops.
#[derive(Debug)]
struct Backoff {
    unit: Duration,
    max: Duration,
    attempts: u32,
}

impl Backoff {
    fn new(unit: Duration, max: Duration) -> Self {
        Self {
            unit,
            max,
            attempts: 0,
        }
    }

    fn next_delay(&mut self) -> Duration {
        let delay = match self.attempts {
            0 => Duration::ZERO,
            n => self
                .unit
                .saturating_mul(1u32 << (n - 1).min(MAX_BACKOFF_SHIFT))
                .min(self.max),
        };
        self.attempts = self.attempts.saturating_add(1);
        delay
    }

    fn reset(&mut self) {
        self.attempts = 0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A TLS crypto implementation is selected without relying on other crates (reqwest, etc.).
    /// Without one, connecting panics.
    #[test]
    #[expect(
        deprecated,
        reason = "tokio-tungstenite builds its TLS config this way"
    )]
    fn has_a_tls_crypto_provider() {
        let _ = rustls::ClientConfig::builder();
    }

    #[test]
    fn grows_and_caps_the_backoff() {
        let mut b = Backoff::new(Duration::from_secs(1), Duration::from_secs(60));
        let delays: Vec<u64> = (0..9).map(|_| b.next_delay().as_secs()).collect();
        assert_eq!(delays, [0, 1, 2, 4, 8, 16, 32, 60, 60]);
        b.reset();
        assert_eq!(b.next_delay(), Duration::ZERO);
    }
}
