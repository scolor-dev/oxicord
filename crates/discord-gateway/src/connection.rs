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

use std::time::Duration;

use futures_util::stream::{SplitSink, SplitStream};
use futures_util::{SinkExt, StreamExt};
use serde::Serialize;
use tokio::net::TcpStream;
use tokio::sync::{mpsc, watch};
use tokio::time::{Instant, sleep, sleep_until, timeout};
use tokio_tungstenite::tungstenite::Message as WsMessage;
use tokio_tungstenite::tungstenite::protocol::CloseFrame;
use tokio_tungstenite::tungstenite::protocol::frame::coding::CloseCode;
use tokio_tungstenite::{MaybeTlsStream, WebSocketStream, connect_async};

use crate::Error;
use crate::channel::EventSender;
use crate::close_code::{CloseAction, classify};
use crate::command::{Command, shutdown_requested};
use crate::config::GatewayConfig;
use crate::event::{Disconnected, Dispatch, Event};
use crate::heartbeat::{Heartbeat, jitter};
use crate::payload::{self, Hello, Identify, Incoming, ReadySession, Resume, opcode};
use crate::ratelimit::RateLimiter;
use crate::session::Session;

type Ws = WebSocketStream<MaybeTlsStream<TcpStream>>;
type Sink = SplitSink<Ws, WsMessage>;
type Stream = SplitStream<Ws>;

/// 1000 / 1001 で閉じるとセッションが無効になるので、Resume したいときはこれで閉じる。
const CLOSE_RESUMABLE: u16 = 4000;
const CLOSE_NORMAL: u16 = 1000;

/// 1 回の接続がどう終わったか。
#[derive(Debug, PartialEq, Eq)]
enum Outcome {
    /// 終了指示を受けた、ハンドルがすべて drop された、またはイベントの受け取り手がいない。
    Shutdown,
    /// 再接続する。Resume するかどうかは `Session` で決まる。
    Reconnect { code: Option<u16> },
    /// 少なくとも指定時間待ってから再接続する (op 9 Invalid Session)。
    ReconnectAfter(Duration),
}

