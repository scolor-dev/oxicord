//! The task that runs the Voice Gateway (WebSocket) and UDP together.
//!
//! ```text
//! Connect ─▶ Hello(op8) ─▶ start heartbeats ─▶ Identify(op0) ─▶ Ready(op2)
//!   ─▶ UDP, IP Discovery ─▶ Select Protocol(op1) ─▶ Session Description(op4) ─▶ send/receive
//!
//! On disconnect: Resume(op7) ─▶ Resumed(op9) (the UDP socket and keys are reused)
//! ```
//!
//! On disconnect, it starts over with Resume or from Identify depending on the close code. On close
//! codes that are not reconnected (kicked, call ended, etc.) the task ends.
//! E2EE (DAVE) messages (op 21-31) are passed to [`Dave`], and its replies are sent.

use std::collections::{HashMap, HashSet};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use futures_util::stream::{SplitSink, SplitStream};
use futures_util::{SinkExt, StreamExt};
use oxicord_model::{
    DaveBinaryMessage, SelectProtocol, Speaking, SpeakingFlags, UserId, VoiceCloseCode,
    VoiceCommand, VoiceHeartbeat, VoiceHello, VoiceIdentify, VoiceOpcode, VoiceReady, VoiceResume,
    VoiceServerMessage,
};
use serde::Deserialize;
use serde_json::Value;
use tokio::net::{TcpStream, UdpSocket};
use tokio::sync::{mpsc, watch};
use tokio::time::{Instant, sleep, sleep_until, timeout};
use tokio_tungstenite::tungstenite::protocol::CloseFrame;
use tokio_tungstenite::tungstenite::protocol::frame::coding::CloseCode;
use tokio_tungstenite::tungstenite::{self, Message as WsMessage};
use tokio_tungstenite::{MaybeTlsStream, WebSocketStream, connect_async};

use crate::config::{VoiceConfig, VoiceServer};
use crate::crypto::{Cipher, choose_mode};
use crate::dave::{Dave, DaveReply, MAX_DAVE_PROTOCOL_VERSION};
use crate::discover;
use crate::error::{ConnectionError, Error};
use crate::event::{
    EventSender, VoiceAudio, VoiceClientDisconnect, VoiceClientsConnect, VoiceDaveProtocolChanged,
    VoiceDisconnected, VoiceEvent, VoiceSessionReady, VoiceSpeaking,
};
use crate::handle::Command;
use crate::pacing::{Pacer, SILENCE_FRAME, SILENCE_FRAMES_BEFORE_STOP};
use crate::packet::{Incoming, MAX_UDP_PACKET, Outgoing, SequenceFilter, open};

type Ws = WebSocketStream<MaybeTlsStream<TcpStream>>;
type Sink = SplitSink<Ws, WsMessage>;
type Stream = SplitStream<Ws>;

/// The close code used when closing from this side (a normal closure).
const CLOSE_NORMAL: u16 = 1000;

/// How long to wait to send the close frame. The connection may already be dropped or stuck, so
/// it does not wait long.
const CLOSE_TIMEOUT: Duration = Duration::from_secs(2);

/// The maximum number of times the reconnect delay is doubled (unit × 2^16). The attempt count
/// keeps growing even after reaching the maximum (`backoff_max`), so it stops here to keep the
/// shift from overflowing.
const MAX_BACKOFF_SHIFT: u32 = 16;

/// The minimum heartbeat interval accepted from the server. Shorter (but greater than 0) values
/// are raised to this, so heartbeats do not spin by sending the next one without waiting for the
/// ACK (it is usually a dozen or so seconds).
const MIN_HEARTBEAT_INTERVAL: Duration = Duration::from_secs(1);

/// The maximum heartbeat interval accepted from the server. Longer values are treated as
/// invalid (it is usually a dozen or so seconds).
const MAX_HEARTBEAT_INTERVAL: Duration = Duration::from_secs(60 * 60);

/// How a single connection ended.
#[derive(Debug, PartialEq, Eq)]
enum Outcome {
    /// A shutdown was requested, or every handle was dropped.
    Shutdown,
    /// Reconnect.
    Reconnect { code: Option<u16>, resume: bool },
    /// Closed with a close code that is not reconnected.
    Fatal(VoiceCloseCode),
    /// The voice server changed. Connect to the new server from Identify.
    ServerChanged,
}

impl Outcome {
    /// The connection was lost (no close code). Tries Resume.
    const LOST: Self = Self::Reconnect {
        code: None,
        resume: true,
    };
}

/// Whichever of the things the receive loop was waiting on came first.
enum Wake {
    Shutdown,
    Message(Option<Result<WsMessage, tungstenite::Error>>),
    HeartbeatDue,
    ReadyTimeout,
    Udp(std::io::Result<usize>),
    Command(Option<Command>),
    Frame(Option<Vec<u8>>),
    Tick(u32),
}

