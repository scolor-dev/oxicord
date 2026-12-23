//! 手元に立てた偽の Gateway サーバーにつないで、接続の流れを確かめる。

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
    /// ETF でやり取りする (`encoding=etf`)。false なら JSON。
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

    /// 受け取ったメッセージを JSON の値にする。ペイロードでなければ None。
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

    /// 次のペイロード。閉じられたら Err(close code)。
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

async fn next(events: &mut Events) -> Event {
    timeout(WAIT, events.recv())
        .await
        .expect("no event")
        .expect("events closed")
}

/// 次のイベントが Disconnected であることを確かめて、中身を返す。
async fn next_disconnected(events: &mut Events) -> Disconnected {
    match next(events).await {
        Event::Disconnected(d) => d,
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

#[tokio::test]
async fn identifies_dispatches_and_sends_commands() {
    let server = FakeGateway::new().await;
    let Gateway {
        handle,
        mut events,
        task,
    } = Gateway::spawn(server.config());
    let (mut conn, path) = server.accept().await;
    assert_eq!(path, "/?v=10&encoding=json");

    // Ready の前に頼んだコマンドは、Ready まで送られない
    let update = UpdateVoiceState {
        guild_id: discord_model::GuildId::new(2),
        channel_id: Some(discord_model::ChannelId::new(9)),
        self_mute: false,
        self_deaf: true,
    };
    handle.update_voice_state(update).await.unwrap();

    let identify = conn.expect_identify().await;
    assert_eq!(identify["d"]["token"], TOKEN);
    assert_eq!(identify["d"]["intents"], 1 | (1 << 9));
    // シャードを指定しない接続は shard を送らない
    assert!(identify["d"].get("shard").is_none(), "{identify}");
    conn.expect_quiet(Duration::from_millis(100)).await;

    conn.send(server.ready(1)).await;
    let Event::Ready(ready) = next(&mut events).await else {
        panic!("expected Ready")
    };
    assert_eq!(ready.user.username, "rikka");
    assert_eq!(ready.application.id, discord_model::ApplicationId::new(3));

    let op4 = conn.recv_op(VOICE_STATE_UPDATE).await;
    assert_eq!(op4["d"]["channel_id"], "9");
    assert_eq!(op4["d"]["self_deaf"], true);

    conn.send(json!({"op":DISPATCH,"t":"MESSAGE_CREATE","s":2,"d":{"content":"やっほ"}}))
        .await;
    let Event::Dispatch(d) = next(&mut events).await else {
        panic!("expected Dispatch")
    };
    assert_eq!((d.name.as_str(), d.seq), ("MESSAGE_CREATE", 2));
    assert_eq!(d.decode::<Value>().unwrap()["content"], "やっほ");

    handle.shutdown();
    assert_eq!(conn.expect_close().await, Some(1000));
    join(task).await.unwrap();
    assert!(events.recv().await.is_none());
}

#[tokio::test]
async fn heartbeats_with_seq_and_measures_latency() {
    let server = FakeGateway::new().await;
    // events を捨てると「受け取り手がいない」として Gateway が止まるので持っておく
    let Gateway {
        handle,
        events: _events,
        task,
    } = Gateway::spawn(server.config());
    let (mut conn, _) = server.accept().await;

    // 定期のハートビートと、求められて送るものを取り違えないよう、間隔は長めにする
    let interval = Duration::from_secs(1);
    conn.hello(interval.as_millis() as u64).await;
    conn.recv_op_without_ack(IDENTIFY).await;
    conn.send(server.ready(7)).await;

    // 決まった間隔のハートビートは、最後の seq を持つ
    let hb = conn.recv_op_without_ack(HEARTBEAT).await;
    assert_eq!(hb["d"], 7);
    assert_eq!(handle.latency(), None);
    tokio::time::sleep(Duration::from_millis(20)).await;
    conn.ack().await;
    timeout(WAIT, async {
        while handle.latency().is_none() {
            tokio::time::sleep(Duration::from_millis(5)).await;
        }
    })
    .await
    .expect("latency was not measured");
    assert!(handle.latency().unwrap() >= Duration::from_millis(20));

    // Discord から求められたら、間隔を待たずにすぐ送る。
    // 次の定期送信 (ほぼ 1 間隔後) より十分前に届けばよい
    conn.send(json!({"op":HEARTBEAT,"d":null})).await;
    let v = timeout(interval / 2, conn.recv_raw())
        .await
        .expect("heartbeat was not sent right away")
        .unwrap();
    assert_eq!(v["op"], HEARTBEAT);

    stop(&handle, task).await;
}

#[tokio::test]
async fn resumes_after_resumable_close() {
    let server = FakeGateway::new().await;
    let Gateway {
        handle,
        mut events,
        task,
    } = Gateway::spawn(server.config());

    let (mut conn, _) = server.accept().await;
    conn.login(&server, 1).await;
    assert!(matches!(next(&mut events).await, Event::Ready(_)));
    conn.dispatch("TYPING_START", 5).await;
    assert!(matches!(next(&mut events).await, Event::Dispatch(_)));

    conn.close(4000).await;
    assert_eq!(
        next_disconnected(&mut events).await,
        Disconnected {
            code: Some(4000),
            resume: true
        }
    );

    // resume_gateway_url に繋ぎ直して Resume する
    let (mut conn, _) = server.accept().await;
    let resume = conn.expect_resume().await;
    assert_eq!(resume["d"]["token"], TOKEN);
    assert_eq!(resume["d"]["session_id"], "sess");
    assert_eq!(resume["d"]["seq"], 5);

    conn.dispatch("TYPING_START", 6).await;
    conn.dispatch("RESUMED", 7).await;
    assert!(matches!(next(&mut events).await, Event::Dispatch(d) if d.seq == 6));
    assert!(matches!(next(&mut events).await, Event::Resumed));

    stop(&handle, task).await;
}

#[tokio::test]
async fn resumes_after_reconnect_request() {
    let server = FakeGateway::new().await;
    let Gateway {
        handle,
        mut events,
        task,
    } = Gateway::spawn(server.config());
    let (mut conn, _) = server.accept().await;
    conn.login(&server, 1).await;
    next(&mut events).await;

    conn.send(json!({"op":RECONNECT,"d":null})).await;
    // Resume できるよう 1000 以外で閉じる
    assert_eq!(conn.expect_close().await, Some(4000));
    assert_eq!(
        next_disconnected(&mut events).await,
        Disconnected {
            code: None,
            resume: true
        }
    );

    let (mut conn, _) = server.accept().await;
    assert_eq!(conn.expect_resume().await["d"]["seq"], 1);

    stop(&handle, task).await;
}

#[tokio::test]
async fn reidentifies_after_invalid_session() {
    let server = FakeGateway::new().await;
    let Gateway {
        handle,
        mut events,
        task,
    } = Gateway::spawn(server.config());
    let (mut conn, _) = server.accept().await;
    conn.login(&server, 1).await;
    next(&mut events).await;

    conn.send(json!({"op":INVALID_SESSION,"d":false})).await;
    assert_eq!(
        next_disconnected(&mut events).await,
        Disconnected {
            code: None,
            resume: false
        }
    );

    // 最初の URL に繋ぎ直して Identify からやり直す
    let (mut conn, _) = server.accept().await;
    conn.expect_identify().await;

    stop(&handle, task).await;
}

#[tokio::test]
async fn reidentifies_after_session_timeout_close() {
    let server = FakeGateway::new().await;
    let Gateway {
        handle,
        mut events,
        task,
    } = Gateway::spawn(server.config());
    let (mut conn, _) = server.accept().await;
    conn.login(&server, 1).await;
    next(&mut events).await;

    conn.close(4009).await;
    assert_eq!(
        next_disconnected(&mut events).await,
        Disconnected {
            code: Some(4009),
            resume: false
        }
    );
    let (mut conn, _) = server.accept().await;
    conn.expect_identify().await;

    stop(&handle, task).await;
}

#[tokio::test]
async fn reconnects_when_heartbeat_is_not_acked() {
    let server = FakeGateway::new().await;
    let Gateway {
        handle,
        mut events,
        task,
    } = Gateway::spawn(server.config());
    let (mut conn, _) = server.accept().await;
    // ACK を返さない。READY を送る前に zombie と判断されないよう、間隔は少し余裕を持たせる
    conn.hello(500).await;
    conn.recv_op_without_ack(IDENTIFY).await;
    conn.send(server.ready(1)).await;
    next(&mut events).await;

    assert_eq!(conn.expect_close().await, Some(4000));
    assert_eq!(
        next_disconnected(&mut events).await,
        Disconnected {
            code: None,
            resume: true
        }
    );

    let (mut conn, _) = server.accept().await;
    conn.expect_resume().await;

    stop(&handle, task).await;
}

#[tokio::test]
async fn stops_on_fatal_close() {
    let server = FakeGateway::new().await;
    let Gateway {
        handle: _handle,
        mut events,
        task,
    } = Gateway::spawn(server.config());
    let (mut conn, _) = server.accept().await;
    conn.expect_identify().await;
    conn.close(4004).await;

    let err = join(task).await.unwrap_err();
    assert_eq!(err.close_code(), 4004);
    assert_eq!(err.reason(), "bye");
    assert!(err.to_string().contains("authentication failed"));
    assert!(!err.to_string().contains(TOKEN));
    // Ready の前に止まったので Disconnected は来ない
    assert!(events.recv().await.is_none());
}

#[tokio::test]
async fn retries_when_connection_fails() {
    // ポートを確保だけして (listen はしない) 繋がらない状態にし、あとからサーバーにする。
    // 一度手放してから bind し直すと、その間に他のテストに取られることがある
    let socket = TcpSocket::new_v4().unwrap();
    socket.bind("127.0.0.1:0".parse().unwrap()).unwrap();
    let addr = socket.local_addr().unwrap();
    let mut config = FakeGateway::new().await.config();
    config.url = format!("ws://{addr}");
    let Gateway {
        handle,
        events: _events,
        task,
    } = Gateway::spawn(config);

    // 何度か失敗させてから受け付け始める
    tokio::time::sleep(Duration::from_millis(100)).await;
    let server = FakeGateway::from_listener(socket.listen(16).unwrap());
    let (mut conn, _) = server.accept().await;
    conn.expect_identify().await;

    stop(&handle, task).await;
}

#[tokio::test]
async fn stops_when_events_are_dropped() {
    let server = FakeGateway::new().await;
    let Gateway {
        handle: _handle,
        events,
        task,
    } = Gateway::spawn(server.config());
    let (mut conn, _) = server.accept().await;
    drop(events);
    conn.login(&server, 1).await;
    assert_eq!(conn.expect_close().await, Some(1000));
    join(task).await.unwrap();
}

#[tokio::test]
async fn stops_when_all_handles_are_dropped() {
    let server = FakeGateway::new().await;
    let Gateway {
        handle,
        mut events,
        task,
    } = Gateway::spawn(server.config());
    let (mut conn, _) = server.accept().await;
    conn.login(&server, 1).await;
    next(&mut events).await;

    drop(handle);
    assert_eq!(conn.expect_close().await, Some(1000));
    join(task).await.unwrap();
}

#[tokio::test]
async fn gives_up_on_stalled_handshake() {
    let server = FakeGateway::new().await;
    let mut config = server.config();
    config.timings.connect_timeout = Duration::from_millis(200);
    let Gateway {
        handle,
        events: _events,
        task,
    } = Gateway::spawn(config);

    // TCP はつながるが、WebSocket のハンドシェイクに答えない
    let _stalled = server.accept_tcp().await;
    // 見切りをつけて繋ぎ直してくる
    let (mut conn, _) = server.accept().await;
    conn.expect_identify().await;

    stop(&handle, task).await;
}

#[tokio::test]
async fn gives_up_on_stalled_send() {
    let server = FakeGateway::new().await;
    let mut config = server.config();
    config.timings.send_timeout = Duration::from_millis(200);
    let Gateway {
        handle,
        mut events,
        task,
    } = Gateway::spawn(config);
    let (mut stalled, _) = server.accept().await;
    stalled.login(&server, 1).await;
    next(&mut events).await;

    // サーバーが受け取らなくなったところへ大きなコマンドを送り続け、送信を詰まらせる
    let sender = handle.clone();
    let flood = tokio::spawn(async move {
        let request = RequestGuildMembers {
            guild_id: discord_model::GuildId::new(2),
            query: Some("x".repeat(1 << 20)),
            limit: 0,
            presences: None,
            user_ids: None,
            nonce: None,
        };
        for _ in 0..64 {
            if sender.request_guild_members(request.clone()).await.is_err() {
                break;
            }
        }
    });

    // 詰まった接続を捨てて Resume しに来る (stalled は閉じずに持ったまま)
    assert_eq!(
        next_disconnected(&mut events).await,
        Disconnected {
            code: None,
            resume: true
        }
    );
    let (mut conn, _) = server.accept().await;
    conn.expect_resume().await;

    stop(&handle, task).await;
    flood.abort();
    drop(stalled);
}

#[tokio::test]
async fn backs_off_when_closed_right_after_ready() {
    let server = FakeGateway::new().await;
    let mut config = server.config();
    config.timings.backoff_unit = Duration::from_secs(10);
    config.timings.backoff_max = Duration::from_secs(10);
    let Gateway {
        handle,
        mut events,
        task,
    } = Gateway::spawn(config);
    let (mut conn, _) = server.accept().await;
    conn.login(&server, 1).await;
    next(&mut events).await;

    // Ready の直後に切られた (4008 など) ので、すぐには繋ぎ直さない
    conn.close(4008).await;
    assert_eq!(
        next_disconnected(&mut events).await,
        Disconnected {
            code: Some(4008),
            resume: true
        }
    );
    server
        .expect_no_connection(Duration::from_millis(300))
        .await;

    // 待っている間の終了指示もすぐ届く
    stop(&handle, task).await;
}

#[tokio::test]
async fn resets_backoff_after_stable_connection() {
    let server = FakeGateway::new().await;
    let mut config = server.config();
    config.timings.backoff_unit = Duration::from_secs(10);
    config.timings.backoff_max = Duration::from_secs(10);
    config.timings.stable_after = Duration::from_millis(50);
    let Gateway {
        handle,
        mut events,
        task,
    } = Gateway::spawn(config);
    let (mut conn, _) = server.accept().await;
    conn.login(&server, 1).await;
    next(&mut events).await;

    tokio::time::sleep(Duration::from_millis(100)).await;
    conn.close(4000).await;
    // しばらく続いた接続だったので、待たずに繋ぎ直す (待てば 10 秒かかる)
    let (mut conn, _) = server.accept().await;
    conn.expect_resume().await;

    stop(&handle, task).await;
}

#[tokio::test]
async fn paces_identify_after_invalid_session() {
    let server = FakeGateway::new().await;
    let mut config = server.config();
    let interval = Duration::from_secs(1);
    config.timings.identify_interval = interval;
    let Gateway {
        handle,
        events: _events,
        task,
    } = Gateway::spawn(config);
    let (mut conn, _) = server.accept().await;
    conn.expect_identify().await;
    let first = Instant::now();

    // Identify が通らなかった (Ready の前の op 9)
    conn.send(json!({"op":INVALID_SESSION,"d":false})).await;
    let (mut conn, _) = server.accept().await;
    conn.expect_identify().await;
    // 前の Identify から間隔を空けている。受信側で測るので、最初の Identify が
    // 届くのが遅れた分だけ短く見える。負荷が高くても外れないよう余裕を大きく取る
    assert!(first.elapsed() >= interval * 7 / 10);

    stop(&handle, task).await;
}

#[tokio::test]
async fn ignores_unreadable_payload() {
    let server = FakeGateway::new().await;
    let Gateway {
        handle,
        mut events,
        task,
    } = Gateway::spawn(server.config());
    let (mut conn, _) = server.accept().await;
    conn.login(&server, 1).await;
    next(&mut events).await;

    conn.ws.send(WsMessage::text("{not json")).await.unwrap();
    conn.dispatch("TYPING_START", 2).await;
    // 接続は切れず、次のイベントがそのまま届く
    assert!(matches!(next(&mut events).await, Event::Dispatch(d) if d.seq == 2));
    conn.expect_quiet(Duration::from_millis(100)).await;

    handle.shutdown();
    assert_eq!(conn.expect_close().await, Some(1000));
    join(task).await.unwrap();
}

/// 圧縮するときの Discord の役。1 つの接続で 1 つの圧縮の状態を使い続ける。
#[cfg(any(feature = "zlib-stream", feature = "zstd-stream"))]
enum Packer {
    #[cfg(feature = "zlib-stream")]
    Zlib(crate::compression::testing::ZlibCompressor),
    #[cfg(feature = "zstd-stream")]
    Zstd(crate::compression::testing::ZstdCompressor),
}

#[cfg(any(feature = "zlib-stream", feature = "zstd-stream"))]
impl Packer {
    /// 新しい接続のための、まっさらな圧縮の状態。
    fn new(compression: Compression) -> Self {
        match compression {
            #[cfg(feature = "zlib-stream")]
            Compression::ZlibStream => {
                Packer::Zlib(crate::compression::testing::ZlibCompressor::new())
            }
            #[cfg(feature = "zstd-stream")]
            Compression::ZstdStream => {
                Packer::Zstd(crate::compression::testing::ZstdCompressor::new())
            }
            Compression::None => unreachable!("no compression"),
        }
    }

    fn pack(&mut self, bytes: &[u8]) -> Vec<u8> {
        match self {
            #[cfg(feature = "zlib-stream")]
            Packer::Zlib(c) => c.compress(bytes),
            #[cfg(feature = "zstd-stream")]
            Packer::Zstd(c) => c.compress(bytes),
        }
    }
}

#[cfg(any(feature = "zlib-stream", feature = "zstd-stream"))]
impl Conn {
    /// 圧縮して 1 つの binary メッセージで送る。
    async fn send_packed(&mut self, packer: &mut Packer, v: Value) {
        let data = packer.pack(&self.encode(&v));
        self.ws.send(WsMessage::binary(data)).await.unwrap();
    }
}

/// 圧縮した接続で、Hello から Dispatch まで受け取り、繋ぎ直すと新しい状態で読む。
/// ETF のときは、Discord の役も ETF で送り、こちらから届くものも ETF で読む。
#[cfg(any(feature = "zlib-stream", feature = "zstd-stream"))]
async fn receives_compressed_payloads(compression: Compression, query: &str, encoding: Encoding) {
    let etf = encoding != Encoding::Json;
    let server = FakeGateway::new().await;
    let Gateway {
        handle,
        mut events,
        task,
    } = Gateway::spawn(server.config().compression(compression).encoding(encoding));
    let (mut conn, path) = server.accept().await;
    conn.etf = etf;
    let encoding_query = if etf { "etf" } else { "json" };
    assert_eq!(
        path,
        format!("/?v=10&encoding={encoding_query}&compress={query}")
    );

    let mut packer = Packer::new(compression);
    conn.send_packed(
        &mut packer,
        json!({"op":HELLO,"d":{"heartbeat_interval":LONG_INTERVAL_MS}}),
    )
    .await;
    // こちらから送るものは圧縮しない
    let identify = conn.recv_op(IDENTIFY).await;
    assert_eq!(identify["d"]["token"], TOKEN);
    assert!(identify["d"].get("compress").is_none());

    conn.send_packed(&mut packer, server.ready(1)).await;
    assert!(matches!(next(&mut events).await, Event::Ready(_)));
    for seq in 2..5 {
        conn.send_packed(
            &mut packer,
            json!({"op":DISPATCH,"t":"MESSAGE_CREATE","s":seq,"d":{"content":"やっほ やっほ やっほ"}}),
        )
        .await;
        let Event::Dispatch(d) = next(&mut events).await else {
            panic!("expected Dispatch")
        };
        assert_eq!(d.seq, seq);
        assert_eq!(
            d.decode::<Value>().unwrap()["content"],
            "やっほ やっほ やっほ"
        );
    }

    conn.send_packed(&mut packer, json!({"op":RECONNECT,"d":null}))
        .await;
    assert_eq!(conn.expect_close().await, Some(4000));
    next_disconnected(&mut events).await;

    // 新しい接続は、新しい圧縮の状態で始まる。読めるなら、展開の状態も作り直している
    let (mut conn, path) = server.accept().await;
    conn.etf = etf;
    assert!(
        path.ends_with(&format!("encoding={encoding_query}&compress={query}")),
        "{path}"
    );
    let mut packer = Packer::new(compression);
    conn.send_packed(
        &mut packer,
        json!({"op":HELLO,"d":{"heartbeat_interval":LONG_INTERVAL_MS}}),
    )
    .await;
    let resume = conn.recv_op(RESUME).await;
    assert_eq!(resume["d"]["seq"], 4);
    assert_eq!(resume["d"]["session_id"], "sess");
    assert_eq!(resume["d"]["token"], TOKEN);
    conn.send_packed(
        &mut packer,
        json!({"op":DISPATCH,"t":"RESUMED","s":5,"d":{}}),
    )
    .await;
    assert!(matches!(next(&mut events).await, Event::Resumed));

    stop(&handle, task).await;
}

#[cfg(feature = "zlib-stream")]
#[tokio::test]
async fn receives_zlib_stream_payloads() {
    receives_compressed_payloads(Compression::ZlibStream, "zlib-stream", Encoding::Json).await;
}

#[cfg(feature = "zstd-stream")]
#[tokio::test]
async fn receives_zstd_stream_payloads() {
    receives_compressed_payloads(Compression::ZstdStream, "zstd-stream", Encoding::Json).await;
}

#[cfg(all(feature = "etf", feature = "zlib-stream"))]
#[tokio::test]
async fn receives_etf_over_zlib_stream() {
    receives_compressed_payloads(Compression::ZlibStream, "zlib-stream", Encoding::Etf).await;
}

#[cfg(all(feature = "etf", feature = "zstd-stream"))]
#[tokio::test]
async fn receives_etf_over_zstd_stream() {
    receives_compressed_payloads(Compression::ZstdStream, "zstd-stream", Encoding::Etf).await;
}

#[cfg(feature = "zlib-stream")]
#[tokio::test]
async fn zlib_stream_payload_split_across_messages() {
    let server = FakeGateway::new().await;
    let Gateway {
        handle,
        mut events,
        task,
    } = Gateway::spawn(server.config().compression(Compression::ZlibStream));
    let (mut conn, _) = server.accept().await;
    let mut packer = Packer::new(Compression::ZlibStream);
    conn.send_packed(
        &mut packer,
        json!({"op":HELLO,"d":{"heartbeat_interval":LONG_INTERVAL_MS}}),
    )
    .await;
    conn.recv_op(IDENTIFY).await;

    // 1 つのペイロードを 3 つの binary メッセージに分けて送る。末尾の印が来るまでためる
    let data = packer.pack(&conn.encode(&server.ready(1)));
    for part in data.chunks(data.len().div_ceil(3)) {
        conn.ws
            .send(WsMessage::binary(part.to_vec()))
            .await
            .unwrap();
    }
    assert!(matches!(next(&mut events).await, Event::Ready(_)));

    stop(&handle, task).await;
}

#[cfg(feature = "zlib-stream")]
#[tokio::test]
async fn reconnects_on_corrupt_compressed_data() {
    let server = FakeGateway::new().await;
    let Gateway {
        handle,
        mut events,
        task,
    } = Gateway::spawn(server.config().compression(Compression::ZlibStream));
    let (mut conn, _) = server.accept().await;
    let mut packer = Packer::new(Compression::ZlibStream);
    conn.send_packed(
        &mut packer,
        json!({"op":HELLO,"d":{"heartbeat_interval":LONG_INTERVAL_MS}}),
    )
    .await;
    conn.recv_op(IDENTIFY).await;
    conn.send_packed(&mut packer, server.ready(1)).await;
    assert!(matches!(next(&mut events).await, Event::Ready(_)));

    // 展開できないデータ。状態が壊れるので、接続を捨てて Resume で繋ぎ直す
    conn.ws
        .send(WsMessage::binary(vec![0xFF, 0xFF, 0x00, 0x00, 0xFF, 0xFF]))
        .await
        .unwrap();
    assert_eq!(
        next_disconnected(&mut events).await,
        Disconnected {
            code: None,
            resume: true
        }
    );

    let (mut conn, _) = server.accept().await;
    let mut packer = Packer::new(Compression::ZlibStream);
    conn.send_packed(
        &mut packer,
        json!({"op":HELLO,"d":{"heartbeat_interval":LONG_INTERVAL_MS}}),
    )
    .await;
    assert_eq!(conn.recv_op(RESUME).await["d"]["seq"], 1);

    stop(&handle, task).await;
}

// ---- ETF ----

/// 本物らしい snowflake (2^53 を超える)。
#[cfg(feature = "etf")]
const SNOWFLAKE: u64 = 1_100_000_000_000_000_001;

/// ETF の READY。ID は 64 ビットの整数で送る (17 桁以上の数字の文字列は整数になる)。
#[cfg(feature = "etf")]
fn etf_ready(server: &FakeGateway, seq: u64) -> Value {
    json!({"op":DISPATCH,"t":"READY","s":seq,"d":{
        "v":10,
        "user":{"id":SNOWFLAKE.to_string(),"username":"rikka","global_name":null,"bot":true},
        "guilds":[{"id":(SNOWFLAKE + 1).to_string(),"unavailable":true}],
        "session_id":"sess",
        "resume_gateway_url": server.url,
        "application":{"id":(SNOWFLAKE + 2).to_string(),"flags":0}
    }})
}

#[cfg(feature = "etf")]
#[tokio::test]
async fn etf_identifies_dispatches_and_resumes() {
    let server = FakeGateway::new().await;
    let Gateway {
        handle,
        mut events,
        task,
    } = Gateway::spawn(server.config().encoding(Encoding::Etf));
    let (mut conn, path) = server.accept().await;
    assert_eq!(path, "/?v=10&encoding=etf");
    conn.etf = true;

    // Identify も ETF で届く (Conn が binary を ETF として読み、text なら落ちる)
    let identify = conn.expect_identify().await;
    assert_eq!(identify["op"], IDENTIFY);
    assert_eq!(identify["d"]["token"], TOKEN);
    assert_eq!(identify["d"]["intents"], 1 | (1 << 9));
    assert_eq!(identify["d"]["properties"]["browser"], "rikka");
    // ペイロードの圧縮は頼まない
    assert!(identify["d"].get("compress").is_none(), "{identify}");
    assert!(identify["d"].get("shard").is_none(), "{identify}");

    conn.send(etf_ready(&server, 1)).await;
    let Event::Ready(ready) = next(&mut events).await else {
        panic!("expected Ready")
    };
    assert_eq!(ready.user.id, discord_model::UserId::new(SNOWFLAKE));
    assert_eq!(
        ready.application.id,
        discord_model::ApplicationId::new(SNOWFLAKE + 2)
    );

    // コマンドも ETF で送る。ID は文字列 (binary) で、null は nil
    let update = UpdateVoiceState {
        guild_id: discord_model::GuildId::new(SNOWFLAKE + 1),
        channel_id: None,
        self_mute: false,
        self_deaf: true,
    };
    handle.update_voice_state(update).await.unwrap();
    let op4 = conn.recv_op(VOICE_STATE_UPDATE).await;
    assert_eq!(op4["d"]["guild_id"], (SNOWFLAKE + 1).to_string());
    assert_eq!(op4["d"]["channel_id"], Value::Null);
    assert_eq!(op4["d"]["self_deaf"], true);

    // Discord から求められたハートビートも ETF で、seq は整数
    conn.send(json!({"op":HEARTBEAT,"d":null})).await;
    assert_eq!(conn.recv_op_without_ack(HEARTBEAT).await["d"], 1);
    conn.ack().await;

    // Dispatch は JSON に直して渡す。snowflake は JSON と同じく文字列になり、型にもできる
    conn.send(json!({"op":DISPATCH,"t":"TYPING_START","s":2,"d":{
        "channel_id":(SNOWFLAKE + 3).to_string(),
        "user_id":SNOWFLAKE.to_string(),
        "timestamp":1_700_000_000,
        "member":null
    }}))
    .await;
    let Event::Dispatch(d) = next(&mut events).await else {
        panic!("expected Dispatch")
    };
    assert_eq!((d.name.as_str(), d.seq), ("TYPING_START", 2));
    assert!(
        d.raw().contains(&format!(r#""user_id":"{SNOWFLAKE}""#)),
        "{}",
        d.raw()
    );
    let discord_model::DispatchEvent::TypingStart(typing) = d.event().unwrap() else {
        panic!("not typing start")
    };
    assert_eq!(typing.user_id, discord_model::UserId::new(SNOWFLAKE));
    assert_eq!(
        typing.channel_id,
        discord_model::ChannelId::new(SNOWFLAKE + 3)
    );

    // 繋ぎ直しても ETF のまま Resume する
    conn.send(json!({"op":RECONNECT,"d":null})).await;
    assert_eq!(conn.expect_close().await, Some(4000));
    next_disconnected(&mut events).await;
    let (mut conn, path) = server.accept().await;
    assert_eq!(path, "/?v=10&encoding=etf");
    conn.etf = true;
    let resume = conn.expect_resume().await;
    assert_eq!(resume["d"]["token"], TOKEN);
    assert_eq!(resume["d"]["session_id"], "sess");
    assert_eq!(resume["d"]["seq"], 2);
    conn.send(json!({"op":DISPATCH,"t":"RESUMED","s":3,"d":null}))
        .await;
    assert!(matches!(next(&mut events).await, Event::Resumed));

    handle.shutdown();
    assert_eq!(conn.expect_close().await, Some(1000));
    join(task).await.unwrap();
}

/// 読めない ETF は、読めない JSON と同じく捨てて接続を保つ (繋ぎ直すと、Resume で同じものが
/// また届いて繰り返すため)。
#[cfg(feature = "etf")]
#[tokio::test]
async fn etf_ignores_unreadable_payload() {
    let server = FakeGateway::new().await;
    let Gateway {
        handle,
        mut events,
        task,
    } = Gateway::spawn(server.config().encoding(Encoding::Etf));
    let (mut conn, _) = server.accept().await;
    conn.etf = true;
    conn.expect_identify().await;
    conn.send(etf_ready(&server, 1)).await;
    next(&mut events).await;

    for garbage in [
        vec![],
        vec![131],
        vec![130, 106],
        vec![131, 116, 0xFF, 0xFF, 0xFF, 0xFF],
        vec![131, 109, 0, 0, 0, 1, 0xFF],
    ] {
        conn.ws.send(WsMessage::binary(garbage)).await.unwrap();
    }
    conn.dispatch("TYPING_START", 2).await;
    assert!(matches!(next(&mut events).await, Event::Dispatch(d) if d.seq == 2));
    conn.expect_quiet(Duration::from_millis(100)).await;

    stop(&handle, task).await;
}

/// Hello を読めなければ、その接続は捨てて繋ぎ直す。
#[cfg(feature = "etf")]
#[tokio::test]
async fn etf_reconnects_when_hello_is_unreadable() {
    let server = FakeGateway::new().await;
    let Gateway { handle, task, .. } = Gateway::spawn(server.config().encoding(Encoding::Etf));
    let (mut conn, _) = server.accept().await;
    conn.ws
        .send(WsMessage::binary(vec![131, 0xEE]))
        .await
        .unwrap();
    // 繋ぎ直してきた接続では、ふつうに Identify まで進む
    let (mut conn2, _) = server.accept().await;
    conn2.etf = true;
    conn2.expect_identify().await;
    drop(conn);

    stop(&handle, task).await;
}

#[cfg(feature = "etf")]
#[tokio::test]
async fn shards_use_etf() {
    let server = FakeGateway::new().await;
    let ShardGroup {
        handle,
        mut events,
        task,
    } = ShardGroup::spawn(server.config().encoding(Encoding::Etf), Sharding::new(2)).unwrap();

    let mut conns = Vec::new();
    for _ in 0..2 {
        let (mut conn, path) = server.accept().await;
        assert_eq!(path, "/?v=10&encoding=etf");
        conn.etf = true;
        conns.push(conn);
    }
    let mut shards = Vec::new();
    for mut conn in conns {
        let identify = conn.expect_identify().await;
        shards.push((conn, identify));
    }
    shards.sort_by_key(|(_, identify)| identify["d"]["shard"][0].as_u64());
    for (i, (_, identify)) in shards.iter().enumerate() {
        // shard は ETF の list で届き、[番号, 数] に読める
        assert_eq!(identify["d"]["shard"], json!([i, 2]));
    }
    let [(conn0, _), (conn1, _)] = &mut shards[..] else {
        unreachable!()
    };

    conn1.send(etf_ready(&server, 1)).await;
    let e = next_shard(&mut events).await;
    assert!(matches!((e.shard, e.event), (1, Event::Ready(_))));
    conn0.send(etf_ready(&server, 1)).await;
    let e = next_shard(&mut events).await;
    assert!(matches!((e.shard, e.event), (0, Event::Ready(_))));

    conn1.dispatch("TYPING_START", 2).await;
    let e = next_shard(&mut events).await;
    assert!(matches!((e.shard, e.event), (1, Event::Dispatch(d)) if d.seq == 2));

    // サーバーに向けたコマンドは、そのサーバーのシャードに ETF で届く
    let update = UpdateVoiceState {
        guild_id: guild(1),
        channel_id: Some(discord_model::ChannelId::new(SNOWFLAKE)),
        self_mute: true,
        self_deaf: false,
    };
    handle.update_voice_state(update).await.unwrap();
    let op4 = conn1.recv_op(VOICE_STATE_UPDATE).await;
    assert_eq!(op4["d"]["guild_id"], guild(1).to_string());
    assert_eq!(op4["d"]["channel_id"], SNOWFLAKE.to_string());

    stop_group(&handle, task).await;
}

// ---- シャード ----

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

#[tokio::test]
async fn shards_identify_merge_events_and_route_commands() {
    let server = FakeGateway::new().await;
    let ShardGroup {
        handle,
        mut events,
        task,
    } = ShardGroup::spawn(server.config(), Sharding::new(2)).unwrap();
    assert_eq!(handle.total(), 2);
    assert_eq!(handle.ids(), 0..2);

    // それぞれのシャードが自分の番号で Identify する
    let mut shards = accept_shards(&server, 2).await;
    for (i, (_, identify)) in shards.iter().enumerate() {
        assert_eq!(identify["d"]["shard"], json!([i, 2]));
        assert_eq!(identify["d"]["token"], TOKEN);
    }
    let [(conn0, _), (conn1, _)] = &mut shards[..] else {
        unreachable!()
    };

    // イベントは 1 つの受け口に、届いたシャードの番号付きでまとまる
    conn1.send(server.ready(1)).await;
    let e = next_shard(&mut events).await;
    assert!(matches!((e.shard, e.event), (1, Event::Ready(_))));
    conn0.send(server.ready(1)).await;
    let e = next_shard(&mut events).await;
    assert!(matches!((e.shard, e.event), (0, Event::Ready(_))));
    conn1.dispatch("TYPING_START", 2).await;
    let e = next_shard(&mut events).await;
    assert!(matches!((e.shard, e.event), (1, Event::Dispatch(d)) if d.seq == 2));
    conn0.dispatch("MESSAGE_CREATE", 2).await;
    let e = next_shard(&mut events).await;
    assert!(matches!((e.shard, e.event), (0, Event::Dispatch(d)) if d.name == "MESSAGE_CREATE"));

    // サーバーに向けたコマンドは、そのサーバーのシャードにだけ届く
    let update = |guild_id| UpdateVoiceState {
        guild_id,
        channel_id: None,
        self_mute: false,
        self_deaf: false,
    };
    handle.update_voice_state(update(guild(3))).await.unwrap();
    let op4 = conn1.recv_op(VOICE_STATE_UPDATE).await;
    assert_eq!(op4["d"]["guild_id"], guild(3).to_string());
    handle.update_voice_state(update(guild(4))).await.unwrap();
    let op4 = conn0.recv_op(VOICE_STATE_UPDATE).await;
    assert_eq!(op4["d"]["guild_id"], guild(4).to_string());
    handle
        .request_guild_members(RequestGuildMembers {
            guild_id: guild(1),
            query: Some(String::new()),
            limit: 0,
            presences: None,
            user_ids: None,
            nonce: None,
        })
        .await
        .unwrap();
    assert_eq!(
        conn1.recv_op(8).await["d"]["guild_id"],
        guild(1).to_string()
    );
    // 複数のサーバーにまたがるものは、シャードごとに分けて送る
    handle
        .send(Command::RequestSoundboardSounds(RequestSoundboardSounds {
            guild_ids: vec![guild(1), guild(2), guild(3)],
        }))
        .await
        .unwrap();
    assert_eq!(
        conn1.recv_op(31).await["d"]["guild_ids"],
        json!([guild(1).to_string(), guild(3).to_string()])
    );
    assert_eq!(
        conn0.recv_op(31).await["d"]["guild_ids"],
        json!([guild(2).to_string()])
    );
    // プレゼンスはすべてのシャードへ
    handle
        .update_presence(UpdatePresence::status(Status::Idle))
        .await
        .unwrap();
    assert_eq!(conn0.recv_op(3).await["d"]["status"], "idle");
    assert_eq!(conn1.recv_op(3).await["d"]["status"], "idle");
    // 余計なものはどちらにも届いていない
    conn0.expect_quiet(Duration::from_millis(100)).await;
    conn1.expect_quiet(Duration::from_millis(100)).await;

    // シャードの選び方
    assert_eq!(handle.shard_for(None), 0);
    assert_eq!(handle.shard_for(guild(5)), 1);
    assert!(handle.for_guild(guild(5)).is_some());
    assert_eq!(handle.iter().map(|(id, _)| id).collect::<Vec<_>>(), [0, 1]);

    handle.shutdown();
    assert_eq!(conn0.expect_close().await, Some(1000));
    assert_eq!(conn1.expect_close().await, Some(1000));
    join(task).await.unwrap();
    assert!(events.recv().await.is_none());
}

#[tokio::test]
async fn one_shard_reconnects_without_affecting_the_other() {
    let server = FakeGateway::new().await;
    let ShardGroup {
        handle,
        mut events,
        task,
    } = ShardGroup::spawn(server.config(), Sharding::new(2)).unwrap();
    let mut shards = accept_shards(&server, 2).await;
    let [(conn0, _), (conn1, _)] = &mut shards[..] else {
        unreachable!()
    };
    conn0.send(server.ready(1)).await;
    next_shard(&mut events).await;
    conn1.send(server.ready(1)).await;
    next_shard(&mut events).await;

    // シャード 0 だけが切れる
    conn0.close(4000).await;
    let e = next_shard(&mut events).await;
    assert_eq!(e.shard, 0);
    assert!(matches!(
        e.event,
        Event::Disconnected(Disconnected {
            code: Some(4000),
            resume: true
        })
    ));

    // その間もシャード 1 は動いている
    conn1.dispatch("TYPING_START", 2).await;
    let e = next_shard(&mut events).await;
    assert!(matches!((e.shard, e.event), (1, Event::Dispatch(d)) if d.seq == 2));

    // シャード 0 は自分のセッションで Resume する
    let (mut conn0, _) = server.accept().await;
    let resume = conn0.expect_resume().await;
    assert_eq!(resume["d"]["seq"], 1);
    conn0.dispatch("RESUMED", 2).await;
    let e = next_shard(&mut events).await;
    assert!(matches!((e.shard, e.event), (0, Event::Resumed)));

    // シャード 1 は切れていない (Identify も Resume も送っていない)
    conn1.expect_quiet(Duration::from_millis(100)).await;

    // 1 つのシャードだけを止めることもできる
    handle.shard(0).unwrap().shutdown();
    assert_eq!(conn0.expect_close().await, Some(1000));
    conn1.dispatch("TYPING_START", 3).await;
    let e = next_shard(&mut events).await;
    assert!(matches!((e.shard, e.event), (1, Event::Dispatch(d)) if d.seq == 3));

    handle.shutdown();
    assert_eq!(conn1.expect_close().await, Some(1000));
    join(task).await.unwrap();
}

#[tokio::test]
async fn fatal_close_on_one_shard_stops_all_shards() {
    let server = FakeGateway::new().await;
    let ShardGroup {
        handle: _handle,
        events: _events,
        task,
    } = ShardGroup::spawn(server.config(), Sharding::new(2)).unwrap();
    let mut shards = accept_shards(&server, 2).await;
    let [(conn0, _), (conn1, _)] = &mut shards[..] else {
        unreachable!()
    };
    conn0.send(server.ready(1)).await;
    conn1.send(server.ready(1)).await;

    conn1.close(4004).await;
    // ほかのシャードも正常に閉じる
    assert_eq!(conn0.expect_close().await, Some(1000));
    let err = join(task).await.unwrap_err();
    assert_eq!(err.close_code(), 4004);
    assert_eq!(err.shard(), Some(1));
    assert!(err.to_string().starts_with("shard 1: "), "{err}");
}

/// 鍵 (`shard_id % max_concurrency`) の違うシャードは、間隔を待たずに Identify する。
#[tokio::test]
async fn shards_in_different_buckets_identify_together() {
    let server = FakeGateway::new().await;
    let mut config = server.config();
    // 待てばテストの待ち時間 (WAIT) を超える
    config.timings.identify_interval = Duration::from_secs(10);
    let ShardGroup {
        handle,
        events: _events,
        task,
    } = ShardGroup::spawn(config, Sharding::new(2).max_concurrency(2)).unwrap();
    let shards = accept_shards(&server, 2).await;
    assert_eq!(shards[0].1["d"]["shard"], json!([0, 2]));
    assert_eq!(shards[1].1["d"]["shard"], json!([1, 2]));
    stop_group(&handle, task).await;
}

/// 同じ鍵のシャードは間隔を空けて Identify する。待つ間もハートビートは送り、
/// ほかのシャードの Resume は待たせない。
#[tokio::test]
async fn same_bucket_waits_to_identify_but_resume_does_not() {
    let server = FakeGateway::new().await;
    let mut config = server.config();
    config.timings.identify_interval = Duration::from_secs(10);
    let ShardGroup {
        handle,
        mut events,
        task,
    } = ShardGroup::spawn(config, Sharding::new(2).max_concurrency(1)).unwrap();
    let (mut first, _) = server.accept().await;
    let (mut second, _) = server.accept().await;

    // 先に Hello を受け取った方が、すぐに Identify する
    first.hello(LONG_INTERVAL_MS).await;
    let identify = first.recv_op(IDENTIFY).await;
    let first_shard = identify["d"]["shard"][0].as_u64().unwrap();
    first.send(server.ready(1)).await;
    assert!(matches!(
        next_shard(&mut events).await.event,
        Event::Ready(_)
    ));

    // もう一方は 10 秒待つ。その間もハートビートは送ってくる
    second.hello(100).await;
    let deadline = Instant::now() + Duration::from_millis(400);
    let mut heartbeats = 0;
    while let Ok(v) = tokio::time::timeout_at(deadline, second.recv_raw()).await {
        let v = v.expect("closed unexpectedly");
        assert_eq!(v["op"], HEARTBEAT, "identified without waiting: {v}");
        heartbeats += 1;
        second.ack().await;
    }
    assert!(heartbeats >= 1);

    // Resume は Identify の制限を受けない
    first.close(4000).await;
    let (mut first, _) = server.accept().await;
    let resume = first.expect_resume().await;
    assert_eq!(resume["d"]["seq"], 1);
    let e = next_shard(&mut events).await;
    assert_eq!(u64::from(e.shard), first_shard);
    assert!(matches!(e.event, Event::Disconnected(_)));

    stop_group(&handle, task).await;
}

#[tokio::test]
async fn runs_only_some_of_the_shards() {
    let server = FakeGateway::new().await;
    let ShardGroup {
        handle,
        events: _events,
        task,
    } = ShardGroup::spawn(server.config(), Sharding::new(4).ids(2..4)).unwrap();
    assert_eq!(handle.ids(), 2..4);
    assert!(handle.shard(1).is_none());
    assert!(handle.shard(2).is_some());
    let shards = accept_shards(&server, 2).await;
    assert_eq!(shards[0].1["d"]["shard"], json!([2, 4]));
    assert_eq!(shards[1].1["d"]["shard"], json!([3, 4]));

    // 動かしていないシャードのサーバーには送れない
    let err = handle
        .update_voice_state(UpdateVoiceState {
            guild_id: guild(1),
            channel_id: None,
            self_mute: false,
            self_deaf: false,
        })
        .await
        .unwrap_err();
    assert_eq!(err, HandleError::ShardNotRunning(1));
    let err = handle
        .send(Command::RequestSoundboardSounds(RequestSoundboardSounds {
            guild_ids: vec![guild(2), guild(5)],
        }))
        .await
        .unwrap_err();
    assert_eq!(err, HandleError::ShardNotRunning(1));
    assert!(handle.for_guild(guild(4)).is_none());

    stop_group(&handle, task).await;
}

#[tokio::test]
async fn rejects_invalid_sharding() {
    let config = GatewayConfig::new(TOKEN, Intents::GUILDS);
    for (sharding, expected) in [
        (Sharding::new(0), ShardError::NoShards),
        (
            Sharding::new(2).max_concurrency(0),
            ShardError::NoConcurrency,
        ),
        (Sharding::new(2).ids(2..2), ShardError::EmptyRange),
        (
            Sharding::new(2).ids(0..3),
            ShardError::OutOfRange { id: 2, total: 2 },
        ),
    ] {
        let err = ShardGroup::spawn(config.clone(), sharding).err().unwrap();
        assert_eq!(err, expected);
    }
}

/// シャードを 1 つだけにしたときは、shard を送らない (1 つの接続と同じ)。
#[tokio::test]
async fn single_shard_group_omits_shard() {
    let server = FakeGateway::new().await;
    let ShardGroup {
        handle,
        events: _events,
        task,
    } = ShardGroup::spawn(server.config(), Sharding::new(1)).unwrap();
    let shards = accept_shards(&server, 1).await;
    assert!(shards[0].1["d"].get("shard").is_none(), "{}", shards[0].1);
    stop_group(&handle, task).await;
}

async fn stop_group(handle: &ShardGroupHandle, task: JoinHandle<Result<(), Error>>) {
    handle.shutdown();
    join(task).await.unwrap();
}
