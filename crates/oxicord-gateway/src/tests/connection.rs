//! The basic flow of a single connection: Identify, events, commands, heartbeats, and stopping.

use super::*;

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

    // Commands requested before Ready are not sent until Ready
    let update = UpdateVoiceState {
        guild_id: oxicord_model::GuildId::new(2),
        channel_id: Some(oxicord_model::ChannelId::new(9)),
        self_mute: false,
        self_deaf: true,
    };
    handle.update_voice_state(update).await.unwrap();

    let identify = conn.expect_identify().await;
    assert_eq!(identify["d"]["token"], TOKEN);
    assert_eq!(identify["d"]["intents"], 1 | (1 << 9));
    // A connection without a shard does not send shard
    assert!(identify["d"].get("shard").is_none(), "{identify}");
    conn.expect_quiet(QUIET).await;

    conn.send(server.ready(1)).await;
    let GatewayEvent::Ready(ready) = next(&mut events).await else {
        panic!("expected Ready")
    };
    assert_eq!(ready.user.username, "oxicord");
    assert_eq!(ready.application.id, oxicord_model::ApplicationId::new(3));

    let op4 = conn.recv_op(VOICE_STATE_UPDATE).await;
    assert_eq!(op4["d"]["channel_id"], "9");
    assert_eq!(op4["d"]["self_deaf"], true);

    conn.send(json!({"op":DISPATCH,"t":"MESSAGE_CREATE","s":2,"d":{"content":"やっほ"}}))
        .await;
    let GatewayEvent::Dispatch(d) = next(&mut events).await else {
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
    // Dropping events stops the Gateway as "no receiver", so keep it
    let Gateway {
        handle,
        events: _events,
        task,
    } = Gateway::spawn(server.config());
    let (mut conn, _) = server.accept().await;

    // Use a longish interval so regular heartbeats are not confused with requested ones
    let interval = Duration::from_secs(1);
    conn.hello(interval.as_millis() as u64).await;
    conn.recv_op_without_ack(IDENTIFY).await;
    conn.send(server.ready(7)).await;

    // Regular heartbeats carry the last seq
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

    // When Discord requests one, it is sent immediately without waiting for the interval.
    // It only needs to arrive well before the next regular send (about one interval later)
    conn.send(json!({"op":HEARTBEAT,"d":null})).await;
    let v = timeout(interval / 2, conn.recv_raw())
        .await
        .expect("heartbeat was not sent right away")
        .unwrap();
    assert_eq!(v["op"], HEARTBEAT);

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
    // It stopped before Ready, so no Disconnected comes
    assert!(events.recv().await.is_none());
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
    conn.dispatch("TYPING_START", 2, json!({})).await;
    // The connection is not dropped, and the next event arrives as usual
    assert!(matches!(next(&mut events).await, GatewayEvent::Dispatch(d) if d.seq == 2));
    conn.expect_quiet(QUIET).await;

    handle.shutdown();
    assert_eq!(conn.expect_close().await, Some(1000));
    join(task).await.unwrap();
}
