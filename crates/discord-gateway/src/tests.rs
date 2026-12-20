//! 手元に立てた偽の Gateway サーバーにつないで、接続の流れを確かめる。

use std::time::Duration;

use futures_util::{SinkExt, StreamExt};
use serde_json::{Value, json};
use tokio::net::{TcpListener, TcpStream};
use tokio::time::timeout;
use tokio_tungstenite::tungstenite::Message as WsMessage;
use tokio_tungstenite::tungstenite::handshake::server::{Request, Response};
use tokio_tungstenite::tungstenite::protocol::CloseFrame;
use tokio_tungstenite::{WebSocketStream, accept_hdr_async};

use crate::config::Timings;
use crate::*;

const WAIT: Duration = Duration::from_secs(5);
const TOKEN: &str = "test-token";

struct FakeGateway {
    listener: TcpListener,
    url: String,
}

impl FakeGateway {
    async fn new() -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let url = format!("ws://{}", listener.local_addr().unwrap());
        Self { listener, url }
    }

    /// 次の接続を受け付ける。2 つ目は接続したときの URL のパスとクエリ。
    async fn accept(&self) -> (Conn, String) {
        let (tcp, _) = timeout(WAIT, self.listener.accept())
            .await
            .expect("client did not connect")
            .unwrap();
        let mut path = String::new();
        let ws = accept_hdr_async(tcp, |req: &Request, res: Response| {
            path = req.uri().to_string();
            Ok(res)
        })
        .await
        .unwrap();
        (Conn { ws }, path)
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
        json!({"op":0,"t":"READY","s":seq,"d":{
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
        self.send(json!({"op":10,"d":{"heartbeat_interval":interval_ms}}))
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
    async fn recv_op(&mut self, op: u64) -> Value {
        loop {
            let v = self.recv_raw().await.expect("closed unexpectedly");
            if v["op"] == op {
                return v;
            }
            if v["op"] == 1 {
                self.send(json!({"op":11})).await;
                continue;
            }
            panic!("expected op {op}, got {v}");
        }
    }

    /// 指定した時間、ハートビート以外が届かないことを確かめる。
    async fn expect_quiet(&mut self, duration: Duration) {
        let deadline = tokio::time::Instant::now() + duration;
        loop {
            match tokio::time::timeout_at(deadline, self.ws.next()).await {
                Err(_) => return,
                Ok(Some(Ok(WsMessage::Text(text)))) => {
                    let v: Value = serde_json::from_str(&text).unwrap();
                    assert_eq!(v["op"], 1, "unexpected payload {v}");
                    self.send(json!({"op":11})).await;
                }
                Ok(other) => panic!("unexpected {other:?}"),
            }
        }
    }

    /// クライアントが閉じるのを待ち、close code を返す。
    async fn expect_close(&mut self) -> Option<u16> {
        loop {
            match self.recv_raw().await {
                Err(code) => return code,
                Ok(v) if v["op"] == 1 => continue,
                Ok(v) => panic!("expected close, got {v}"),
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
        self.hello(45_000).await;
        let identify = self.recv_op(2).await;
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
        guild_id: discord_model::Id(2),
        channel_id: Some(discord_model::Id(9)),
        self_mute: false,
        self_deaf: true,
    };
    handle.update_voice_state(update).await.unwrap();

    conn.hello(45_000).await;
    let identify = conn.recv_op(2).await;
    assert_eq!(identify["d"]["token"], TOKEN);
    assert_eq!(identify["d"]["intents"], 1 | (1 << 9));
    conn.expect_quiet(Duration::from_millis(100)).await;

    conn.send(server.ready(1)).await;
    let Event::Ready(ready) = next(&mut events).await else {
        panic!("expected Ready")
    };
    assert_eq!(ready.user.username, "rikka");
    assert_eq!(ready.application.id, discord_model::Id(3));

    let op4 = conn.recv_op(4).await;
    assert_eq!(op4["d"]["channel_id"], "9");
    assert_eq!(op4["d"]["self_deaf"], true);

    conn.send(json!({"op":0,"t":"MESSAGE_CREATE","s":2,"d":{"content":"やっほ"}}))
        .await;
    let Event::Dispatch(d) = next(&mut events).await else {
        panic!("expected Dispatch")
    };
    assert_eq!((d.name.as_str(), d.seq), ("MESSAGE_CREATE", 2));
    assert_eq!(d.decode::<Value>().unwrap()["content"], "やっほ");

    handle.shutdown();
    assert_eq!(conn.expect_close().await, Some(1000));
    timeout(WAIT, task).await.unwrap().unwrap().unwrap();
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

    conn.hello(100).await;
    conn.recv_op(2).await;
    conn.send(server.ready(7)).await;

    // 決まった間隔のハートビートは、最後の seq を持つ
    let hb = loop {
        let v = conn.recv_raw().await.unwrap();
        if v["op"] == 1 {
            break v;
        }
    };
    assert_eq!(hb["d"], 7);
    assert_eq!(handle.latency(), None);
    tokio::time::sleep(Duration::from_millis(20)).await;
    conn.send(json!({"op":11})).await;
    timeout(WAIT, async {
        while handle.latency().is_none() {
            tokio::time::sleep(Duration::from_millis(5)).await;
        }
    })
    .await
    .expect("latency was not measured");
    assert!(handle.latency().unwrap() >= Duration::from_millis(20));

    // Discord から求められたら、間隔を待たずにすぐ送る
    conn.send(json!({"op":1,"d":null})).await;
    let v = timeout(Duration::from_millis(80), conn.recv_raw())
        .await
        .expect("heartbeat was not sent right away")
        .unwrap();
    assert_eq!(v["op"], 1);

    handle.shutdown();
    timeout(WAIT, task).await.unwrap().unwrap().unwrap();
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
    conn.send(json!({"op":0,"t":"TYPING_START","s":5,"d":{}}))
        .await;
    assert!(matches!(next(&mut events).await, Event::Dispatch(_)));

    conn.close(4000).await;
    let Event::Disconnected(d) = next(&mut events).await else {
        panic!("expected Disconnected")
    };
    assert_eq!(
        d,
        Disconnected {
            code: Some(4000),
            resume: true
        }
    );

    // resume_gateway_url に繋ぎ直して Resume する
    let (mut conn, _) = server.accept().await;
    conn.hello(45_000).await;
    let resume = conn.recv_op(6).await;
    assert_eq!(resume["d"]["token"], TOKEN);
    assert_eq!(resume["d"]["session_id"], "sess");
    assert_eq!(resume["d"]["seq"], 5);

    conn.send(json!({"op":0,"t":"TYPING_START","s":6,"d":{}}))
        .await;
    conn.send(json!({"op":0,"t":"RESUMED","s":7,"d":{}})).await;
    assert!(matches!(next(&mut events).await, Event::Dispatch(d) if d.seq == 6));
    assert!(matches!(next(&mut events).await, Event::Resumed));

    handle.shutdown();
    timeout(WAIT, task).await.unwrap().unwrap().unwrap();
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

    conn.send(json!({"op":7,"d":null})).await;
    // Resume できるよう 1000 以外で閉じる
    assert_eq!(conn.expect_close().await, Some(4000));
    assert!(matches!(
        next(&mut events).await,
        Event::Disconnected(Disconnected { resume: true, .. })
    ));

    let (mut conn, _) = server.accept().await;
    conn.hello(45_000).await;
    assert_eq!(conn.recv_op(6).await["d"]["seq"], 1);

    handle.shutdown();
    timeout(WAIT, task).await.unwrap().unwrap().unwrap();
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

    conn.send(json!({"op":9,"d":false})).await;
    assert!(matches!(
        next(&mut events).await,
        Event::Disconnected(Disconnected { resume: false, .. })
    ));

    // 最初の URL に繋ぎ直して Identify からやり直す
    let (mut conn, _) = server.accept().await;
    conn.hello(45_000).await;
    conn.recv_op(2).await;

    handle.shutdown();
    timeout(WAIT, task).await.unwrap().unwrap().unwrap();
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
        next(&mut events).await.disconnected(),
        Some(Disconnected {
            code: Some(4009),
            resume: false
        })
    );
    let (mut conn, _) = server.accept().await;
    conn.hello(45_000).await;
    conn.recv_op(2).await;

    handle.shutdown();
    timeout(WAIT, task).await.unwrap().unwrap().unwrap();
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
    conn.hello(50).await;
    // ACK を返さない
    loop {
        let v = conn.recv_raw().await.unwrap();
        if v["op"] == 2 {
            break;
        }
    }
    conn.send(server.ready(1)).await;
    next(&mut events).await;

    let code = loop {
        match conn.recv_raw().await {
            Ok(v) => assert_eq!(v["op"], 1),
            Err(code) => break code,
        }
    };
    assert_eq!(code, Some(4000));
    assert!(matches!(
        next(&mut events).await,
        Event::Disconnected(Disconnected {
            code: None,
            resume: true
        })
    ));

    let (mut conn, _) = server.accept().await;
    conn.hello(45_000).await;
    conn.recv_op(6).await;

    handle.shutdown();
    timeout(WAIT, task).await.unwrap().unwrap().unwrap();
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
    conn.hello(45_000).await;
    conn.recv_op(2).await;
    conn.close(4004).await;

    let err = timeout(WAIT, task).await.unwrap().unwrap().unwrap_err();
    assert_eq!(err.close_code(), Some(4004));
    assert!(err.to_string().contains("authentication failed"));
    assert!(!err.to_string().contains(TOKEN));
    // Ready の前に止まったので Disconnected は来ない
    assert!(events.recv().await.is_none());
}

#[tokio::test]
async fn retries_when_connection_fails() {
    // まだ誰も待っていないポートへ繋がせ、あとからサーバーを立てる
    let probe = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = probe.local_addr().unwrap();
    drop(probe);
    let mut config = FakeGateway::new().await.config();
    config.url = format!("ws://{addr}");
    let Gateway {
        handle,
        events: _events,
        task,
    } = Gateway::spawn(config);

    tokio::time::sleep(Duration::from_millis(30)).await;
    let server = FakeGateway {
        listener: TcpListener::bind(addr).await.unwrap(),
        url: format!("ws://{addr}"),
    };
    let (mut conn, _) = server.accept().await;
    conn.hello(45_000).await;
    conn.recv_op(2).await;

    handle.shutdown();
    timeout(WAIT, task).await.unwrap().unwrap().unwrap();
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
    timeout(WAIT, task).await.unwrap().unwrap().unwrap();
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
    timeout(WAIT, task).await.unwrap().unwrap().unwrap();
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
    let (_stalled, _) = timeout(WAIT, server.listener.accept())
        .await
        .unwrap()
        .unwrap();
    // 見切りをつけて繋ぎ直してくる
    let (mut conn, _) = server.accept().await;
    conn.hello(45_000).await;
    conn.recv_op(2).await;

    handle.shutdown();
    timeout(WAIT, task).await.unwrap().unwrap().unwrap();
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
            guild_id: discord_model::Id(2),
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
        next(&mut events).await.disconnected(),
        Some(Disconnected {
            code: None,
            resume: true
        })
    );
    let (mut conn, _) = server.accept().await;
    conn.hello(45_000).await;
    conn.recv_op(6).await;

    handle.shutdown();
    timeout(WAIT, task).await.unwrap().unwrap().unwrap();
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
    assert!(matches!(next(&mut events).await, Event::Disconnected(_)));
    assert!(
        timeout(Duration::from_millis(300), server.listener.accept())
            .await
            .is_err(),
        "reconnected without waiting"
    );

    // 待っている間の終了指示もすぐ届く
    handle.shutdown();
    timeout(WAIT, task).await.unwrap().unwrap().unwrap();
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
    conn.hello(45_000).await;
    conn.recv_op(6).await;

    handle.shutdown();
    timeout(WAIT, task).await.unwrap().unwrap().unwrap();
}

#[tokio::test]
async fn paces_identify_after_invalid_session() {
    let server = FakeGateway::new().await;
    let mut config = server.config();
    config.timings.identify_interval = Duration::from_millis(300);
    let Gateway {
        handle,
        events: _events,
        task,
    } = Gateway::spawn(config);
    let (mut conn, _) = server.accept().await;
    conn.hello(45_000).await;
    conn.recv_op(2).await;
    let first = tokio::time::Instant::now();

    // Identify が通らなかった (Ready の前の op 9)
    conn.send(json!({"op":9,"d":false})).await;
    let (mut conn, _) = server.accept().await;
    conn.hello(45_000).await;
    conn.recv_op(2).await;
    // 前の Identify から間隔を空けている (受信側で測るので少しだけ余裕を見る)
    assert!(first.elapsed() >= Duration::from_millis(250));

    handle.shutdown();
    timeout(WAIT, task).await.unwrap().unwrap().unwrap();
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
    conn.send(json!({"op":0,"t":"TYPING_START","s":2,"d":{}}))
        .await;
    // 接続は切れず、次のイベントがそのまま届く
    assert!(matches!(next(&mut events).await, Event::Dispatch(d) if d.seq == 2));
    conn.expect_quiet(Duration::from_millis(50)).await;

    handle.shutdown();
    assert_eq!(conn.expect_close().await, Some(1000));
    timeout(WAIT, task).await.unwrap().unwrap().unwrap();
}

impl Event {
    fn disconnected(self) -> Option<Disconnected> {
        match self {
            Event::Disconnected(d) => Some(d),
            _ => None,
        }
    }
}