/// The audio send/receive state from Session Description on. Kept across Resume.
struct Media {
    socket: UdpSocket,
    cipher: Cipher,
    out: Outgoing,
    ssrc: u32,
}

/// The UDP socket while Ready has been received and Session Description is awaited.
struct PendingUdp {
    socket: UdpSocket,
    ssrc: u32,
}

/// The heartbeat state.
struct Heartbeat {
    interval: Duration,
    next: Instant,
    awaiting_ack: bool,
}

/// The envelope of a received JSON message.
#[derive(Deserialize)]
struct Envelope {
    op: u8,
    #[serde(default)]
    d: Value,
    #[serde(default)]
    seq: Option<u64>,
}

pub(crate) struct Runner {
    config: VoiceConfig,
    server: Option<VoiceServer>,
    events: EventSender,
    frames: mpsc::Receiver<Vec<u8>>,
    frames_open: bool,
    commands: mpsc::Receiver<Command>,
    commands_open: bool,
    shutdown: watch::Receiver<bool>,

    // Session (discarded when starting over from Identify)
    seq_ack: Option<u16>,
    media: Option<Media>,
    pending_udp: Option<PendingUdp>,
    dave: Dave,
    /// The DAVE version and privacy code last reported.
    dave_reported: (u16, Option<String>),
    ssrc_users: HashMap<u32, UserId>,
    connected: HashSet<UserId>,
    filter: SequenceFilter,

    // Sending
    speaking: bool,
    pending_frame: Option<Vec<u8>>,
    silence_left: usize,
    pacer: Pacer,

    /// How many times in a row connecting failed (reset to 0 once Session Description / Resumed
    /// is reached).
    failures: u32,
    backoff: Backoff,
    /// The session changed (`update_session`). The next connection does not Resume but starts over
    /// from Identify.
    session_changed: bool,
}

impl Runner {
    pub(crate) fn new(
        config: VoiceConfig,
        events: EventSender,
        frames: mpsc::Receiver<Vec<u8>>,
        commands: mpsc::Receiver<Command>,
        shutdown: watch::Receiver<bool>,
    ) -> Self {
        let dave = Dave::new(config.user_id.get(), config.channel_id.get());
        let backoff = Backoff::new(config.timings.backoff_unit, config.timings.backoff_max);
        Self {
            server: Some(config.server.clone()),
            config,
            events,
            frames,
            frames_open: true,
            commands,
            commands_open: true,
            shutdown,
            seq_ack: None,
            media: None,
            pending_udp: None,
            dave,
            dave_reported: (0, None),
            ssrc_users: HashMap::new(),
            connected: HashSet::new(),
            filter: SequenceFilter::new(),
            speaking: false,
            pending_frame: None,
            silence_left: 0,
            pacer: Pacer::new(),
            failures: 0,
            backoff,
            session_changed: false,
        }
    }

    pub(crate) async fn run(mut self) -> Result<(), Error> {
        let result = self.reconnect_loop().await;
        match &result {
            Ok(()) => tracing::info!("voice connection shut down"),
            // Being kicked, the call ending and so on are normal. Failing repeatedly is abnormal
            Err(e @ Error::Closed(_)) => tracing::info!(
                error = e as &dyn std::error::Error,
                "voice connection stopped"
            ),
            Err(e) => tracing::error!(
                error = e as &dyn std::error::Error,
                "voice connection stopped after repeated failures"
            ),
        }
        result
    }

    /// Keeps reconnecting until shutdown, an unrecoverable disconnect, or consecutive failures
    /// exceeding the limit.
    async fn reconnect_loop(&mut self) -> Result<(), Error> {
        let mut resume = false;
        loop {
            if self.is_shutdown_requested() {
                return Ok(());
            }
            let delay = self.backoff.next_delay();
            if !delay.is_zero() {
                tracing::debug!(?delay, "waiting before connecting");
                if !self.sleep_or_shutdown(delay).await {
                    return Ok(());
                }
            }
            if self.server.is_none() && !self.wait_for_server().await {
                return Ok(());
            }
            // If the session changed while waiting, do not Resume
            if !resume || self.session_changed {
                resume = false;
                self.reset_session();
            }
            let mut established_at = None;
            let result = self.connect_once(resume, &mut established_at).await;
            if established_at.is_some() {
                self.failures = 0;
            }
            // Reset the delay only after a connection that lasted a while, so that connections
            // closed right after Session Description / Resumed are not retried over and over
            // without a pause
            if established_at.is_some_and(|at| at.elapsed() >= self.config.timings.stable_after) {
                self.backoff.reset();
            }
            match result {
                Ok(Outcome::Shutdown) => return Ok(()),
                Ok(Outcome::Fatal(code)) => return Err(Error::Closed(code)),
                Ok(Outcome::ServerChanged) => {
                    tracing::info!("voice server changed; reconnecting");
                    self.failures = 0;
                    self.backoff.reset();
                    resume = false;
                }
                Ok(Outcome::Reconnect { code, resume: r }) => {
                    resume = r && self.can_resume();
                    tracing::info!(?code, resume, "reconnecting");
                    self.events
                        .send(VoiceEvent::Disconnected(VoiceDisconnected { code, resume }));
                    if established_at.is_none() {
                        self.count_failure(ConnectionError::ClosedWith(code))?;
                    }
                }
                Err(e) => {
                    tracing::warn!(
                        error = &e as &dyn std::error::Error,
                        "voice connection failed"
                    );
                    resume = self.can_resume();
                    self.events
                        .send(VoiceEvent::Disconnected(VoiceDisconnected {
                            code: None,
                            resume,
                        }));
                    self.count_failure(e)?;
                }
            }
        }
    }

