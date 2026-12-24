//! テスト用の偽の Gateway (WebSocket) と、Discord の役をして ETF を作る補助。
//!
//! この crate のテストと、oxicord crate のテスト (起動・VC 参加・シャードの段取り) で使う。
//! `testing` の feature を付けたときだけ使える。

use std::time::Duration;

use futures_util::{SinkExt, StreamExt};
use serde_json::{Value, json};
use tokio::net::{TcpListener, TcpStream};
use tokio::time::{Instant, timeout};
use tokio_tungstenite::tungstenite::Message as WsMessage;
use tokio_tungstenite::tungstenite::handshake::server::{Request, Response};
use tokio_tungstenite::tungstenite::protocol::CloseFrame;
use tokio_tungstenite::{WebSocketStream, accept_hdr_async};

#[cfg(feature = "etf")]
pub use crate::etf::testing::discord_etf;
use crate::payload::opcode::{DISPATCH, HEARTBEAT, HEARTBEAT_ACK, HELLO, IDENTIFY, RESUME};

/// 待つ時間の上限。
pub const WAIT: Duration = Duration::from_secs(5);
/// テストの間に定期のハートビートが来ないくらい長い間隔 (ミリ秒)。
pub const LONG_INTERVAL_MS: u64 = 45_000;

/// 偽の Gateway。
pub struct FakeGateway {
    listener: TcpListener,
    /// 繋ぎ先の URL (`ws://127.0.0.1:port`)。
    pub url: String,
}

impl FakeGateway {
    /// 手元のポートで待ち受ける。
    pub async fn new() -> Self {
        Self::from_listener(TcpListener::bind("127.0.0.1:0").await.unwrap())
    }

    /// 待ち受けを済ませた `listener` から作る。
    #[must_use]
    pub fn from_listener(listener: TcpListener) -> Self {
        let url = format!("ws://{}", listener.local_addr().unwrap());
        Self { listener, url }
    }

    /// 次の TCP 接続を受け付ける (WebSocket のハンドシェイクはしない)。
    pub async fn accept_tcp(&self) -> TcpStream {
        let (tcp, _) = timeout(WAIT, self.listener.accept())
            .await
            .expect("client did not connect")
            .unwrap();
        tcp
    }

    /// 次の接続を受け付ける。2 つ目は接続したときの URL のパスとクエリ。
    pub async fn accept(&self) -> (FakeGatewayConn, String) {
        let tcp = self.accept_tcp().await;
        let mut path = String::new();
        let ws = accept_hdr_async(tcp, |req: &Request, res: Response| {
            path = req.uri().to_string();
            Ok(res)
        })
        .await
        .unwrap();
        (FakeGatewayConn { ws, etf: false }, path)
    }

    /// `duration` の間、繋ぎに来ないことを確かめる。
    pub async fn expect_no_connection(&self, duration: Duration) {
        assert!(
            timeout(duration, self.listener.accept()).await.is_err(),
            "reconnected without waiting"
        );
    }

    /// READY のペイロード (シーケンス番号は `seq`)。
    #[must_use]
    pub fn ready(&self, seq: u64) -> Value {
        json!({"op":DISPATCH,"t":"READY","s":seq,"d":{
            "v":10,
            "user":{"id":"1","username":"oxicord","global_name":null,"bot":true},
            "guilds":[{"id":"2","unavailable":true}],
            "session_id":"sess",
            "resume_gateway_url": self.url,
            "application":{"id":"3","flags":0}
        }})
    }
}

/// 偽の Gateway の 1 つの接続。
pub struct FakeGatewayConn {
    /// WebSocket の接続そのもの (形の崩れたものを送るときなどに使う)。
    pub ws: WebSocketStream<TcpStream>,
    /// ETF でやり取りする (`encoding=etf`)。`false` なら JSON。
    pub etf: bool,
}

impl FakeGatewayConn {
    /// ペイロードを、この接続の形のバイト列にする (圧縮する前)。
    #[must_use]
    pub fn encode(&self, v: &Value) -> Vec<u8> {
        if self.etf {
            #[cfg(feature = "etf")]
            return discord_etf(v);
        }
        v.to_string().into_bytes()
    }

    /// 受け取ったメッセージを JSON の値にする。ペイロードでなければ `None`。
    #[must_use]
    pub fn decode(&self, message: &WsMessage) -> Option<Value> {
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

    /// ペイロードを送る (ETF の接続なら ETF にする)。
    pub async fn send(&mut self, v: Value) {
        let message = if self.etf {
            WsMessage::binary(self.encode(&v))
        } else {
            WsMessage::text(v.to_string())
        };
        self.ws.send(message).await.unwrap();
    }

    /// Hello を送る。
    pub async fn hello(&mut self, interval_ms: u64) {
        self.send(json!({"op":HELLO,"d":{"heartbeat_interval":interval_ms}}))
            .await;
    }

    /// ハートビートの ACK を送る。
    pub async fn ack(&mut self) {
        self.send(json!({"op":HEARTBEAT_ACK})).await;
    }

    /// Dispatch (op 0) を送る。
    pub async fn dispatch(&mut self, name: &str, seq: u64, d: Value) {
        self.send(json!({"op":DISPATCH,"t":name,"s":seq,"d":d}))
            .await;
    }

    /// 次のペイロード。閉じられたら `Err` (中身は close code)。
    pub async fn recv_raw(&mut self) -> Result<Value, Option<u16>> {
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
    pub async fn recv_op(&mut self, op: u8) -> Value {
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
    pub async fn recv_op_without_ack(&mut self, op: u8) -> Value {
        loop {
            let v = self.recv_raw().await.expect("closed unexpectedly");
            if v["op"] == op {
                return v;
            }
            assert_eq!(v["op"], HEARTBEAT, "expected op {op}, got {v}");
        }
    }

    /// Hello を送り、Identify を待つ。
    pub async fn expect_identify(&mut self) -> Value {
        self.hello(LONG_INTERVAL_MS).await;
        self.recv_op(IDENTIFY).await
    }

    /// Hello を送り、Resume を待つ。
    pub async fn expect_resume(&mut self) -> Value {
        self.hello(LONG_INTERVAL_MS).await;
        self.recv_op(RESUME).await
    }

    /// 指定した時間、ハートビート以外が届かないことを確かめる。
    pub async fn expect_quiet(&mut self, duration: Duration) {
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
    pub async fn expect_close(&mut self) -> Option<u16> {
        loop {
            match self.recv_raw().await {
                Err(code) => return code,
                Ok(v) => assert_eq!(v["op"], HEARTBEAT, "expected close, got {v}"),
            }
        }
    }

    /// こちらから `code` で閉じる。
    pub async fn close(&mut self, code: u16) {
        let frame = CloseFrame {
            code: code.into(),
            reason: "bye".into(),
        };
        let _ = self.ws.send(WsMessage::Close(Some(frame))).await;
    }

    /// Hello → Identify → READY まで進める。届いた Identify を返す。
    pub async fn login(&mut self, server: &FakeGateway, seq: u64) -> Value {
        let identify = self.expect_identify().await;
        self.send(server.ready(seq)).await;
        identify
    }
}
