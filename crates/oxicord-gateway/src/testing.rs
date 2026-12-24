//! A fake Gateway (WebSocket) for tests, and helpers that play Discord's role and build ETF.
//!
//! Used by this crate's tests and the oxicord crate's tests (startup, joining voice, the shard sequence).
//! Available only with the `testing` feature.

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

/// The upper bound on waiting.
pub const WAIT: Duration = Duration::from_secs(5);
/// An interval (in milliseconds) long enough that no regular heartbeat arrives during a test.
pub const LONG_INTERVAL_MS: u64 = 45_000;

/// A fake Gateway.
pub struct FakeGateway {
    listener: TcpListener,
    /// The URL to connect to (`ws://127.0.0.1:port`).
    pub url: String,
}

impl FakeGateway {
    /// Listens on a local port.
    pub async fn new() -> Self {
        Self::from_listener(TcpListener::bind("127.0.0.1:0").await.unwrap())
    }

    /// Creates one from an already listening `listener`.
    #[must_use]
    pub fn from_listener(listener: TcpListener) -> Self {
        let url = format!("ws://{}", listener.local_addr().unwrap());
        Self { listener, url }
    }

    /// Accepts the next TCP connection (without the WebSocket handshake).
    pub async fn accept_tcp(&self) -> TcpStream {
        let (tcp, _) = timeout(WAIT, self.listener.accept())
            .await
            .expect("client did not connect")
            .unwrap();
        tcp
    }

    /// Accepts the next connection. The second value is the path and query of the URL it connected with.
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

    /// Checks that nothing connects for `duration`.
    pub async fn expect_no_connection(&self, duration: Duration) {
        assert!(
            timeout(duration, self.listener.accept()).await.is_err(),
            "reconnected without waiting"
        );
    }

    /// Returns a READY payload (with sequence number `seq`).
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

/// A single connection of the fake Gateway.
pub struct FakeGatewayConn {
    /// The WebSocket connection itself (used for sending malformed things, etc.).
    pub ws: WebSocketStream<TcpStream>,
    /// Communicates in ETF (`encoding=etf`). JSON if `false`.
    pub etf: bool,
}

impl FakeGatewayConn {
    /// Turns a payload into bytes in this connection's format (before compression).
    #[must_use]
    pub fn encode(&self, v: &Value) -> Vec<u8> {
        if self.etf {
            #[cfg(feature = "etf")]
            return discord_etf(v);
        }
        v.to_string().into_bytes()
    }

    /// Turns a received message into a JSON value. Returns `None` if it is not a payload.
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

    /// Sends a payload (as ETF on an ETF connection).
    pub async fn send(&mut self, v: Value) {
        let message = if self.etf {
            WsMessage::binary(self.encode(&v))
        } else {
            WsMessage::text(v.to_string())
        };
        self.ws.send(message).await.unwrap();
    }

    /// Sends Hello.
    pub async fn hello(&mut self, interval_ms: u64) {
        self.send(json!({"op":HELLO,"d":{"heartbeat_interval":interval_ms}}))
            .await;
    }

    /// Sends a heartbeat ACK.
    pub async fn ack(&mut self) {
        self.send(json!({"op":HEARTBEAT_ACK})).await;
    }

    /// Sends a Dispatch (op 0).
    pub async fn dispatch(&mut self, name: &str, seq: u64, d: Value) {
        self.send(json!({"op":DISPATCH,"t":name,"s":seq,"d":d}))
            .await;
    }

    /// Returns the next payload, or `Err` (holding the close code) if closed.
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

    /// Waits for a payload with the given op. ACKs heartbeats in between.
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

    /// Waits for a payload with the given op. Does not ACK heartbeats in between.
    pub async fn recv_op_without_ack(&mut self, op: u8) -> Value {
        loop {
            let v = self.recv_raw().await.expect("closed unexpectedly");
            if v["op"] == op {
                return v;
            }
            assert_eq!(v["op"], HEARTBEAT, "expected op {op}, got {v}");
        }
    }

    /// Sends Hello and waits for Identify.
    pub async fn expect_identify(&mut self) -> Value {
        self.hello(LONG_INTERVAL_MS).await;
        self.recv_op(IDENTIFY).await
    }

    /// Sends Hello and waits for Resume.
    pub async fn expect_resume(&mut self) -> Value {
        self.hello(LONG_INTERVAL_MS).await;
        self.recv_op(RESUME).await
    }

    /// Checks that nothing but heartbeats arrives for the given time.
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

    /// Waits for the client to close and returns the close code. Does not ACK heartbeats in between.
    pub async fn expect_close(&mut self) -> Option<u16> {
        loop {
            match self.recv_raw().await {
                Err(code) => return code,
                Ok(v) => assert_eq!(v["op"], HEARTBEAT, "expected close, got {v}"),
            }
        }
    }

    /// Closes from our side with `code`.
    pub async fn close(&mut self, code: u16) {
        let frame = CloseFrame {
            code: code.into(),
            reason: "bye".into(),
        };
        let _ = self.ws.send(WsMessage::Close(Some(frame))).await;
    }

    /// Proceeds through Hello → Identify → READY. Returns the received Identify.
    pub async fn login(&mut self, server: &FakeGateway, seq: u64) -> Value {
        let identify = self.expect_identify().await;
        self.send(server.ready(seq)).await;
        identify
    }
}
