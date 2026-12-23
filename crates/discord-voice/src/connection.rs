//! Voice Gateway (WebSocket) と UDP をまとめて動かすタスク。
//!
//! ```text
//! Connect ─▶ Hello(op8) ─▶ ハートビート開始 ─▶ Identify(op0) ─▶ Ready(op2)
//!   ─▶ UDP・IP Discovery ─▶ Select Protocol(op1) ─▶ Session Description(op4) ─▶ 送受信
//!
//! 切れたら: Resume(op7) ─▶ Resumed(op9) (UDP と鍵はそのまま使う)
//! ```
//!
//! 切れたら close code に応じて Resume か Identify からやり直す。繋ぎ直さない close code
//! (蹴られた、通話が終わったなど) ならタスクを終える。
//! E2EE (DAVE) のメッセージ (op 21-31) は [`Dave`] に渡し、返事を送る。

use std::collections::{HashMap, HashSet};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use discord_model::{
    DaveBinaryMessage, SelectProtocol, Speaking, SpeakingFlags, UserId, VoiceCloseCode,
    VoiceCommand, VoiceHeartbeat, VoiceHello, VoiceIdentify, VoiceOpcode, VoiceReady, VoiceResume,
    VoiceServerMessage,
};
use futures_util::stream::{SplitSink, SplitStream};
use futures_util::{SinkExt, StreamExt};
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
use crate::event::{Disconnected, EventSender, VoiceAudio, VoiceEvent, VoiceReady as ReadyInfo};
use crate::handle::Command;
use crate::pacing::{Pacer, SILENCE_FRAME, SILENCE_FRAMES_BEFORE_STOP};
use crate::packet::{Incoming, Outgoing, SequenceFilter, open};

type Ws = WebSocketStream<MaybeTlsStream<TcpStream>>;
type Sink = SplitSink<Ws, WsMessage>;
type Stream = SplitStream<Ws>;

/// UDP で受け取るパケットの最大の大きさ。
const UDP_BUFFER: usize = 2048;

/// 1 回の接続がどう終わったか。
#[derive(Debug, PartialEq, Eq)]
enum Outcome {
    /// 終了指示を受けた、ハンドルがすべて drop された。
    Shutdown,
    /// 繋ぎ直す。
    Reconnect { code: Option<u16>, resume: bool },
    /// 繋ぎ直さない close code で閉じられた。
    Fatal(VoiceCloseCode),
    /// 音声サーバーが変わった。新しいサーバーに Identify から繋ぐ。
    ServerChanged,
}

/// 受信ループで待っていたもののうち、先に来たもの。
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

/// Session Description を受け取ってからの、音声の送受信の状態。Resume しても使い続ける。
struct Media {
    socket: UdpSocket,
    cipher: Cipher,
    out: Outgoing,
    ssrc: u32,
}

/// Ready を受け取り、Session Description を待っているあいだの UDP。
struct PendingUdp {
    socket: UdpSocket,
    ssrc: u32,
}

/// ハートビートの状態。
struct Heartbeat {
    interval: Duration,
    next: Instant,
    awaiting_ack: bool,
}

