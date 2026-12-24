//! A fake voice server for tests (the Voice Gateway WebSocket and UDP).
//!
//! Used by this crate's tests and by the oxicord crate's tests (the VC join steps).
//! Available only with the `testing` feature.

use std::net::SocketAddr;
use std::time::Duration;

use futures_util::{SinkExt, StreamExt};
use oxicord_model::{DaveBinaryMessage, VoiceOpcode};
use serde_json::{Value, json};
use tokio::net::{TcpListener, TcpStream, UdpSocket};
use tokio::time::timeout;
use tokio_tungstenite::tungstenite::Message as WsMessage;
use tokio_tungstenite::tungstenite::protocol::CloseFrame;
use tokio_tungstenite::{WebSocketStream, accept_async};

use crate::crypto::{Cipher, KEY_LEN};
use crate::packet::MAX_UDP_PACKET;
use crate::{EncryptionMode, SecretKey, ip_discovery};

/// The maximum time to wait.
pub const WAIT: Duration = Duration::from_secs(5);
/// The key handed out in Session Description.
pub const KEY: [u8; KEY_LEN] = [5; KEY_LEN];

/// A fake voice server.
pub struct FakeVoiceServer {
    listener: TcpListener,
    /// The voice UDP socket.
    pub udp: UdpSocket,
    /// The value to put into the `endpoint` of `VOICE_SERVER_UPDATE` (`ws://127.0.0.1:port`).
    pub endpoint: String,
}

/// Something received from the client.
#[derive(Debug)]
#[non_exhaustive]
pub enum ClientMessage {
    /// A JSON message (op code and `d`).
    Json {
        /// The op code.
        op: u8,
        /// The payload.
        d: Value,
    },
    /// A DAVE binary message.
    Binary(DaveBinaryMessage),
}

/// A single connection of the fake server.
pub struct FakeVoiceConn {
    ws: WebSocketStream<TcpStream>,
    seq: u16,
    /// The client's UDP address, learned through IP Discovery.
    pub client_udp: Option<SocketAddr>,
}

impl FakeVoiceServer {
    /// Listens on local ports (WebSocket and UDP).
    pub async fn new() -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let udp = UdpSocket::bind("127.0.0.1:0").await.unwrap();
        let endpoint = format!("ws://{}", listener.local_addr().unwrap());
        Self {
            listener,
            udp,
            endpoint,
        }
    }

    /// Accepts the next connection.
    pub async fn accept(&self) -> FakeVoiceConn {
        let (tcp, _) = timeout(WAIT, self.listener.accept())
            .await
            .expect("client did not connect")
            .unwrap();
        FakeVoiceConn {
            ws: accept_async(tcp).await.unwrap(),
            seq: 0,
            client_udp: None,
        }
    }

    /// Decrypts a received audio packet.
    #[must_use]
    pub fn cipher(mode: &EncryptionMode) -> Cipher {
        Cipher::new(mode, &SecretKey::new(KEY)).unwrap()
    }

    /// Receives the next UDP packet (after IP Discovery, the client sends only audio).
    pub async fn recv_udp(&self) -> (Vec<u8>, SocketAddr) {
        let mut buf = vec![0u8; MAX_UDP_PACKET];
        let (n, from) = timeout(WAIT, self.udp.recv_from(&mut buf))
            .await
            .expect("no udp packet")
            .unwrap();
        buf.truncate(n);
        (buf, from)
    }
}

impl FakeVoiceConn {
    /// Sends a JSON message (with `seq`, that number is sent).
    pub async fn send_json(&mut self, op: VoiceOpcode, d: Value, seq: Option<u16>) {
        let mut message = json!({ "op": op.value(), "d": d });
        if let Some(seq) = seq {
            message["seq"] = json!(seq);
            self.seq = seq;
        }
        self.ws
            .send(WsMessage::text(message.to_string()))
            .await
            .unwrap();
    }

    /// Sends a DAVE binary message (advancing the sequence number by one).
    pub async fn send_binary(&mut self, message: &DaveBinaryMessage) {
        self.seq = self.seq.wrapping_add(1);
        let bytes = message.encode_from_server(self.seq);
        self.ws.send(WsMessage::Binary(bytes.into())).await.unwrap();
    }