    /// Returns whether the next connection can Resume (the UDP socket and keys exist and the
    /// session has not changed).
    fn can_resume(&self) -> bool {
        self.media.is_some() && !self.session_changed
    }

    fn count_failure(&mut self, source: ConnectionError) -> Result<(), Error> {
        self.failures += 1;
        if self.failures > self.config.timings.max_failures {
            return Err(Error::Failed {
                attempts: self.failures,
                source,
            });
        }
        Ok(())
    }

    fn is_shutdown_requested(&self) -> bool {
        *self.shutdown.borrow() || self.shutdown.has_changed().is_err()
    }

    /// Waits until a shutdown is requested or every handle is dropped.
    async fn shutdown_signal(mut rx: watch::Receiver<bool>) {
        let _ = rx.wait_for(|&requested| requested).await;
    }

    /// Sleeps. Returns `false` if a shutdown is requested first.
    async fn sleep_or_shutdown(&self, delay: Duration) -> bool {
        tokio::select! {
            () = sleep(delay) => true,
            () = Self::shutdown_signal(self.shutdown.clone()) => false,
        }
    }

    /// Waits until the voice server is known. Returns `false` if a shutdown is requested first.
    async fn wait_for_server(&mut self) -> bool {
        loop {
            let command = tokio::select! {
                c = self.commands.recv() => c,
                () = Self::shutdown_signal(self.shutdown.clone()) => return false,
            };
            match command {
                None => return false,
                Some(c) => {
                    self.on_command(c);
                    if self.server.is_some() {
                        return true;
                    }
                }
            }
        }
    }

    /// Discards the previous session's state when starting over from Identify.
    fn reset_session(&mut self) {
        self.seq_ack = None;
        self.media = None;
        self.pending_udp = None;
        self.dave = Dave::new(self.config.user_id.get(), self.config.channel_id.get());
        self.dave_reported = (0, None);
        self.ssrc_users.clear();
        self.connected.clear();
        self.filter = SequenceFilter::new();
        self.speaking = false;
        // Also discard the frame about to be sent. Keeping it would leave a frame held while not
        // speaking (no ticks come), so no next frame is taken and sending stops
        self.pending_frame = None;
        self.silence_left = 0;
        self.session_changed = false;
    }

    /// Returns whether the next frame may be taken from the outgoing audio queue. While speaking,
    /// frames are taken on ticks.
    fn can_take_frame(&self, established: bool) -> bool {
        established && self.frames_open && !self.speaking && self.pending_frame.is_none()
    }

    /// A command from a handle. Returns `true` if a reconnection is needed.
    fn on_command(&mut self, command: Command) -> bool {
        match command {
            Command::Server(server) => {
                self.server = server;
                true
            }
            Command::Session {
                session_id,
                channel_id,
            } => {
                self.config.session_id = session_id;
                self.config.channel_id = channel_id;
                self.session_changed = true;
                false
            }
            Command::Clear => {
                self.pending_frame = None;
                while self.frames.try_recv().is_ok() {}
                false
            }
        }
    }

