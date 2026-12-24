//! ETF (`encoding=etf`).

use super::*;

/// A realistic snowflake (exceeding 2^53).
#[cfg(feature = "etf")]
const SNOWFLAKE: u64 = 1_100_000_000_000_000_001;

/// An ETF READY. IDs are sent as 64-bit integers (strings of 17 or more digits become integers).
#[cfg(feature = "etf")]
fn etf_ready(server: &FakeGateway, seq: u64) -> Value {
    json!({"op":DISPATCH,"t":"READY","s":seq,"d":{
        "v":10,
        "user":{"id":SNOWFLAKE.to_string(),"username":"oxicord","global_name":null,"bot":true},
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

    // Identify arrives as ETF too (FakeGatewayConn reads binary as ETF and fails on text)
    let identify = conn.expect_identify().await;
    assert_eq!(identify["op"], IDENTIFY);
    assert_eq!(identify["d"]["token"], TOKEN);
    assert_eq!(identify["d"]["intents"], 1 | (1 << 9));
    assert_eq!(identify["d"]["properties"]["browser"], "oxicord");
    // Payload compression is not requested
    assert!(identify["d"].get("compress").is_none(), "{identify}");
    assert!(identify["d"].get("shard").is_none(), "{identify}");

    conn.send(etf_ready(&server, 1)).await;
    let GatewayEvent::Ready(ready) = next(&mut events).await else {
        panic!("expected Ready")
    };
    assert_eq!(ready.user.id, oxicord_model::UserId::new(SNOWFLAKE));
    assert_eq!(
        ready.application.id,
        oxicord_model::ApplicationId::new(SNOWFLAKE + 2)
    );

    // Commands are sent as ETF too. IDs are strings (binaries), and null is nil
    let update = UpdateVoiceState {
        guild_id: oxicord_model::GuildId::new(SNOWFLAKE + 1),
        channel_id: None,
        self_mute: false,
        self_deaf: true,
    };
    handle.update_voice_state(update).await.unwrap();
    let op4 = conn.recv_op(VOICE_STATE_UPDATE).await;
    assert_eq!(op4["d"]["guild_id"], (SNOWFLAKE + 1).to_string());
    assert_eq!(op4["d"]["channel_id"], Value::Null);
    assert_eq!(op4["d"]["self_deaf"], true);

    // Heartbeats requested by Discord are ETF too, and seq is an integer
    conn.send(json!({"op":HEARTBEAT,"d":null})).await;
    assert_eq!(conn.recv_op_without_ack(HEARTBEAT).await["d"], 1);
    conn.ack().await;

    // Dispatches are converted to JSON. Snowflakes become strings as in JSON and can be turned into types
    conn.send(json!({"op":DISPATCH,"t":"TYPING_START","s":2,"d":{
        "channel_id":(SNOWFLAKE + 3).to_string(),
        "user_id":SNOWFLAKE.to_string(),
        "timestamp":1_700_000_000,
        "member":null
    }}))
    .await;
    let GatewayEvent::Dispatch(d) = next(&mut events).await else {
        panic!("expected Dispatch")
    };
    assert_eq!((d.name.as_str(), d.seq), ("TYPING_START", 2));
    assert!(
        d.raw().contains(&format!(r#""user_id":"{SNOWFLAKE}""#)),
        "{}",
        d.raw()
    );
    let oxicord_model::DispatchEvent::TypingStart(typing) = d.event().unwrap() else {
        panic!("not typing start")
    };
    assert_eq!(typing.user_id, oxicord_model::UserId::new(SNOWFLAKE));
    assert_eq!(
        typing.channel_id,
        oxicord_model::ChannelId::new(SNOWFLAKE + 3)
    );

    // Even after reconnecting, Resume stays ETF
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
    assert!(matches!(next(&mut events).await, GatewayEvent::Resumed));

    handle.shutdown();
    assert_eq!(conn.expect_close().await, Some(1000));
    join(task).await.unwrap();
}

/// Unreadable ETF is dropped and the connection kept, like unreadable JSON (reconnecting would make Resume
/// deliver the same thing again, repeating forever).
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
    conn.dispatch("TYPING_START", 2, json!({})).await;
    assert!(matches!(next(&mut events).await, GatewayEvent::Dispatch(d) if d.seq == 2));
    conn.expect_quiet(QUIET).await;

    stop(&handle, task).await;
}

/// If Hello cannot be read, the connection is discarded and reestablished.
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
    // The reconnected connection proceeds to Identify as usual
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
        // shard arrives as an ETF list and reads as [number, count]
        assert_eq!(identify["d"]["shard"], json!([i, 2]));
    }
    let [(conn0, _), (conn1, _)] = &mut shards[..] else {
        unreachable!()
    };

    conn1.send(etf_ready(&server, 1)).await;
    let e = next_shard(&mut events).await;
    assert!(matches!((e.shard, e.event), (1, GatewayEvent::Ready(_))));
    conn0.send(etf_ready(&server, 1)).await;
    let e = next_shard(&mut events).await;
    assert!(matches!((e.shard, e.event), (0, GatewayEvent::Ready(_))));

    conn1.dispatch("TYPING_START", 2, json!({})).await;
    let e = next_shard(&mut events).await;
    assert!(matches!((e.shard, e.event), (1, GatewayEvent::Dispatch(d)) if d.seq == 2));

    // Commands for a guild arrive as ETF on that guild's shard
    let update = UpdateVoiceState {
        guild_id: guild(1),
        channel_id: Some(oxicord_model::ChannelId::new(SNOWFLAKE)),
        self_mute: true,
        self_deaf: false,
    };
    handle.update_voice_state(update).await.unwrap();
    let op4 = conn1.recv_op(VOICE_STATE_UPDATE).await;
    assert_eq!(op4["d"]["guild_id"], guild(1).to_string());
    assert_eq!(op4["d"]["channel_id"], SNOWFLAKE.to_string());

    stop_group(&handle, task).await;
}