    /// Receives the next message. Heartbeats are answered with an ACK and skipped.
    pub async fn recv(&mut self) -> ClientMessage {
        loop {
            let message = timeout(WAIT, self.ws.next())
                .await
                .expect("no message from the client")
                .expect("connection closed")
                .unwrap();
            match message {
                WsMessage::Text(text) => {
                    let v: Value = serde_json::from_str(&text).unwrap();
                    let op = u8::try_from(v["op"].as_u64().unwrap()).unwrap();
                    if op == VoiceOpcode::Heartbeat.value() {
                        let t = v["d"]["t"].clone();
                        self.send_json(VoiceOpcode::HeartbeatAck, json!({ "t": t }), None)
                            .await;
                        continue;
                    }
                    return ClientMessage::Json {
                        op,
                        d: v["d"].clone(),
                    };
                }
                WsMessage::Binary(bytes) => {
                    return ClientMessage::Binary(
                        DaveBinaryMessage::decode_from_client(&bytes).unwrap(),
                    );
                }
                WsMessage::Close(_) => panic!("closed by the client"),
                _ => {}
            }
        }
    }

    /// Receives the next JSON message, checks its op code and returns the payload
    /// (DAVE binary messages are skipped).
    pub async fn expect(&mut self, op: VoiceOpcode) -> Value {
        loop {
            match self.recv().await {
                ClientMessage::Json { op: got, d } => {
                    assert_eq!(got, op.value(), "unexpected message: {d}");
                    return d;
                }
                ClientMessage::Binary(_) => {}
            }
        }
    }

    /// Returns the next JSON message (other than heartbeats) together with its op code.
    pub async fn next_json(&mut self) -> (u8, Value) {
        loop {
            if let ClientMessage::Json { op, d } = self.recv().await {
                return (op, d);
            }
        }
    }

    /// Closes the connection.
    pub async fn close(&mut self, code: u16) {
        let frame = CloseFrame {
            code: code.into(),
            reason: "".into(),
        };
        let _ = self.ws.send(WsMessage::Close(Some(frame))).await;
    }

    /// Waits for the client to close (until a Close arrives or the connection drops).
    pub async fn wait_closed(&mut self) -> Option<u16> {
        loop {
            match timeout(WAIT, self.ws.next()).await.expect("not closed") {
                None | Some(Err(_)) => return None,
                Some(Ok(WsMessage::Close(frame))) => return frame.map(|f| u16::from(f.code)),
                Some(Ok(_)) => {}
            }
        }
    }

    /// Sends Hello and receives Identify. Returns the Identify payload.
    pub async fn hello(&mut self) -> Value {
        self.send_json(
            VoiceOpcode::Hello,
            json!({ "heartbeat_interval": 30_000.0, "v": 8 }),
            None,
        )
        .await;
        let (op, d) = self.next_json().await;
        assert!(
            op == VoiceOpcode::Identify.value() || op == VoiceOpcode::Resume.value(),
            "expected identify or resume, got op {op}: {d}"
        );
        d
    }

    /// The steps from Hello to Session Description. Returns the Identify payload.
    ///
    /// Hands out the UDP address (the fake server's UDP) in Ready, answers IP Discovery, receives
    /// Select Protocol (which should choose AES-GCM), then sends Session Description.
    pub async fn handshake(&mut self, server: &FakeVoiceServer, ssrc: u32, dave: u16) -> Value {
        let identify = self.hello().await;
        let port = server.udp.local_addr().unwrap().port();
        self.send_json(
            VoiceOpcode::Ready,
            json!({
                "ssrc": ssrc, "ip": "127.0.0.1", "port": port,
                "modes": ["aead_xchacha20_poly1305_rtpsize", "aead_aes256_gcm_rtpsize", "xsalsa20_poly1305"],
            }),
            None,
        )
        .await;
        // IP Discovery
        let (request, from) = server.recv_udp().await;
        assert_eq!(request.as_slice(), &ip_discovery::request(ssrc));
        let response = ip_discovery::response(ssrc, "127.0.0.1", from.port()).unwrap();
        server.udp.send_to(&response, from).await.unwrap();
        self.client_udp = Some(from);

        let select = self.expect(VoiceOpcode::SelectProtocol).await;
        assert_eq!(select["protocol"], "udp");
        assert_eq!(select["data"]["mode"], "aead_aes256_gcm_rtpsize");
        assert_eq!(select["data"]["port"], from.port());
        self.send_json(
            VoiceOpcode::SessionDescription,
            json!({
                "mode": "aead_aes256_gcm_rtpsize",
                "secret_key": KEY,
                "dave_protocol_version": dave,
            }),
            Some(self.seq.wrapping_add(1)),
        )
        .await;
        identify
    }
}
