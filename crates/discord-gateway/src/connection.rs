//! 接続の確立、受信ループ、再接続。
//!
//! ```text
//! Connect ─▶ Hello(op10) ─▶ ハートビート開始 ─▶ Identify(op2) / Resume(op6)
//!                                               │
//!                                     Ready / Resumed ─▶ Dispatch(op0) 受信ループ
//! ```
//!
//! 切れたら (Discord から閉じられた、通信が途切れた、ACK が来ない、op 7 / op 9)、
//! close code に応じて Resume か Identify からやり直す。回復できない close code
//! (トークン不正など) だけはタスクを終える。
//!
//! 受け取りの状態 ([`Decoder`]) は接続ごとに作り、Hello から切れるまでの binary メッセージを
//! すべてそれに通す (圧縮を展開し、ETF なら JSON に直す)。送るものは [`codec::message`] で
//! 選んだ形 (JSON なら text、ETF なら binary) にする。
//!
//! Identify は [`IdentifyLimiter`] で時刻を予約してから送る (同じ鍵のシャードどうしで
//! 5 秒あける)。待つのは Hello のあとで、待つ間もハートビートは送る。Resume は待たない。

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

/// 1000 / 1001 で閉じるとセッションが無効になるので、Resume したいときはこれで閉じる。
const CLOSE_RESUMABLE: u16 = 4000;
/// 正常に閉じるとき (終了するとき) の close code。
const CLOSE_NORMAL: u16 = 1000;

/// 接続 URL の `v` (Gateway の API の版)。
const API_VERSION: u8 = 10;

/// 再接続の待ち時間を倍にしていく回数の上限 (単位 × 2^16)。上限 (`backoff_max`) に
/// 届いたあとも試行の回数は増え続けるので、シフトで桁あふれしないよう止める。
const MAX_BACKOFF_SHIFT: u32 = 16;

/// 1 回の接続がどう終わったか。
#[derive(Debug, PartialEq, Eq)]
enum Outcome {
    /// 終了指示を受けた、ハンドルがすべて drop された、またはイベントの受け取り手がいない。
    /// こちらから 1000 で閉じる。
    Shutdown,
    /// 繋ぎ直す。Resume するかどうかは `Session` で決まる。
    Reconnect {
        closer: Closer,
        /// 少なくともこれだけ待ってから繋ぎ直す (op 9 Invalid Session のとき)。
        min_delay: Duration,
    },
}

/// 繋ぎ直すとき、接続を閉じるのはどちらか。
#[derive(Debug, PartialEq, Eq)]
enum Closer {
    /// こちらから閉じる (op 7 / op 9、ACK が来ない)。Resume できるよう 4000 で閉じる。
    Us,
    /// 相手から閉じられた、または通信が途切れた。こちらからは何も送らない。
    Peer { code: Option<u16> },
}

impl Outcome {
    /// こちらから閉じて繋ぎ直す。
    fn reconnect() -> Self {
        Self::Reconnect {
            closer: Closer::Us,
            min_delay: Duration::ZERO,
        }
    }

    /// 相手から閉じられたので繋ぎ直す。
    fn closed_by_peer(code: Option<u16>) -> Self {
        Self::Reconnect {
            closer: Closer::Peer { code },
            min_delay: Duration::ZERO,
        }
    }
}

/// 1 回の接続の結果。
struct Attempt {
    result: Result<Outcome, ConnectionError>,
    /// Ready / Resumed を受け取った時刻。受け取る前に終わったら `None`。
    authenticated_at: Option<Instant>,
}

/// Hello を受け取ってから、接続が終わるまでの状態。
struct Connected {
    heartbeat: Heartbeat,
    /// Ready / Resumed を受け取った時刻。
    authenticated_at: Option<Instant>,
    /// 予約した Identify の時刻。まだ送っていなければ `Some`。
    identify_at: Option<Instant>,
}