    async fn connect_once(
        &mut self,
        resume: bool,
        established_at: &mut Option<Instant>,
    ) -> Result<Outcome, ConnectionError> {
        let Some(server) = self.server.clone() else {
            return Ok(Outcome::ServerChanged);
        };
        let timings = self.config.timings;
        let url = server.url();
        let connecting = timeout(timings.connect_timeout, connect_async(&url));
        let ws = tokio::select! {
            r = connecting => r.map_err(|_| ConnectionError::Timeout("connecting"))??.0,
            () = Self::shutdown_signal(self.shutdown.clone()) => return Ok(Outcome::Shutdown),
        };
        let (mut sink, mut stream) = ws.split();

        let hello = match timeout(timings.hello_timeout, read_hello(&mut stream)).await {
            Err(_) => return Err(ConnectionError::Timeout("waiting for Hello")),
            Ok(Err(e)) => return Err(e),
            Ok(Ok(Err(outcome))) => return Ok(outcome),
            Ok(Ok(Ok(hello))) => hello,
        };
        let interval = heartbeat_interval(hello.heartbeat_interval)?;
        tracing::debug!(?interval, "received Hello");
        let mut heartbeat = Heartbeat {
            interval,
            next: Instant::now() + interval,
            awaiting_ack: false,
        };

        if resume {
            let payload = VoiceResume {
                server_id: self.config.guild_id,
                session_id: self.config.session_id.clone(),
                token: server.token.clone(),
                seq_ack: self.seq_ack,
            };
            self.send_json(&mut sink, &payload).await?;
        } else {
            let payload = VoiceIdentify {
                server_id: self.config.guild_id,
                user_id: self.config.user_id,
                session_id: self.config.session_id.clone(),
                token: server.token.clone(),
                max_dave_protocol_version: Some(MAX_DAVE_PROTOCOL_VERSION),
            };
            self.send_json(&mut sink, &payload).await?;
        }
        let ready_deadline = Instant::now() + timings.ready_timeout;

        let mut buf = vec![0u8; MAX_UDP_PACKET];
        loop {
            let established = established_at.is_some();
            let wake = {
                let udp = self.media.as_ref().map(|m| &m.socket);
                let can_take_frame = self.can_take_frame(established);
                tokio::select! {
                    () = Self::shutdown_signal(self.shutdown.clone()) => Wake::Shutdown,
                    message = stream.next() => Wake::Message(message),
                    () = sleep_until(heartbeat.next) => Wake::HeartbeatDue,
                    () = sleep_until(ready_deadline), if !established => Wake::ReadyTimeout,
                    r = recv_udp(udp, &mut buf) => Wake::Udp(r),
                    c = self.commands.recv(), if self.commands_open => Wake::Command(c),
                    f = self.frames.recv(), if can_take_frame => Wake::Frame(f),
                    skipped = self.pacer.tick(), if established && self.speaking => Wake::Tick(skipped),
                }
            };
            match wake {
                Wake::Shutdown => {
                    close(&mut sink, CLOSE_NORMAL).await;
                    return Ok(Outcome::Shutdown);
                }
                Wake::Message(None) => {
                    tracing::debug!("websocket stream ended");
                    return Ok(Outcome::LOST);
                }
                Wake::Message(Some(Err(e))) => {
                    tracing::debug!(error = &e as &dyn std::error::Error, "websocket error");
                    return Ok(Outcome::LOST);
                }
                Wake::Message(Some(Ok(message))) => {
                    if let Some(outcome) = self
                        .on_message(&mut sink, message, &mut heartbeat, established_at)
                        .await?
                    {
                        return Ok(outcome);
                    }
                }
                Wake::HeartbeatDue => {
                    if heartbeat.awaiting_ack {
                        tracing::debug!("no Heartbeat ACK; reconnecting");
                        return Ok(Outcome::LOST);
                    }
                    let payload = VoiceHeartbeat {
                        t: now_millis(),
                        seq_ack: self.seq_ack,
                    };
                    self.send_json(&mut sink, &payload).await?;
                    heartbeat.awaiting_ack = true;
                    heartbeat.next = Instant::now() + heartbeat.interval;
                }
                Wake::ReadyTimeout => {
                    return Err(ConnectionError::Timeout(if resume {
                        "waiting for Resumed"
                    } else {
                        "waiting for Session Description"
                    }));
                }
                Wake::Udp(Ok(n)) => self.on_udp(&buf[..n]),
                Wake::Udp(Err(e)) => {
                    tracing::debug!(error = &e as &dyn std::error::Error, "UDP receive error");
                }
                Wake::Command(None) => self.commands_open = false,
                Wake::Command(Some(c)) => {
                    if self.on_command(c) {
                        close(&mut sink, CLOSE_NORMAL).await;
                        return Ok(Outcome::ServerChanged);
                    }
                }
                Wake::Frame(None) => self.frames_open = false,
                Wake::Frame(Some(frame)) => self.start_speaking(&mut sink, frame).await?,
                Wake::Tick(skipped) => self.on_tick(&mut sink, skipped).await?,
            }
        }
    }

