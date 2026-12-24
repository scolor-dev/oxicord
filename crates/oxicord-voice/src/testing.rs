//! テスト用の偽の音声サーバー (Voice Gateway の WebSocket と UDP)。
//!
//! この crate のテストと、oxicord crate のテスト (VC 参加の段取り) で使う。
//! `testing` の feature を付けたときだけ使える。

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

/// 待つ時間の上限。
pub const WAIT: Duration = Duration::from_secs(5);
/// Session Description で渡す鍵。
pub const KEY: [u8; KEY_LEN] = [5; KEY_LEN];

/// 偽の音声サーバー。
pub struct FakeVoiceServer {
    listener: TcpListener,
    /// 音声の UDP。
    pub udp: UdpSocket,
    /// `VOICE_SERVER_UPDATE` の `endpoint` に入れる値 (`ws://127.0.0.1:port`)。
    pub endpoint: String,
}

/// クライアントから届いたもの。
#[derive(Debug)]
#[non_exhaustive]
pub enum ClientMessage {
    /// JSON のメッセージ (op コードと `d`)。
    Json {
        /// op コード。
        op: u8,
        /// 中身。
        d: Value,
    },
    /// DAVE のバイナリのメッセージ。
    Binary(DaveBinaryMessage),
}

/// 偽のサーバーの 1 つの接続。
pub struct FakeVoiceConn {
    ws: WebSocketStream<TcpStream>,
    seq: u16,
    /// IP Discovery で分かったクライアントの UDP のアドレス。
    pub client_udp: Option<SocketAddr>,
}

impl FakeVoiceServer {
    /// 手元のポートで待ち受ける (WebSocket と UDP)。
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

    /// 次の接続を受け付ける。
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

    /// 受け取った音声のパケットを復号する。
    #[must_use]
    pub fn cipher(mode: &EncryptionMode) -> Cipher {
        Cipher::new(mode, &SecretKey::new(KEY)).unwrap()
    }

    /// 次の UDP のパケットを受け取る (IP Discovery のあと、クライアントは音声だけを送る)。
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
    /// JSON のメッセージを送る (`seq` を付けると、その番号を送る)。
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

    /// DAVE のバイナリのメッセージを送る (シーケンス番号は 1 つ進める)。
    pub async fn send_binary(&mut self, message: &DaveBinaryMessage) {
        self.seq = self.seq.wrapping_add(1);
        let bytes = message.encode_from_server(self.seq);
        self.ws.send(WsMessage::Binary(bytes.into())).await.unwrap();
    }

    /// 次のメッセージを受け取る。ハートビートには ACK を返して読み飛ばす。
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

    /// 次の JSON のメッセージを受け取り、op コードを確かめて中身を返す
    /// (DAVE のバイナリのメッセージは読み飛ばす)。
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

    /// 次の JSON のメッセージ (ハートビート以外) を、op コードと一緒に返す。
    pub async fn next_json(&mut self) -> (u8, Value) {
        loop {
            if let ClientMessage::Json { op, d } = self.recv().await {
                return (op, d);
            }
        }
    }

    /// 閉じる。
    pub async fn close(&mut self, code: u16) {
        let frame = CloseFrame {
            code: code.into(),
            reason: "".into(),
        };
        let _ = self.ws.send(WsMessage::Close(Some(frame))).await;
    }

    /// クライアントが閉じるのを待つ (Close を受け取るか、接続が切れるまで)。
    pub async fn wait_closed(&mut self) -> Option<u16> {
        loop {
            match timeout(WAIT, self.ws.next()).await.expect("not closed") {
                None | Some(Err(_)) => return None,
                Some(Ok(WsMessage::Close(frame))) => return frame.map(|f| u16::from(f.code)),
                Some(Ok(_)) => {}
            }
        }
    }

    /// Hello を送り、Identify を受け取る。Identify の中身を返す。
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

    /// Hello から Session Description までの流れ。Identify の中身を返す。
    ///
    /// Ready で UDP の接続先 (偽のサーバーの UDP) を渡し、IP Discovery に答え、
    /// Select Protocol (AES-GCM を選ぶはず) を受け取ってから Session Description を送る。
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
