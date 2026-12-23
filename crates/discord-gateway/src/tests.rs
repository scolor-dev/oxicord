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
        (Conn { ws }, path)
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
}

impl Conn {
    async fn send(&mut self, v: Value) {
        self.ws.send(WsMessage::text(v.to_string())).await.unwrap();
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
            match message {
                WsMessage::Text(text) => return Ok(serde_json::from_str(&text).unwrap()),
                WsMessage::Close(frame) => return Err(frame.map(|f| u16::from(f.code))),
                _ => {}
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
                Ok(Some(Ok(WsMessage::Text(text)))) => {
                    let v: Value = serde_json::from_str(&text).unwrap();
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

    fn pack(&mut self, v: &Value) -> Vec<u8> {
        let bytes = v.to_string().into_bytes();
        match self {
            #[cfg(feature = "zlib-stream")]
            Packer::Zlib(c) => c.compress(&bytes),
            #[cfg(feature = "zstd-stream")]
            Packer::Zstd(c) => c.compress(&bytes),
        }
    }
}

#[cfg(any(feature = "zlib-stream", feature = "zstd-stream"))]
impl Conn {
    /// 圧縮して 1 つの binary メッセージで送る。
    async fn send_packed(&mut self, packer: &mut Packer, v: Value) {
        let data = packer.pack(&v);
        self.ws.send(WsMessage::binary(data)).await.unwrap();
    }
}

/// 圧縮した接続で、Hello から Dispatch まで受け取り、繋ぎ直すと新しい状態で読む。
#[cfg(any(feature = "zlib-stream", feature = "zstd-stream"))]
async fn receives_compressed_payloads(compression: Compression, query: &str) {
    let server = FakeGateway::new().await;
    let Gateway {
        handle,
        mut events,
        task,
    } = Gateway::spawn(server.config().compression(compression));
    let (mut conn, path) = server.accept().await;
    assert_eq!(path, format!("/?v=10&encoding=json&compress={query}"));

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
    assert!(path.ends_with(&format!("&compress={query}")));
    let mut packer = Packer::new(compression);
    conn.send_packed(
        &mut packer,
        json!({"op":HELLO,"d":{"heartbeat_interval":LONG_INTERVAL_MS}}),
    )
    .await;
    assert_eq!(conn.recv_op(RESUME).await["d"]["seq"], 4);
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
    receives_compressed_payloads(Compression::ZlibStream, "zlib-stream").await;
}

#[cfg(feature = "zstd-stream")]
#[tokio::test]
async fn receives_zstd_stream_payloads() {
    receives_compressed_payloads(Compression::ZstdStream, "zstd-stream").await;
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
    let data = packer.pack(&server.ready(1));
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
