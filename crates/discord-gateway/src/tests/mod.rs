//! 手元に立てた偽の Gateway サーバーに繋いで、接続の流れを確かめる。
//!
//! 偽のサーバーと、テストで共通に使う補助はここにまとめ、テストは機能ごとのファイルに置く。

#[cfg(any(feature = "zlib-stream", feature = "zstd-stream"))]
mod compression;
mod connection;
#[cfg(feature = "etf")]
mod etf;
mod reconnect;
mod shards;

use std::time::Duration;

use futures_util::{SinkExt, StreamExt};
use serde_json::{Value, json};
use tokio::net::{TcpListener, TcpSocket, TcpStream};
use tokio::task::JoinHandle;
use tokio::time::{Instant, timeout};
use tokio_tungstenite::tungstenite::Message as WsMessage;
use tokio_tungstenite::tungstenite::handshake::server::{Request, Response};
use tokio_tungstenite::tungstenite::protocol::CloseFrame;
use tokio_tungstenite::{WebSocketStream, accept_hdr_async};

use crate::config::Timings;
use crate::payload::opcode::{
    DISPATCH, HEARTBEAT, HEARTBEAT_ACK, HELLO, IDENTIFY, INVALID_SESSION, RECONNECT, RESUME,
    VOICE_STATE_UPDATE,
};
use crate::*;

const WAIT: Duration = Duration::from_secs(5);
/// この間、余計なものが届かないことを確かめる ([`Conn::expect_quiet`])。
const QUIET: Duration = Duration::from_millis(100);
const TOKEN: &str = "test-token";
/// テストの間に定期のハートビートが来ないくらい長い間隔。
const LONG_INTERVAL_MS: u64 = 45_000;

struct FakeGateway {
    listener: TcpListener,
    url: String,
}

impl FakeGateway {
    async fn new() -> Self {
        Self::from_listener(TcpListener::bind("127.0.0.1:0").await.unwrap())
    }

    fn from_listener(listener: TcpListener) -> Self {
        let url = format!("ws://{}", listener.local_addr().unwrap());
        Self { listener, url }
    }

    /// 次の TCP 接続を受け付ける (WebSocket のハンドシェイクはしない)。
    async fn accept_tcp(&self) -> TcpStream {
        let (tcp, _) = timeout(WAIT, self.listener.accept())
            .await
            .expect("client did not connect")
            .unwrap();
        tcp
    }

    /// 次の接続を受け付ける。2 つ目は接続したときの URL のパスとクエリ。
    async fn accept(&self) -> (Conn, String) {
        let tcp = self.accept_tcp().await;
        let mut path = String::new();
        let ws = accept_hdr_async(tcp, |req: &Request, res: Response| {
            path = req.uri().to_string();
            Ok(res)
        })
        .await
        .unwrap();
        (Conn { ws, etf: false }, path)
    }

    /// `duration` の間、繋ぎに来ないことを確かめる。
    async fn expect_no_connection(&self, duration: Duration) {
        assert!(
            timeout(duration, self.listener.accept()).await.is_err(),
            "reconnected without waiting"
        );
    }

    fn config(&self) -> GatewayConfig {
        let mut config =
            GatewayConfig::new(TOKEN, Intents::GUILDS | Intents::GUILD_MESSAGES).url(&self.url);
        config.timings = Timings {
            connect_timeout: Duration::from_secs(2),
            send_timeout: Duration::from_secs(2),
            hello_timeout: Duration::from_secs(2),
            identify_interval: Duration::from_millis(50),
            invalid_session_delay: (Duration::from_millis(10), Duration::from_millis(20)),
            backoff_unit: Duration::from_millis(10),
            backoff_max: Duration::from_millis(50),
            stable_after: Duration::from_secs(1),
        };
        config
    }

    fn ready(&self, seq: u64) -> Value {
        json!({"op":DISPATCH,"t":"READY","s":seq,"d":{
            "v":10,
            "user":{"id":"1","username":"rikka","global_name":null,"bot":true},
            "guilds":[{"id":"2","unavailable":true}],
            "session_id":"sess",
            "resume_gateway_url": self.url,
            "application":{"id":"3","flags":0}
        }})
    }
}

struct Conn {
    ws: WebSocketStream<TcpStream>,
    /// ETF でやり取りする (`encoding=etf`)。`false` なら JSON。
    etf: bool,
}

impl Conn {
    /// ペイロードを、この接続の形のバイト列にする (圧縮する前)。
    fn encode(&self, v: &Value) -> Vec<u8> {
        if self.etf {
            #[cfg(feature = "etf")]
            return crate::etf::testing::discord_etf(v);
        }
        v.to_string().into_bytes()
    }

    /// 受け取ったメッセージを JSON の値にする。ペイロードでなければ `None`。
    fn decode(&self, message: &WsMessage) -> Option<Value> {
        match message {
            WsMessage::Text(text) => {
                assert!(!self.etf, "client sent text over etf: {text}");
                Some(serde_json::from_str(text).unwrap())
            }
            WsMessage::Binary(data) => {
                assert!(self.etf, "client sent binary over json");
                #[cfg(feature = "etf")]
                return Some(serde_json::from_str(&crate::etf::to_json(data).unwrap()).unwrap());
                #[cfg(not(feature = "etf"))]
                unreachable!("{data:?}")
            }
            _ => None,
        }
    }

    async fn send(&mut self, v: Value) {
        let message = if self.etf {
            WsMessage::binary(self.encode(&v))
        } else {
            WsMessage::text(v.to_string())
        };
        self.ws.send(message).await.unwrap();
    }

    async fn hello(&mut self, interval_ms: u64) {
        self.send(json!({"op":HELLO,"d":{"heartbeat_interval":interval_ms}}))
            .await;
    }