    /// Handles a WebSocket message. Returns `Some(outcome)` to end the connection.
    async fn on_message(
        &mut self,
        sink: &mut Sink,
        message: WsMessage,
        heartbeat: &mut Heartbeat,
        established_at: &mut Option<Instant>,
    ) -> Result<Option<Outcome>, ConnectionError> {
        match message {
            WsMessage::Text(text) => {
                let envelope: Envelope = match serde_json::from_str(&text) {
                    Ok(e) => e,
                    Err(e) => {
                        tracing::warn!(
                            error = &e as &dyn std::error::Error,
                            "unreadable voice gateway message"
                        );
                        return Ok(None);
                    }
                };
                // seq is 16 bits (the same as DAVE binary messages). Values that do not fit are not
                // used
                match envelope.seq.map(u16::try_from) {
                    Some(Ok(seq)) => self.seq_ack = Some(seq),
                    Some(Err(_)) => {
                        tracing::debug!(seq = envelope.seq, "ignoring an out-of-range seq");
                    }
                    None => {}
                }
                let op = envelope.op;
                match VoiceServerMessage::from_value(op, envelope.d) {
                    Ok(m) => {
                        self.on_server_message(sink, m, heartbeat, established_at)
                            .await?;
                    }
                    Err(e) => tracing::warn!(
                        op,
                        error = &e as &dyn std::error::Error,
                        "failed to decode a voice gateway message"
                    ),
                }
                Ok(None)
            }
            WsMessage::Binary(bytes) => {
                match DaveBinaryMessage::decode_from_server(&bytes) {
                    Ok((seq, m)) => {
                        self.seq_ack = Some(seq);
                        self.on_dave_binary(sink, m).await?;
                    }
                    Err(e) => tracing::warn!(
                        error = &e as &dyn std::error::Error,
                        "unreadable voice gateway binary message"
                    ),
                }
                Ok(None)
            }
            WsMessage::Close(frame) => Ok(Some(on_close(frame.as_ref()))),
            _ => Ok(None),
        }
    }

    async fn on_server_message(
        &mut self,
        sink: &mut Sink,
        message: VoiceServerMessage,
        heartbeat: &mut Heartbeat,
        established_at: &mut Option<Instant>,
    ) -> Result<(), ConnectionError> {
        match message {
            VoiceServerMessage::Ready(ready) => self.on_ready(sink, ready).await?,
            VoiceServerMessage::SessionDescription(sd) => {
                let Some(udp) = self.pending_udp.take() else {
                    return Err(ConnectionError::Protocol(
                        "Session Description before Ready",
                    ));
                };
                let cipher = Cipher::new(&sd.mode, &sd.secret_key)?;
                self.media = Some(Media {
                    out: Outgoing::new(cipher.clone(), udp.ssrc),
                    socket: udp.socket,
                    cipher,
                    ssrc: udp.ssrc,
                });
                *established_at = Some(Instant::now());
                let replies = self.dave.on_session_description(sd.dave_protocol_version);
                self.send_replies(sink, replies).await?;
                self.events.send(VoiceEvent::Ready(VoiceSessionReady {
                    ssrc: udp.ssrc,
                    mode: sd.mode,
                    dave_protocol_version: sd.dave_protocol_version,
                }));
                self.report_dave();
            }
            VoiceServerMessage::Resumed => {
                *established_at = Some(Instant::now());
                self.events.send(VoiceEvent::Resumed);
                if self.speaking
                    && let Some(ssrc) = self.media.as_ref().map(|m| m.ssrc)
                {
                    self.send_json(sink, &Speaking::new(SpeakingFlags::MICROPHONE, ssrc))
                        .await?;
                }
            }
            VoiceServerMessage::HeartbeatAck(_) => heartbeat.awaiting_ack = false,
            VoiceServerMessage::Hello(h) => {
                // If it arrives mid-connection, only adjust the interval. On an invalid value, keep
                // the current interval
                match heartbeat_interval(h.heartbeat_interval) {
                    Ok(interval) => heartbeat.interval = interval,
                    Err(e) => tracing::warn!(
                        error = &e as &dyn std::error::Error,
                        interval = h.heartbeat_interval,
                        "ignoring a mid-connection Hello with an invalid heartbeat interval"
                    ),
                }
            }
            VoiceServerMessage::Speaking(s) => {
                if let Some(user_id) = s.user_id {
                    self.ssrc_users.insert(s.ssrc, user_id);
                    self.events.send(VoiceEvent::Speaking(VoiceSpeaking {
                        user_id,
                        ssrc: s.ssrc,
                        flags: s.speaking,
                    }));
                }
            }
            VoiceServerMessage::ClientsConnect(c) => {
                self.connected.extend(c.user_ids.iter().copied());
                self.events
                    .send(VoiceEvent::ClientsConnect(VoiceClientsConnect {
                        user_ids: c.user_ids,
                    }));
            }
            VoiceServerMessage::ClientDisconnect(c) => {
                self.connected.remove(&c.user_id);
                let gone: Vec<u32> = self
                    .ssrc_users
                    .iter()
                    .filter(|(_, u)| **u == c.user_id)
                    .map(|(s, _)| *s)
                    .collect();
                for ssrc in gone {
                    self.ssrc_users.remove(&ssrc);
                    self.filter.forget(ssrc);
                }
                self.events
                    .send(VoiceEvent::ClientDisconnect(VoiceClientDisconnect {
                        user_id: c.user_id,
                    }));
            }
            VoiceServerMessage::DavePrepareTransition(t) => {
                let replies = self.dave.on_prepare_transition(t);
                self.send_replies(sink, replies).await?;
                self.report_dave();
            }
            VoiceServerMessage::DaveExecuteTransition(t) => {
                self.dave.on_execute_transition(t.transition_id);
                self.report_dave();
            }
            VoiceServerMessage::DavePrepareEpoch(e) => {
                let replies = self.dave.on_prepare_epoch(e);
                self.send_replies(sink, replies).await?;
            }
            VoiceServerMessage::MediaSinkWants(_) => {}
            other => tracing::debug!(
                op = other.opcode().value(),
                "ignoring a voice gateway message"
            ),
        }
        Ok(())
    }