/// 受け取った JSON のメッセージの封筒。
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

    // セッション (Identify からやり直すと捨てる)
    seq_ack: Option<u16>,
    media: Option<Media>,
    pending_udp: Option<PendingUdp>,
    dave: Dave,
    /// 最後に知らせた DAVE のバージョンとプライバシーコード。
    dave_reported: (u16, Option<String>),
    ssrc_users: HashMap<u32, UserId>,
    connected: HashSet<UserId>,
    filter: SequenceFilter,

    // 送信
    speaking: bool,
    pending_frame: Option<Vec<u8>>,
    silence_left: usize,
    pacer: Pacer,

    failures: u32,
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
        }
    }

    pub(crate) async fn run(mut self) -> Result<(), Error> {
        let mut resume = false;
        loop {
            if self.shutdown_requested() {
                return Ok(());
            }
            if self.server.is_none() && !self.wait_for_server().await {
                return Ok(());
            }
            if !resume {
                self.reset_session();
            }
            let mut established = false;
            let result = self.connect_once(resume, &mut established).await;
            if established {
                self.failures = 0;
            }
            match result {
                Ok(Outcome::Shutdown) => return Ok(()),
                Ok(Outcome::Fatal(code)) => {
                    tracing::info!(code = code.value(), "voice connection closed by discord");
                    return Err(Error::Closed(code));
                }
                Ok(Outcome::ServerChanged) => {
                    tracing::info!("voice server changed; reconnecting");
                    self.failures = 0;
                    resume = false;
                    continue;
                }
                Ok(Outcome::Reconnect { code, resume: r }) => {
                    resume = r && self.media.is_some();
                    self.events
                        .send(VoiceEvent::Disconnected(Disconnected { code, resume }));
                    if !established {
                        self.count_failure(ConnectionError::ClosedWith(code))?;
                    }
                }
                Err(e) => {
                    tracing::warn!(error = %e, "voice connection failed");
                    resume = self.media.is_some();
                    self.events.send(VoiceEvent::Disconnected(Disconnected {
                        code: None,
                        resume,
                    }));
                    self.count_failure(e)?;
                }
            }
            let delay = self.backoff();
            if !delay.is_zero() && !self.sleep_or_shutdown(delay).await {
                return Ok(());
            }
        }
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

    /// 続けて失敗した回数に応じた待ち時間 (0, 1, 2, 4 … 単位、上限あり)。
    fn backoff(&self) -> Duration {
        let t = &self.config.timings;
        match self.failures {
            0 => Duration::ZERO,
            n => t
                .backoff_unit
                .saturating_mul(1 << (n - 1).min(16))
                .min(t.backoff_max),
        }
    }

    fn shutdown_requested(&self) -> bool {
        *self.shutdown.borrow() || self.shutdown.has_changed().is_err()
    }

    /// 終了指示が来るか、ハンドルがすべて drop されるまで待つ。
    async fn shutdown_signal(mut rx: watch::Receiver<bool>) {
        let _ = rx.wait_for(|&requested| requested).await;
    }

    /// 待つ。終了指示が先に来たら false。
    async fn sleep_or_shutdown(&self, delay: Duration) -> bool {
        tokio::select! {
            () = sleep(delay) => true,
            () = Self::shutdown_signal(self.shutdown.clone()) => false,
        }
    }

    /// 音声サーバーが決まるまで待つ。終了指示が先に来たら false。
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

    /// Identify からやり直すときに、前のセッションの状態を捨てる。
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
    }

    /// ハンドルからの指示。繋ぎ直す必要があれば true。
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
        established: &mut bool,
    ) -> Result<Outcome, ConnectionError> {
        let Some(server) = self.server.clone() else {
            return Ok(Outcome::ServerChanged);
        };
        let timings = self.config.timings.clone();
        let url = server.url();
        let connecting = timeout(timings.connect_timeout, connect_async(&url));
        let ws = tokio::select! {
            r = connecting => r.map_err(|_| ConnectionError::Timeout("voice gateway connection"))??.0,
            () = Self::shutdown_signal(self.shutdown.clone()) => return Ok(Outcome::Shutdown),
        };
        let (mut sink, mut stream) = ws.split();

        let hello = match timeout(timings.hello_timeout, read_hello(&mut stream)).await {
            Err(_) => return Err(ConnectionError::Timeout("voice hello")),
            Ok(Err(e)) => return Err(e),
            Ok(Ok(Err(outcome))) => return Ok(outcome),
            Ok(Ok(Ok(hello))) => hello,
        };
        let interval = Duration::from_secs_f64((hello.heartbeat_interval / 1000.0).max(0.001));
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

        let mut buf = vec![0u8; UDP_BUFFER];
        loop {
            let wake = {
                let udp = self.media.as_ref().map(|m| &m.socket);
                let can_take_frame = *established
                    && self.frames_open
                    && !self.speaking
                    && self.pending_frame.is_none();
                tokio::select! {
                    () = Self::shutdown_signal(self.shutdown.clone()) => Wake::Shutdown,
                    message = stream.next() => Wake::Message(message),
                    () = sleep_until(heartbeat.next) => Wake::HeartbeatDue,
                    () = sleep_until(ready_deadline), if !*established => Wake::ReadyTimeout,
                    r = recv_udp(udp, &mut buf) => Wake::Udp(r),
                    c = self.commands.recv(), if self.commands_open => Wake::Command(c),
                    f = self.frames.recv(), if can_take_frame => Wake::Frame(f),
                    skipped = self.pacer.tick(), if *established && self.speaking => Wake::Tick(skipped),
                }
            };
            match wake {
                Wake::Shutdown => {
                    close(&mut sink, 1000).await;
                    return Ok(Outcome::Shutdown);
                }
                Wake::Message(None) => {
                    return Ok(Outcome::Reconnect {
                        code: None,
                        resume: true,
                    });
                }
                Wake::Message(Some(Err(e))) => {
                    tracing::debug!(error = %e, "voice websocket error");
                    return Ok(Outcome::Reconnect {
                        code: None,
                        resume: true,
                    });
                }
                Wake::Message(Some(Ok(message))) => {
                    if let Some(outcome) = self
                        .on_message(&mut sink, message, &mut heartbeat, established)
                        .await?
                    {
                        return Ok(outcome);
                    }
                }
                Wake::HeartbeatDue => {
                    if heartbeat.awaiting_ack {
                        tracing::debug!("no voice heartbeat ack; reconnecting");
                        return Ok(Outcome::Reconnect {
                            code: None,
                            resume: true,
                        });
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
                        "voice resumed"
                    } else {
                        "voice session description"
                    }));
                }
                Wake::Udp(Ok(n)) => self.on_udp(&buf[..n]),
                Wake::Udp(Err(e)) => tracing::debug!(error = %e, "voice udp receive error"),
                Wake::Command(None) => self.commands_open = false,
                Wake::Command(Some(c)) => {
                    if self.on_command(c) {
                        close(&mut sink, 1000).await;
                        return Ok(Outcome::ServerChanged);
                    }
                }
                Wake::Frame(None) => self.frames_open = false,
                Wake::Frame(Some(frame)) => self.start_speaking(&mut sink, frame).await?,
                Wake::Tick(skipped) => self.on_tick(&mut sink, skipped).await?,
            }
        }
    }

    /// WebSocket のメッセージを処理する。接続を終えるなら `Some(終わり方)`。
    async fn on_message(
        &mut self,
        sink: &mut Sink,
        message: WsMessage,
        heartbeat: &mut Heartbeat,
        established: &mut bool,
    ) -> Result<Option<Outcome>, ConnectionError> {
        match message {
            WsMessage::Text(text) => {
                let envelope: Envelope = match serde_json::from_str(&text) {
                    Ok(e) => e,
                    Err(e) => {
                        tracing::warn!(error = %e, "unreadable voice gateway message");
                        return Ok(None);
                    }
                };
                if let Some(seq) = envelope.seq {
                    self.seq_ack = Some(seq as u16);
                }
                let op = envelope.op;
                match VoiceServerMessage::from_value(op, envelope.d) {
                    Ok(m) => {
                        self.on_server_message(sink, m, heartbeat, established)
                            .await?;
                    }
                    Err(e) => tracing::warn!(op, error = %e, "failed to decode a voice message"),
                }
                Ok(None)
            }
            WsMessage::Binary(bytes) => {
                match DaveBinaryMessage::decode_from_server(&bytes) {
                    Ok((seq, m)) => {
                        self.seq_ack = Some(seq);
                        self.on_dave_binary(sink, m).await?;
                    }
                    Err(e) => tracing::warn!(error = %e, "unreadable voice binary message"),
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
        established: &mut bool,
    ) -> Result<(), ConnectionError> {
        match message {
            VoiceServerMessage::Ready(ready) => self.on_ready(sink, ready).await?,
            VoiceServerMessage::SessionDescription(sd) => {
                let Some(udp) = self.pending_udp.take() else {
                    return Err(ConnectionError::Protocol(
                        "session description before ready".into(),
                    ));
                };
                let cipher = Cipher::new(&sd.mode, &sd.secret_key)?;
                self.media = Some(Media {
                    out: Outgoing::new(cipher.clone(), udp.ssrc),
                    socket: udp.socket,
                    cipher,
                    ssrc: udp.ssrc,
                });
                *established = true;
                let replies = self.dave.on_session_description(sd.dave_protocol_version);
                self.send_replies(sink, replies).await?;
                self.events.send(VoiceEvent::Ready(ReadyInfo {
                    ssrc: udp.ssrc,
                    mode: sd.mode,
                    dave_protocol_version: sd.dave_protocol_version,
                }));
                self.report_dave();
            }
            VoiceServerMessage::Resumed => {
                *established = true;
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
                // 接続の途中で届いたら、間隔だけ合わせる
                heartbeat.interval =
                    Duration::from_secs_f64((h.heartbeat_interval / 1000.0).max(0.001));
            }
            VoiceServerMessage::Speaking(s) => {
                if let Some(user_id) = s.user_id {
                    self.ssrc_users.insert(s.ssrc, user_id);
                    self.events.send(VoiceEvent::Speaking {
                        user_id,
                        ssrc: s.ssrc,
                        flags: s.speaking,
                    });
                }
            }
            VoiceServerMessage::ClientsConnect(c) => {
                self.connected.extend(c.user_ids.iter().copied());
                self.events.send(VoiceEvent::ClientsConnect {
                    user_ids: c.user_ids,
                });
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
                    .send(VoiceEvent::ClientDisconnect { user_id: c.user_id });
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
            other => tracing::debug!(op = other.opcode().value(), "ignoring a voice message"),
        }
        Ok(())
    }

    /// Ready: UDP を開いて IP Discovery をし、Select Protocol を送る。
    async fn on_ready(
        &mut self,
        sink: &mut Sink,
        ready: VoiceReady,
    ) -> Result<(), ConnectionError> {
        let mode = choose_mode(&ready.modes).ok_or_else(|| {
            ConnectionError::Protocol("no supported encryption mode is offered".into())
        })?;
        let bind = if ready.ip.contains(':') {
            "[::]:0"
        } else {
            "0.0.0.0:0"
        };
        let socket = UdpSocket::bind(bind).await?;
        socket.connect((ready.ip.as_str(), ready.port)).await?;
        let found = discover(&socket, ready.ssrc).await?;
        tracing::debug!(port = found.port, "voice ip discovery done");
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
                tracing::debug!(?other, "ignoring a dave message");
                Vec::new()
            }
        };
        self.send_replies(sink, replies).await?;
        self.report_dave();
        Ok(())
    }

    /// DAVE のグループに入っていてよい人 (チャンネルにいる人と自分)。
    fn recognized_user_ids(&self) -> Vec<u64> {
        self.connected
            .iter()
            .map(|u| u.get())
            .chain(std::iter::once(self.config.user_id.get()))
            .collect()
    }

    /// DAVE のバージョンかプライバシーコードが変わっていたら知らせる。
    fn report_dave(&mut self) {
        let now = (self.dave.protocol_version(), self.dave.privacy_code());
        if now != self.dave_reported {
            self.dave_reported = now.clone();
            self.events.send(VoiceEvent::DaveProtocolChanged {
                version: now.0,
                privacy_code: now.1,
            });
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

    /// UDP で届いたパケット。
    fn on_udp(&mut self, packet: &[u8]) {
        let Some(media) = &self.media else {
            return;
        };
        let audio = match open(&media.cipher, packet) {
            Ok(Incoming::Audio(a)) => a,
            Ok(_) => return,
            Err(e) => {
                tracing::trace!(error = %e, "dropping an unreadable voice packet");
                return;
            }
        };
        if !self.filter.accept(audio.ssrc, audio.sequence) {
            return;
        }
        let user_id = self.ssrc_users.get(&audio.ssrc).copied();
        let opus = match user_id {
            Some(user) => match self.dave.decrypt(user.get(), audio.frame) {
                Some(f) => f,
                None => return,
            },
            // 誰の音声か分からないと DAVE の鍵を選べない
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

    /// 話し始める: Speaking を送り、最初のフレームをすぐ送る。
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

    /// 20 ms ごと: 次のフレームを送る。なければ無音を送り、5 つ送ったら止める。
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
                tracing::warn!(error = %e, "failed to encrypt a voice packet");
                return;
            }
        };
        if let Err(e) = media.socket.send(&packet).await {
            tracing::debug!(error = %e, "failed to send a voice packet");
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
            .map_err(|_| ConnectionError::Timeout("voice gateway send"))??;
        Ok(())
    }
}

/// `{ "op": .., "d": .. }` にする。
pub(crate) fn encode<T: serde::Serialize>(
    op: VoiceOpcode,
    payload: &T,
) -> serde_json::Result<String> {
    serde_json::to_string(&serde_json::json!({ "op": op.value(), "d": payload }))
}

/// Hello を待つ。先に閉じられたら `Err(終わり方)`。
async fn read_hello(stream: &mut Stream) -> Result<Result<VoiceHello, Outcome>, ConnectionError> {
    loop {
        match stream.next().await {
            None => {
                return Ok(Err(Outcome::Reconnect {
                    code: None,
                    resume: true,
                }));
            }
            Some(Err(e)) => return Err(e.into()),
            Some(Ok(WsMessage::Close(frame))) => return Ok(Err(on_close(frame.as_ref()))),
            Some(Ok(WsMessage::Text(text))) => {
                let envelope: Envelope = serde_json::from_str(&text)?;
                if envelope.op == VoiceOpcode::Hello.value() {
                    return Ok(Ok(serde_json::from_value(envelope.d)?));
                }
                tracing::debug!(op = envelope.op, "voice message before hello");
            }
            Some(Ok(_)) => {}
        }
    }
}

/// 閉じられたときの close code で、どう繋ぎ直すか決める。
fn on_close(frame: Option<&CloseFrame>) -> Outcome {
    let Some(code) = frame.map(|f| u16::from(f.code)) else {
        return Outcome::Reconnect {
            code: None,
            resume: true,
        };
    };
    let close = VoiceCloseCode::from(code);
    if close.reconnect() {
        Outcome::Reconnect {
            code: Some(code),
            resume: close.resume(),
        }
    } else {
        Outcome::Fatal(close)
    }
}

async fn close(sink: &mut Sink, code: u16) {
    let frame = CloseFrame {
        code: CloseCode::from(code),
        reason: "".into(),
    };
    let _ = timeout(
        Duration::from_secs(2),
        sink.send(WsMessage::Close(Some(frame))),
    )
    .await;
}

/// UDP がまだなければ、ずっと待つ。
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