/// 受信ループで待っていたもののうち、先に来たもの。
enum Wake {
    Message(Option<Result<WsMessage, tungstenite::Error>>),
    HeartbeatDue,
    Command(Option<Command>),
    RateLimitFreed,
    IdentifyDue,
}

/// 終了指示の受け口。
///
/// [`GatewayHandle::shutdown`](crate::GatewayHandle::shutdown) で `true` になる。
/// ハンドルがすべて drop されると送り手がいなくなるので、それも終了とみなす。
/// 「ハンドルがすべて drop された」はここでだけ検知する。
struct Shutdown(watch::Receiver<bool>);

impl Shutdown {
    /// `f` を終了指示と競わせる。終了指示が先なら `None` (`f` は途中で drop される)。
    async fn or_shutdown<F: Future>(&self, f: F) -> Option<F::Output> {
        let mut rx = self.0.clone();
        tokio::select! {
            output = f => Some(output),
            // Err は送り手 (ハンドル) がすべて drop されたとき
            _ = rx.wait_for(|&requested| requested) => None,
        }
    }
}

pub(crate) struct Runner {
    config: GatewayConfig,
    session: Session,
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
        // 渡されなければ、この接続だけで使う (5 秒に 1 回)
        let identify = config.identify_limiter.clone().unwrap_or_else(|| {
            IdentifyLimiter::with_interval(1, config.timings.identify_interval)
                .expect("max_concurrency is not zero")
        });
        let shard = config.shard;
        Self {
            config,
            session: Session::default(),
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

    /// 終了するか、回復できない切断があるまで繋ぎ直し続ける。
    async fn reconnect_loop(&mut self) -> Result<(), Error> {
        let mut min_delay = Duration::ZERO;
        loop {
            // 再接続の待ち時間と min_delay (op 9 の待ち時間) の長い方 (二重には待たない)。
            // Identify の間隔は、Hello のあとに IdentifyLimiter で空ける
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
            // しばらく続いた接続のあとだけ待ち時間を戻す。Ready / Resumed の直後に
            // 切られるのを繰り返すとき (4008 など) に、間を空けずに繋ぎ続けないため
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

    /// 1 回接続し、切れるまで受信する。閉じるのはここだけ。
    async fn connect_once(&mut self) -> Attempt {
        let ws = match self.connect().await {
            Ok(Some(ws)) => ws,
            // 終了指示 (`Ok(None)`) か接続の失敗。閉じるものはまだない
            other => {
                return Attempt {
                    result: other.map(|_| Outcome::Shutdown),
                    authenticated_at: None,
                };
            }
        };
        let (mut sink, mut stream) = ws.split();
        // 展開の状態は接続ごとに作り直す (前の接続の続きとしては読めない)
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
            // 相手から閉じられた・切れた・エラーのときは送らない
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

    /// WebSocket で接続する。終了指示を受けたら `None`。
    async fn connect(&self) -> Result<Option<Ws>, ConnectionError> {
        let base = match (&self.session.resume_url, self.session.can_resume()) {
            (Some(url), true) => url.as_str(),
            _ => self.config.url.as_str(),
        };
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

        // 応答のない相手だと OS の既定では数分待たされるので、自分で区切る。
        // 接続中も終了指示を受け付ける
        let connecting = timeout(self.config.timings.connect_timeout, connect_async(&url));
        let Some(result) = self.shutdown.or_shutdown(connecting).await else {
            return Ok(None);
        };
        let (ws, _) = result.map_err(|_| ConnectionError::Timeout("connecting"))??;
        Ok(Some(ws))
    }

    /// Hello を待ってハートビートを始め、Identify / Resume を送る (Identify は時刻を
    /// 予約し、まだなら受信ループで待ってから送る)。終了指示を受けたら `None`。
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

    /// 接続が終わるまで受信する。閉じるのは呼び出し側。
    async fn receive(
        &mut self,
        sink: &mut Sink,
        stream: &mut Stream,
        decoder: &mut Decoder,
        connected: &mut Connected,
    ) -> Result<Outcome, ConnectionError> {
        // ハンドルがすべて drop されると `None` が返り続けるので、それ以降は待たない。
        // 終了そのものは Shutdown の側で検知する (送り手は同じハンドルが持っている)
        let mut commands_open = true;
        loop {
            // Ready / Resumed を受け取るまではコマンドを送らない
            let authenticated = connected.authenticated_at.is_some();
            let has_capacity = self.limiter.has_command_capacity();
            let command_ready = commands_open && authenticated && has_capacity;
            let rate_limited = authenticated && !has_capacity;
            let next_free = self.limiter.next_free();
            let heartbeat_due = connected.heartbeat.deadline();
            let identify_pending = connected.identify_at.is_some();
            let identify_due = connected.identify_at.unwrap_or(heartbeat_due);

            // 待つところだけを終了指示と競わせる。受け取ったものの処理 (送信を含む) は
            // 途中で止めない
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
                    // 圧縮したペイロードと ETF は binary で届く。展開できなければ繋ぎ直す。
                    // 展開はできたが中身を読めないものは、読めない JSON と同じく捨てる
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

    /// Resume できるなら Resume を送る。できなければ Identify の時刻を予約し、
    /// 来ていればすぐ送る。まだならその時刻を返す (受信ループで待ってから送る)。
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

    /// 受信したペイロードを処理する。接続を終えるべきときは `Some` を返す。
    async fn handle_payload(
        &mut self,
        text: &str,
        sink: &mut Sink,
        connected: &mut Connected,
    ) -> Result<Option<Outcome>, ConnectionError> {
        // 1 つ読めないだけで切ると、Resume で同じものがまた届いて繰り返しになりうる。
        // 読めないものは捨てて接続は保つ (中身は大きく、個人の発言も含むのでログに出さない)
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
                // Discord から求められたら、すぐに送る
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
                // Discord の推奨どおり少し待ってからやり直す (待つのは run 側)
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

    /// トークンを含みうるので、送信内容はログに出さない。
    ///
    /// 相手が受け取らず送信が詰まると、その間はハートビートの見張りも止まるので、
    /// 時間を区切って失敗にする (接続を捨てて繋ぎ直す)。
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

    /// close frame を送る。すでに切れていたり詰まっていたりすることもあるので、
    /// 失敗は無視し、待つのも送信と同じ時間まで。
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
            // 圧縮するときや ETF のときは Hello も binary で届く。Hello を読めなければ繋ぎ直す
            WsMessage::Binary(data) => decoder.binary(&data)?,
            WsMessage::Close(frame) => {
                // Hello の前に閉じられても、close code が致命的なら止める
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

/// 再接続の待ち時間。0 → 1 → 2 → 4 … 単位 × 2^n、上限あり。
/// Ready / Resumed のあとしばらく続いた接続が切れたときにリセット。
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

    /// ほかの crate (reqwest など) に頼らず、TLS の暗号の実装が選ばれている。
    /// 選ばれていないと、接続しようとした時点で panic する。
    #[test]
    #[expect(
        deprecated,
        reason = "tokio-tungstenite が TLS の設定を作るときに通るのがこの道なので、わざとこれで確かめる"
    )]
    fn tls_crypto_provider_is_available() {
        let _ = rustls::ClientConfig::builder();
    }

    #[test]
    fn backoff_grows_and_caps() {
        let mut b = Backoff::new(Duration::from_secs(1), Duration::from_secs(60));
        let delays: Vec<u64> = (0..9).map(|_| b.next_delay().as_secs()).collect();
        assert_eq!(delays, [0, 1, 2, 4, 8, 16, 32, 60, 60]);
        b.reset();
        assert_eq!(b.next_delay(), Duration::ZERO);
    }
}