    /// Ready: opens the UDP socket, runs IP Discovery and sends Select Protocol.
    async fn on_ready(
        &mut self,
        sink: &mut Sink,
        ready: VoiceReady,
    ) -> Result<(), ConnectionError> {
        let mode = choose_mode(&ready.modes)
            .ok_or_else(|| ConnectionError::Protocol("no supported encryption mode is offered"))?;
        let bind = if ready.ip.contains(':') {
            "[::]:0"
        } else {
            "0.0.0.0:0"
        };
        let socket = UdpSocket::bind(bind).await?;
        socket.connect((ready.ip.as_str(), ready.port)).await?;
        let found = discover(&socket, ready.ssrc).await?;
        tracing::debug!(port = found.port, "IP Discovery done");
        self.send_json(sink, &SelectProtocol::udp(found.address, found.port, mode))
            .await?;
        self.pending_udp = Some(PendingUdp {
            socket,
            ssrc: ready.ssrc,
        });
        Ok(())
    }

    async fn on_dave_binary(
        &mut self,
        sink: &mut Sink,
        message: DaveBinaryMessage,
    ) -> Result<(), ConnectionError> {
        let recognized = self.recognized_user_ids();
        let replies = match message {
            DaveBinaryMessage::ExternalSender(data) => {
                self.dave.on_external_sender(data);
                Vec::new()
            }
            DaveBinaryMessage::Proposals {
                operation,
                proposals,
            } => self.dave.on_proposals(operation, &proposals, &recognized),
            DaveBinaryMessage::AnnounceCommitTransition {
                transition_id,
                commit,
            } => self.dave.on_commit(transition_id, &commit),
            DaveBinaryMessage::Welcome {
                transition_id,
                welcome,
            } => self.dave.on_welcome(transition_id, &welcome, &recognized),
            other => {
                tracing::debug!(?other, "ignoring a DAVE binary message");
                Vec::new()
            }
        };
        self.send_replies(sink, replies).await?;
        self.report_dave();
        Ok(())
    }

    /// The users allowed in the DAVE group (those in the channel and the bot itself).
    fn recognized_user_ids(&self) -> Vec<u64> {
        self.connected
            .iter()
            .map(|u| u.get())
            .chain(std::iter::once(self.config.user_id.get()))
            .collect()
    }

    /// Reports the DAVE version or privacy code if either has changed.
    fn report_dave(&mut self) {
        let now = (self.dave.protocol_version(), self.dave.privacy_code());
        if now != self.dave_reported {
            self.dave_reported = now.clone();
            self.events
                .send(VoiceEvent::DaveProtocolChanged(VoiceDaveProtocolChanged {
                    version: now.0,
                    privacy_code: now.1,
                }));
        }
    }

    async fn send_replies(
        &mut self,
        sink: &mut Sink,
        replies: Vec<DaveReply>,
    ) -> Result<(), ConnectionError> {
        for reply in replies {
            match reply {
                DaveReply::Binary(m) => {
                    self.send_ws(sink, WsMessage::Binary(m.encode_to_server().into()))
                        .await?;
                }
                DaveReply::TransitionReady(t) => self.send_json(sink, &t).await?,
                DaveReply::InvalidCommitWelcome(t) => self.send_json(sink, &t).await?,
            }
        }
        Ok(())
    }

    /// A packet received over UDP.
    fn on_udp(&mut self, packet: &[u8]) {
        let Some(media) = &self.media else {
            return;
        };
        let audio = match open(&media.cipher, packet) {
            Ok(Incoming::Audio(a)) => a,
            Ok(_) => return,
            Err(e) => {
                tracing::trace!(
                    error = &e as &dyn std::error::Error,
                    "dropping an unreadable voice packet"
                );
                return;
            }
        };
        if !self.filter.accept(audio.ssrc, audio.sequence) {
            return;
        }
        let user_id = self.ssrc_users.get(&audio.ssrc).copied();
        let opus = match user_id {
            Some(user) => {
                let Some(frame) = self.dave.decrypt(user.get(), audio.frame) else {
                    return;
                };
                frame
            }
            // Without knowing whose audio it is, the DAVE key cannot be chosen
            None if self.dave.protocol_version() != 0 => return,
            None => audio.frame,
        };
        self.events.send(VoiceEvent::Audio(VoiceAudio {
            user_id,
            ssrc: audio.ssrc,
            sequence: audio.sequence,
            timestamp: audio.timestamp,
            opus,
        }));
    }

