//! 繋ぎ直し: Resume / Identify のやり直し、詰まった接続の見切り、待ち時間。

use super::*;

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
    assert!(matches!(next(&mut events).await, GatewayEvent::Ready(_)));
    conn.dispatch("TYPING_START", 5, json!({})).await;
    assert!(matches!(next(&mut events).await, GatewayEvent::Dispatch(_)));

    conn.close(4000).await;
    assert_eq!(
        next_disconnected(&mut events).await,
        GatewayDisconnected {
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

    conn.dispatch("TYPING_START", 6, json!({})).await;
    conn.dispatch("RESUMED", 7, json!({})).await;
    assert!(matches!(next(&mut events).await, GatewayEvent::Dispatch(d) if d.seq == 6));
    assert!(matches!(next(&mut events).await, GatewayEvent::Resumed));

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
        GatewayDisconnected {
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
        GatewayDisconnected {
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
        GatewayDisconnected {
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
        GatewayDisconnected {
            code: None,
            resume: true
        }
    );

    let (mut conn, _) = server.accept().await;
    conn.expect_resume().await;

    stop(&handle, task).await;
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
async fn gives_up_on_stalled_handshake() {
    let server = FakeGateway::new().await;
    let mut config = server.config();
    config.timings.connect_timeout = Duration::from_millis(200);
    let Gateway {
        handle,
        events: _events,
        task,
    } = Gateway::spawn(config);

    // TCP は繋がるが、WebSocket のハンドシェイクに答えない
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
        GatewayDisconnected {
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
        GatewayDisconnected {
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
