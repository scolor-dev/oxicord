//! Reconnection: Resume / restarting from Identify, giving up on stalled connections, and delays.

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

    // Reconnects to resume_gateway_url and Resumes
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
async fn resumes_at_the_initial_url_after_resume_connection_failures() {
    let server = FakeGateway::new().await;
    let resume_server = FakeGateway::new().await;
    let Gateway {
        handle,
        mut events,
        task,
    } = Gateway::spawn(server.config());

    let (mut conn, _) = server.accept().await;
    conn.expect_identify().await;
    let mut ready = server.ready(1);
    ready["d"]["resume_gateway_url"] = json!(resume_server.url);
    conn.send(ready).await;
    assert!(matches!(next(&mut events).await, GatewayEvent::Ready(_)));
    conn.close(4000).await;
    assert!(next_disconnected(&mut events).await.resume);

    for _ in 0..3 {
        // Drop the transport before the WebSocket handshake completes.
        drop(resume_server.accept_tcp().await);
    }
    // The session is kept: the initial URL gets Resume, not Identify
    let (mut conn, _) = server.accept().await;
    assert_eq!(conn.expect_resume().await["d"]["seq"], 1);
    conn.dispatch("RESUMED", 2, json!({})).await;
    assert!(matches!(next(&mut events).await, GatewayEvent::Resumed));

    stop(&handle, task).await;
}

#[tokio::test]
async fn keeps_the_session_when_the_initial_url_is_unreachable_too() {
    let server = FakeGateway::new().await;
    let resume_server = FakeGateway::new().await;
    let Gateway {
        handle,
        mut events,
        task,
    } = Gateway::spawn(server.config());

    let (mut conn, _) = server.accept().await;
    conn.expect_identify().await;
    let mut ready = server.ready(1);
    ready["d"]["resume_gateway_url"] = json!(resume_server.url);
    conn.send(ready).await;
    assert!(matches!(next(&mut events).await, GatewayEvent::Ready(_)));
    conn.close(4000).await;
    assert!(next_disconnected(&mut events).await.resume);

    // A network outage: both URLs fail. Drop the transport before the WebSocket handshake
    for _ in 0..3 {
        drop(resume_server.accept_tcp().await);
    }
    drop(server.accept_tcp().await);

    // The network is back: the session was kept, so it resumes at the Resume URL
    let (mut conn, _) = resume_server.accept().await;
    assert_eq!(conn.expect_resume().await["d"]["seq"], 1);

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
    // Closed with something other than 1000 so that Resume is possible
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

    // Reconnects to the first URL and starts over from Identify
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
    // No ACK is sent. The interval has some slack so it is not judged a zombie before READY is sent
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
    // Only reserve the port (without listening) so connecting fails, and turn it into a server later.
    // Releasing it and binding again could let another test take it in between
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

    // Let it fail a few times before starting to accept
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

    // TCP connects, but the WebSocket handshake gets no answer
    let _stalled = server.accept_tcp().await;
    // It gives up and reconnects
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

    // Keep sending large commands after the server stops receiving, to stall sending
    let sender = handle.clone();
    let flood = tokio::spawn(async move {
        let request = RequestGuildMembers {
            guild_id: oxicord_model::GuildId::new(2),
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

    // It discards the stalled connection and comes to Resume (stalled is kept open)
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

    // Closed right after Ready (4008, etc.), so it does not reconnect immediately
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

    // A shutdown request while waiting also arrives immediately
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
    // The connection lasted a while, so it reconnects without waiting (waiting would take 10 seconds)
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

    // Identify did not go through (op 9 before Ready)
    conn.send(json!({"op":INVALID_SESSION,"d":false})).await;
    let (mut conn, _) = server.accept().await;
    conn.expect_identify().await;
    // It is spaced from the previous Identify. Measured on the receiving side, it looks shorter by however
    // late the first Identify arrived. A large margin is kept so it does not fail under heavy load
    assert!(first.elapsed() >= interval * 7 / 10);

    stop(&handle, task).await;
}