    /// Starts speaking: sends Speaking and sends the first frame right away.
    async fn start_speaking(
        &mut self,
        sink: &mut Sink,
        frame: Vec<u8>,
    ) -> Result<(), ConnectionError> {
        let Some(ssrc) = self.media.as_ref().map(|m| m.ssrc) else {
            self.pending_frame = Some(frame);
            return Ok(());
        };
        self.send_json(sink, &Speaking::new(SpeakingFlags::MICROPHONE, ssrc))
            .await?;
        self.pending_frame = Some(frame);
        self.speaking = true;
        self.silence_left = SILENCE_FRAMES_BEFORE_STOP;
        self.pacer = Pacer::new();
        Ok(())
    }

    /// Every 20 ms: sends the next frame. Without one, sends silence, and stops after five.
    async fn on_tick(&mut self, sink: &mut Sink, skipped: u32) -> Result<(), ConnectionError> {
        if skipped > 0
            && let Some(media) = &mut self.media
        {
            media.out.skip_frames(skipped);
        }
        let next = self
            .pending_frame
            .take()
            .or_else(|| self.frames.try_recv().ok());
        if let Some(frame) = next {
            self.silence_left = SILENCE_FRAMES_BEFORE_STOP;
            self.send_frame(&frame).await;
            return Ok(());
        }
        if self.silence_left > 0 {
            self.silence_left -= 1;
            self.send_frame(&SILENCE_FRAME).await;
        }
        if self.silence_left == 0 {
            self.speaking = false;
            if let Some(ssrc) = self.media.as_ref().map(|m| m.ssrc) {
                self.send_json(sink, &Speaking::new(SpeakingFlags::empty(), ssrc))
                    .await?;
            }
        }
        Ok(())
    }

    async fn send_frame(&mut self, frame: &[u8]) {
        let Some(encrypted) = self.dave.encrypt(frame) else {
            return;
        };
        let Some(media) = &mut self.media else {
            return;
        };
        let packet = match media.out.seal(&encrypted) {
            Ok(p) => p,
            Err(e) => {
                tracing::warn!(
                    error = &e as &dyn std::error::Error,
                    "failed to encrypt a voice packet"
                );
                return;
            }
        };
        if let Err(e) = media.socket.send(&packet).await {
            tracing::debug!(
                error = &e as &dyn std::error::Error,
                "failed to send a voice packet"
            );
        }
    }

    async fn send_json<T: VoiceCommand>(
        &self,
        sink: &mut Sink,
        payload: &T,
    ) -> Result<(), ConnectionError> {
        let text = encode(T::OPCODE, payload)?;
        self.send_ws(sink, WsMessage::text(text)).await
    }

    async fn send_ws(&self, sink: &mut Sink, message: WsMessage) -> Result<(), ConnectionError> {
        timeout(self.config.timings.send_timeout, sink.send(message))
            .await
            .map_err(|_| ConnectionError::Timeout("sending"))??;
        Ok(())
    }
}

/// Wraps it as `{ "op": .., "d": .. }`.
pub(crate) fn encode<T: serde::Serialize>(
    op: VoiceOpcode,
    payload: &T,
) -> serde_json::Result<String> {
    serde_json::to_string(&serde_json::json!({ "op": op.value(), "d": payload }))
}

/// Waits for Hello. Returns `Err(outcome)` if closed first.
async fn read_hello(stream: &mut Stream) -> Result<Result<VoiceHello, Outcome>, ConnectionError> {
    loop {
        match stream.next().await {
            None => return Ok(Err(Outcome::LOST)),
            Some(Err(e)) => return Err(e.into()),
            Some(Ok(WsMessage::Close(frame))) => return Ok(Err(on_close(frame.as_ref()))),
            Some(Ok(WsMessage::Text(text))) => {
                let envelope: Envelope = serde_json::from_str(&text)?;
                if envelope.op == VoiceOpcode::Hello.value() {
                    return Ok(Ok(serde_json::from_value(envelope.d)?));
                }
                tracing::debug!(op = envelope.op, "ignoring a message before Hello");
            }
            Some(Ok(_)) => {}
        }
    }
}

/// Decides how to reconnect from the close code of a closure.
fn on_close(frame: Option<&CloseFrame>) -> Outcome {
    let Some(code) = frame.map(|f| u16::from(f.code)) else {
        return Outcome::LOST;
    };
    let close = VoiceCloseCode::from(code);
    if close.can_reconnect() {
        Outcome::Reconnect {
            code: Some(code),
            resume: close.can_resume(),
        }
    } else {
        Outcome::Fatal(close)
    }
}