pub(crate) struct Runner {
    config: GatewayConfig,
    session: Session,
    events: EventSender,
    commands: mpsc::Receiver<Command>,
    shutdown: watch::Receiver<bool>,
    latency: watch::Sender<Option<Duration>>,
    limiter: RateLimiter,
    backoff: Backoff,
    last_identify: Option<Instant>,
    /// 今の接続で Ready / Resumed を受け取った時刻。
    authenticated_at: Option<Instant>,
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
        Self {
            config,
            session: Session::default(),
            events,
            commands,
            shutdown,
            latency,
            limiter: RateLimiter::new(),
            backoff,
            last_identify: None,
            authenticated_at: None,
        }
    }

    pub async fn run(mut self) -> Result<(), Error> {
        let mut min_delay = Duration::ZERO;
        loop {
            // 再接続の待ち時間と op 9 の待ち時間の長い方 (二重には待たない)。
            // Identify するなら、前回の Identify から決まった間隔も空ける
            let mut delay = self.backoff.next_delay().max(min_delay);
            min_delay = Duration::ZERO;
            if !self.session.can_resume()
                && let Some(last) = self.last_identify
            {
                let ready_at = last + self.config.timings.identify_interval;
                delay = delay.max(ready_at.saturating_duration_since(Instant::now()));
            }
            if !delay.is_zero() {
                tracing::debug!(?delay, "waiting before connecting");
                let mut shutdown = self.shutdown.clone();
                tokio::select! {
                    _ = sleep(delay) => {}
                    _ = shutdown_requested(&mut shutdown) => return self.finish(Ok(())),
                }
            }

            self.authenticated_at = None;
            self.limiter.reset();
            let result = self.connect_once().await;
            let authenticated_at = self.authenticated_at.take();
            let was_authenticated = authenticated_at.is_some();
            self.latency.send_replace(None);
            // しばらく続いた接続のあとだけ待ち時間を戻す。Ready / Resumed の直後に
            // 切られるのを繰り返すとき (4008 など) に、間を空けずに繋ぎ続けないため
            if authenticated_at.is_some_and(|at| at.elapsed() >= self.config.timings.stable_after) {
                self.backoff.reset();
            }

            let code = match &result {
                Ok(Outcome::Shutdown) => return self.finish(Ok(())),
                Ok(Outcome::Reconnect { code }) => *code,
                Ok(Outcome::ReconnectAfter(delay)) => {
                    min_delay = *delay;
                    None
                }
                Err(e @ Error::Fatal { .. }) => {
                    tracing::error!(error = %e, "gateway stopped");
                    return self.finish(result.map(drop));
                }
                Err(e) => {
                    tracing::warn!(error = %e, "gateway connection failed");
                    None
                }
            };
            let resume = self.session.can_resume();
            tracing::info!(?code, resume, "reconnecting");
            if was_authenticated
                && !self
                    .events
                    .send(Event::Disconnected(Disconnected { code, resume }))
            {
                return self.finish(Ok(()));
            }
        }
    }

    fn finish(&self, result: Result<(), Error>) -> Result<(), Error> {
        if result.is_ok() {
            tracing::info!("gateway shut down");
        }
        result
    }

    async fn connect_once(&mut self) -> Result<Outcome, Error> {
        let base = match (&self.session.resume_url, self.session.can_resume()) {
            (Some(url), true) => url.as_str(),
            _ => self.config.url.as_str(),
        };
        let url = format!("{}/?v=10&encoding=json", base.trim_end_matches('/'));
        tracing::debug!(%url, "connecting");

        // 接続中も終了指示を受け付ける
        let mut shutdown = self.shutdown.clone();
        // 応答のない相手だと OS の既定では数分待たされるので、自分で区切る
        let ws = tokio::select! {
            result = timeout(self.config.timings.connect_timeout, connect_async(&url)) => {
                result.map_err(|_| Error::Timeout("connecting"))??.0
            }
            _ = shutdown_requested(&mut shutdown) => return Ok(Outcome::Shutdown),
        };
        let (mut sink, mut stream) = ws.split();

        let hello = tokio::select! {
            result = timeout(self.config.timings.hello_timeout, read_hello(&mut stream)) => {
                result.map_err(|_| Error::Timeout("waiting for Hello"))??
            }
            _ = shutdown_requested(&mut shutdown) => {
                self.close(&mut sink, CLOSE_NORMAL).await;
                return Ok(Outcome::Shutdown);
            }
        };
        if hello.heartbeat_interval == 0 {
            return Err(Error::Protocol("heartbeat interval is zero"));
        }
        let mut heartbeat = Heartbeat::new(Duration::from_millis(hello.heartbeat_interval));
        tracing::debug!(interval_ms = hello.heartbeat_interval, "received Hello");

        self.authenticate(&mut sink).await?;

        loop {
            // Ready / Resumed を受け取るまではコマンドを送らない
            let authenticated = self.authenticated_at.is_some();
            let command_ready = authenticated && self.limiter.has_command_capacity();
            let rate_limited = authenticated && !command_ready;
            let next_free = self.limiter.next_free();

            tokio::select! {
                message = stream.next() => {
                    let Some(message) = message else {
                        tracing::warn!("gateway stream ended");
                        return Ok(Outcome::Reconnect { code: None });
                    };
                    match message? {
                        WsMessage::Text(text) => {
                            if let Some(outcome) =
                                self.handle_payload(&text, &mut sink, &mut heartbeat).await?
                            {
                                return Ok(outcome);
                            }
                        }
                        WsMessage::Close(frame) => return self.on_close(frame),
                        WsMessage::Binary(_) => {
                            tracing::warn!("unexpected binary frame (compression is not requested)");
                        }
                        _ => {}
                    }
                }

                _ = sleep_until(heartbeat.deadline()) => {
                    if !heartbeat.acked() {
                        tracing::warn!("no heartbeat ACK; connection is a zombie");
                        self.close(&mut sink, CLOSE_RESUMABLE).await;
                        return Ok(Outcome::Reconnect { code: None });
                    }
                    self.send_heartbeat(&mut sink, &mut heartbeat).await?;
                }

                command = self.commands.recv(), if command_ready => match command {
                    // ハンドルがすべて drop された
                    None => {
                        self.close(&mut sink, CLOSE_NORMAL).await;
                        return Ok(Outcome::Shutdown);
                    }
                    Some(command) => {
                        tracing::debug!(op = command.opcode(), "sending command");
                        self.send(&mut sink, command.opcode(), &command).await?;
                    }
                },

                _ = sleep_until(next_free), if rate_limited => {}

                _ = shutdown_requested(&mut shutdown) => {
                    self.close(&mut sink, CLOSE_NORMAL).await;
                    return Ok(Outcome::Shutdown);
                }
            }
        }
    }

    async fn authenticate(&mut self, sink: &mut Sink) -> Result<(), Error> {
        if let (true, Some(session_id), Some(seq)) = (
            self.session.can_resume(),
            self.session.id.clone(),
            self.session.seq,
        ) {
            tracing::info!("resuming session");
            let resume = Resume {
                token: self.config.token.expose(),
                session_id: &session_id,
                seq,
            };
            let text = payload::encode(opcode::RESUME, &resume)?;
            self.send_raw(sink, text).await
        } else {
            tracing::info!(intents = ?self.config.intents, "identifying");
            self.session.clear();
            self.last_identify = Some(Instant::now());
            let identify = Identify::new(
                self.config.token.expose(),
                self.config.intents,
                self.config.presence.as_ref(),
            );
            let text = payload::encode(opcode::IDENTIFY, &identify)?;
            self.send_raw(sink, text).await
        }
    }

    /// 受信したペイロードを処理する。接続を終えるべきときは `Some` を返す。
    async fn handle_payload(
        &mut self,
        text: &str,
        sink: &mut Sink,
        heartbeat: &mut Heartbeat,
    ) -> Result<Option<Outcome>, Error> {
        // 1 つ読めないだけで切ると、Resume で同じものが再送されて繰り返しになりうる。
        // 読めないものは捨てて接続は保つ (中身は大きく、個人の発言も含むのでログに出さない)
        let payload: Incoming = match serde_json::from_str(text) {
            Ok(payload) => payload,
            Err(e) => {
                tracing::warn!(error = %e, len = text.len(), "ignoring unreadable payload");
                return Ok(None);
            }
        };

        match payload.op {
            opcode::DISPATCH => {
                let (Some(name), Some(seq)) = (payload.t.clone(), payload.s) else {
                    tracing::warn!("dispatch without name or seq");
                    return Ok(None);
                };
                self.session.seq = Some(seq);
                let event = self.on_dispatch(name, seq, payload);
                if !self.events.send(event) {
                    tracing::info!("event receiver dropped");
                    self.close(sink, CLOSE_NORMAL).await;
                    return Ok(Some(Outcome::Shutdown));
                }
            }
            opcode::HEARTBEAT => {
                // Discord から求められたら、すぐに送る
                self.send_heartbeat(sink, heartbeat).await?;
            }
            opcode::HEARTBEAT_ACK => {
                if let Some(latency) = heartbeat.on_ack() {
                    self.latency.send_replace(Some(latency));
                }
            }
            opcode::RECONNECT => {
                tracing::info!("server requested reconnect");
                self.close(sink, CLOSE_RESUMABLE).await;
                return Ok(Some(Outcome::Reconnect { code: None }));
            }
            opcode::INVALID_SESSION => {
                let resumable = payload.data::<bool>().unwrap_or(false);
                tracing::warn!(resumable, "invalid session");
                if !resumable {
                    self.session.clear();
                }
                self.close(sink, CLOSE_RESUMABLE).await;
                // Discord の推奨どおり少し待ってからやり直す (待つのは run 側)
                let (min, max) = self.config.timings.invalid_session_delay;
                let delay = min + (max.saturating_sub(min)).mul_f64(jitter());
                return Ok(Some(Outcome::ReconnectAfter(delay)));
            }
            opcode::HELLO => tracing::debug!("ignoring extra Hello"),
            op => tracing::debug!(op, "unhandled opcode"),
        }
        Ok(None)
    }

    fn on_dispatch(&mut self, name: String, seq: u64, payload: Incoming) -> Event {
        match name.as_str() {
            "READY" => {
                match payload.data::<ReadySession>() {
                    Ok(ready) => {
                        self.session.id = Some(ready.session_id);
                        self.session.resume_url = Some(ready.resume_gateway_url);
                    }
                    Err(e) => {
                        tracing::error!(error = %e, "READY has no session info; resume is disabled");
                    }
                }
                tracing::info!("ready");
                self.authenticated_at = Some(Instant::now());
                match payload.data() {
                    Ok(ready) => return Event::Ready(Box::new(ready)),
                    Err(e) => {
                        tracing::error!(error = %e, "failed to decode READY; passing it as a dispatch");
                    }
                }
            }
            "RESUMED" => {
                tracing::info!("resumed");
                self.authenticated_at = Some(Instant::now());
                return Event::Resumed;
            }
            _ => {}
        }
        let data = payload.d.unwrap_or_else(null);
        Event::Dispatch(Dispatch::new(name, seq, data))
    }

    fn on_close(&mut self, frame: Option<CloseFrame>) -> Result<Outcome, Error> {
        let Some(frame) = frame else {
            tracing::warn!("gateway closed the connection without a code");
            return Ok(Outcome::Reconnect { code: None });
        };
        let code = u16::from(frame.code);
        let reason = frame.reason.to_string();
        tracing::warn!(code, %reason, "gateway closed the connection");

        match classify(code) {
            CloseAction::Resume => Ok(Outcome::Reconnect { code: Some(code) }),
            CloseAction::Reidentify => {
                self.session.clear();
                Ok(Outcome::Reconnect { code: Some(code) })
            }
            CloseAction::Fatal => Err(Error::Fatal { code, reason }),
        }
    }

    async fn send_heartbeat(
        &mut self,
        sink: &mut Sink,
        heartbeat: &mut Heartbeat,
    ) -> Result<(), Error> {
        let seq = self.session.seq;
        self.send(sink, opcode::HEARTBEAT, &seq).await?;
        heartbeat.on_sent();
        Ok(())
    }

    async fn send<T: Serialize>(&mut self, sink: &mut Sink, op: u8, d: &T) -> Result<(), Error> {
        let text = payload::encode(op, d)?;
        self.send_raw(sink, text).await
    }

    /// トークンを含みうるので、送信内容はログに出さない。
    ///
    /// 相手が受け取らず送信が詰まると、その間はハートビートの見張りも止まるので、
    /// 時間を区切って失敗にする (接続を捨てて繋ぎ直す)。
    async fn send_raw(&mut self, sink: &mut Sink, text: String) -> Result<(), Error> {
        self.limiter.record();
        timeout(
            self.config.timings.send_timeout,
            sink.send(WsMessage::text(text)),
        )
        .await
        .map_err(|_| Error::Timeout("sending"))??;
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

fn null() -> Box<serde_json::value::RawValue> {
    serde_json::value::RawValue::from_string("null".into()).expect("valid JSON")
}

async fn read_hello(stream: &mut Stream) -> Result<Hello, Error> {
    while let Some(message) = stream.next().await {
        match message? {
            WsMessage::Text(text) => {
                let payload: Incoming = serde_json::from_str(&text)?;
                if payload.op == opcode::HELLO {
                    return Ok(payload.data()?);
                }
                tracing::debug!(op = payload.op, "ignoring payload before Hello");
            }
            WsMessage::Close(frame) => {
                // Hello の前に閉じられても、close code が致命的なら止める
                if let Some(frame) = frame {
                    let code = u16::from(frame.code);
                    if classify(code) == CloseAction::Fatal {
                        return Err(Error::Fatal {
                            code,
                            reason: frame.reason.to_string(),
                        });
                    }
                }
                return Err(Error::Protocol("closed before Hello"));
            }
            _ => {}
        }
    }
    Err(Error::Protocol("stream ended before Hello"))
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
            n => (self.unit * (1u32 << (n - 1).min(16))).min(self.max),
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

    #[test]
    fn backoff_grows_and_caps() {
        let mut b = Backoff::new(Duration::from_secs(1), Duration::from_secs(60));
        let delays: Vec<u64> = (0..9).map(|_| b.next_delay().as_secs()).collect();
        assert_eq!(delays, [0, 1, 2, 4, 8, 16, 32, 60, 60]);
        b.reset();
        assert_eq!(b.next_delay(), Duration::ZERO);
    }
}