    async fn ack(&mut self) {
        self.send(json!({"op":HEARTBEAT_ACK})).await;
    }

    async fn dispatch(&mut self, name: &str, seq: u64) {
        self.send(json!({"op":DISPATCH,"t":name,"s":seq,"d":{}}))
            .await;
    }

    /// 次のペイロード。閉じられたら `Err` (中身は close code)。
    async fn recv_raw(&mut self) -> Result<Value, Option<u16>> {
        loop {
            let message = timeout(WAIT, self.ws.next())
                .await
                .expect("client sent nothing")
                .expect("client disconnected")
                .unwrap();
            if let WsMessage::Close(frame) = message {
                return Err(frame.map(|f| u16::from(f.code)));
            }
            if let Some(v) = self.decode(&message) {
                return Ok(v);
            }
        }
    }

    /// 指定した op のペイロードを待つ。途中のハートビートには ACK を返す。
    async fn recv_op(&mut self, op: u8) -> Value {
        loop {
            let v = self.recv_raw().await.expect("closed unexpectedly");
            if v["op"] == op {
                return v;
            }
            assert_eq!(v["op"], HEARTBEAT, "expected op {op}, got {v}");
            self.ack().await;
        }
    }

    /// 指定した op のペイロードを待つ。途中のハートビートには ACK を返さない。
    async fn recv_op_without_ack(&mut self, op: u8) -> Value {
        loop {
            let v = self.recv_raw().await.expect("closed unexpectedly");
            if v["op"] == op {
                return v;
            }
            assert_eq!(v["op"], HEARTBEAT, "expected op {op}, got {v}");
        }
    }

    /// Hello を送り、Identify を待つ。
    async fn expect_identify(&mut self) -> Value {
        self.hello(LONG_INTERVAL_MS).await;
        self.recv_op(IDENTIFY).await
    }

    /// Hello を送り、Resume を待つ。
    async fn expect_resume(&mut self) -> Value {
        self.hello(LONG_INTERVAL_MS).await;
        self.recv_op(RESUME).await
    }

    /// 指定した時間、ハートビート以外が届かないことを確かめる。
    async fn expect_quiet(&mut self, duration: Duration) {
        let deadline = Instant::now() + duration;
        loop {
            match tokio::time::timeout_at(deadline, self.ws.next()).await {
                Err(_) => return,
                Ok(Some(Ok(message @ (WsMessage::Text(_) | WsMessage::Binary(_))))) => {
                    let v = self.decode(&message).unwrap();
                    assert_eq!(v["op"], HEARTBEAT, "unexpected payload {v}");
                    self.ack().await;
                }
                Ok(other) => panic!("unexpected {other:?}"),
            }
        }
    }

    /// クライアントが閉じるのを待ち、close code を返す。途中のハートビートには ACK を返さない。
    async fn expect_close(&mut self) -> Option<u16> {
        loop {
            match self.recv_raw().await {
                Err(code) => return code,
                Ok(v) => assert_eq!(v["op"], HEARTBEAT, "expected close, got {v}"),
            }
        }
    }

    async fn close(&mut self, code: u16) {
        let frame = CloseFrame {
            code: code.into(),
            reason: "bye".into(),
        };
        let _ = self.ws.send(WsMessage::Close(Some(frame))).await;
    }

    /// Hello → Identify → READY まで進める。
    async fn login(&mut self, server: &FakeGateway, seq: u64) -> Value {
        let identify = self.expect_identify().await;
        self.send(server.ready(seq)).await;
        identify
    }
}

async fn next(events: &mut GatewayEvents) -> GatewayEvent {
    timeout(WAIT, events.recv())
        .await
        .expect("no event")
        .expect("events closed")
}

/// 次のイベントが Disconnected であることを確かめて、中身を返す。
async fn next_disconnected(events: &mut GatewayEvents) -> GatewayDisconnected {
    match next(events).await {
        GatewayEvent::Disconnected(d) => d,
        other => panic!("expected Disconnected, got {other:?}"),
    }
}

/// タスクが終わるのを待つ。
async fn join(task: JoinHandle<Result<(), Error>>) -> Result<(), Error> {
    timeout(WAIT, task)
        .await
        .expect("gateway task did not finish")
        .expect("gateway task panicked")
}

/// 終了を指示して、タスクが正常に終わるのを待つ。
async fn stop(handle: &GatewayHandle, task: JoinHandle<Result<(), Error>>) {
    handle.shutdown();
    join(task).await.unwrap();
}

/// サーバーの ID のうち、シャードを決める部分 (`>> 22`) が `n` になるもの。
fn guild(n: u64) -> discord_model::GuildId {
    discord_model::GuildId::new(n << 22)
}

async fn next_shard(events: &mut ShardEvents) -> ShardEvent {
    timeout(WAIT, events.recv())
        .await
        .expect("no event")
        .expect("events closed")
}

/// `n` 個のシャードの接続を受け付け、Hello を送って Identify を待つ。
/// シャードの番号の順に並べて、Identify と一緒に返す。
async fn accept_shards(server: &FakeGateway, n: usize) -> Vec<(Conn, Value)> {
    let mut conns = Vec::new();
    for _ in 0..n {
        let (conn, _) = server.accept().await;
        conns.push(conn);
    }
    let mut shards = Vec::new();
    for mut conn in conns {
        let identify = conn.expect_identify().await;
        shards.push((conn, identify));
    }
    shards.sort_by_key(|(_, identify)| identify["d"]["shard"][0].as_u64());
    shards
}

/// すべてのシャードに終了を指示して、タスクが正常に終わるのを待つ。
async fn stop_group(handle: &ShardGroupHandle, task: JoinHandle<Result<(), Error>>) {
    handle.shutdown();
    join(task).await.unwrap();
}