/// Sends a close frame. Failures are ignored, and it waits at most [`CLOSE_TIMEOUT`].
async fn close(sink: &mut Sink, code: u16) {
    let frame = CloseFrame {
        code: CloseCode::from(code),
        reason: "".into(),
    };
    let send = sink.send(WsMessage::Close(Some(frame)));
    if timeout(CLOSE_TIMEOUT, send).await.is_err() {
        tracing::debug!("timed out sending close frame");
    }
}

/// Turns Hello's `heartbeat_interval` (milliseconds) into an interval. Values of 0 or less, NaN
/// and values that are too large are errors. Values greater than 0 but shorter than
/// [`MIN_HEARTBEAT_INTERVAL`] are raised to the minimum.
fn heartbeat_interval(millis: f64) -> Result<Duration, ConnectionError> {
    if millis.is_nan() || millis <= 0.0 {
        return Err(ConnectionError::Protocol("invalid heartbeat interval"));
    }
    match Duration::try_from_secs_f64(millis / 1000.0) {
        Ok(interval) if interval <= MAX_HEARTBEAT_INTERVAL => {
            Ok(interval.max(MIN_HEARTBEAT_INTERVAL))
        }
        _ => Err(ConnectionError::Protocol("invalid heartbeat interval")),
    }
}

/// Waits forever if there is no UDP socket yet.
async fn recv_udp(socket: Option<&UdpSocket>, buf: &mut [u8]) -> std::io::Result<usize> {
    match socket {
        Some(s) => s.recv(buf).await,
        None => std::future::pending().await,
    }
}

fn now_millis() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| u64::try_from(d.as_millis()).unwrap_or(u64::MAX))
}

/// The reconnect delay. 0 -> 1 -> 2 -> 4 ... unit × 2^n, with a maximum.
/// Reset when a connection that lasted a while after Session Description / Resumed drops.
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
    use oxicord_model::{ChannelId, GuildId};

    use super::*;
    use crate::config::VoiceConfig;
    use crate::event;

    fn runner() -> Runner {
        let config = VoiceConfig::new(
            GuildId::new(1),
            ChannelId::new(2),
            UserId::new(3),
            "session",
            VoiceServer::new("127.0.0.1:1", "token"),
        );
        let (events, _) = event::channel();
        let (_, frames) = mpsc::channel(1);
        let (_, commands) = mpsc::channel(1);
        let (_, shutdown) = watch::channel(false);
        Runner::new(config, events, frames, commands, shutdown)
    }

    /// A TLS crypto provider is selected without relying on other crates (such as reqwest).
    /// Without one, connecting panics at the point of connecting.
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
        let mut b = Backoff::new(Duration::from_secs(1), Duration::from_secs(30));
        let delays: Vec<u64> = (0..8).map(|_| b.next_delay().as_secs()).collect();
        assert_eq!(delays, [0, 1, 2, 4, 8, 16, 30, 30]);
        b.reset();
        assert_eq!(b.next_delay(), Duration::ZERO);
    }

    #[test]
    fn rejects_broken_heartbeat_intervals() {
        assert_eq!(
            heartbeat_interval(13_750.0).unwrap(),
            Duration::from_millis(13_750)
        );
        for broken in [0.0, -1.0, f64::NAN, f64::INFINITY, 1e300] {
            assert!(
                matches!(
                    heartbeat_interval(broken),
                    Err(ConnectionError::Protocol(_))
                ),
                "{broken}"
            );
        }
    }

    #[test]
    fn raises_short_heartbeat_intervals_to_the_floor() {
        for short in [0.5, 1e-9, 999.0] {
            assert_eq!(
                heartbeat_interval(short).unwrap(),
                MIN_HEARTBEAT_INTERVAL,
                "{short}"
            );
        }
    }

    /// Even when starting over from Identify before the first tick, no half-sent frame is left
    /// behind to keep sending stopped.
    #[test]
    fn takes_frames_again_after_a_session_reset() {
        let mut r = runner();
        // The state right after start_speaking (before the first tick)
        r.speaking = true;
        r.pending_frame = Some(vec![1]);
        r.silence_left = SILENCE_FRAMES_BEFORE_STOP;
        r.reset_session();
        assert!(r.can_take_frame(true));
        assert_eq!(r.silence_left, 0);
    }

    #[test]
    fn identifies_after_the_session_changes() {
        let mut r = runner();
        r.on_command(Command::Session {
            session_id: "session-2".into(),
            channel_id: ChannelId::new(2),
        });
        assert!(r.session_changed);
        assert!(!r.can_resume());
        r.reset_session();
        assert!(!r.session_changed);
    }
}
