//! Shards ([`ShardGroup`]).

use oxicord_model::GatewayCommand;

use super::*;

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

    // Each shard Identifies with its own number
    let mut shards = accept_shards(&server, 2).await;
    for (i, (_, identify)) in shards.iter().enumerate() {
        assert_eq!(identify["d"]["shard"], json!([i, 2]));
        assert_eq!(identify["d"]["token"], TOKEN);
    }
    let [(conn0, _), (conn1, _)] = &mut shards[..] else {
        unreachable!()
    };

    // Events are merged into one receiver, tagged with the number of the shard they arrived on
    conn1.send(server.ready(1)).await;
    let e = next_shard(&mut events).await;
    assert!(matches!((e.shard, e.event), (1, GatewayEvent::Ready(_))));
    conn0.send(server.ready(1)).await;
    let e = next_shard(&mut events).await;
    assert!(matches!((e.shard, e.event), (0, GatewayEvent::Ready(_))));
    conn1.dispatch("TYPING_START", 2, json!({})).await;
    let e = next_shard(&mut events).await;
    assert!(matches!((e.shard, e.event), (1, GatewayEvent::Dispatch(d)) if d.seq == 2));
    conn0.dispatch("MESSAGE_CREATE", 2, json!({})).await;
    let e = next_shard(&mut events).await;
    assert!(
        matches!((e.shard, e.event), (0, GatewayEvent::Dispatch(d)) if d.name == "MESSAGE_CREATE")
    );

    // Commands for a guild arrive only on that guild's shard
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
        conn1.recv_op(RequestGuildMembers::OPCODE.value()).await["d"]["guild_id"],
        guild(1).to_string()
    );
    // Commands spanning multiple guilds are split and sent per shard
    handle
        .send(Command::RequestSoundboardSounds(RequestSoundboardSounds {
            guild_ids: vec![guild(1), guild(2), guild(3)],
        }))
        .await
        .unwrap();
    assert_eq!(
        conn1.recv_op(RequestSoundboardSounds::OPCODE.value()).await["d"]["guild_ids"],
        json!([guild(1).to_string(), guild(3).to_string()])
    );
    assert_eq!(
        conn0.recv_op(RequestSoundboardSounds::OPCODE.value()).await["d"]["guild_ids"],
        json!([guild(2).to_string()])
    );
    // Presence goes to all shards
    handle
        .update_presence(UpdatePresence::status(Status::Idle))
        .await
        .unwrap();
    assert_eq!(
        conn0.recv_op(UpdatePresence::OPCODE.value()).await["d"]["status"],
        "idle"
    );
    assert_eq!(
        conn1.recv_op(UpdatePresence::OPCODE.value()).await["d"]["status"],
        "idle"
    );
    // Nothing extra arrived on either
    conn0.expect_quiet(QUIET).await;
    conn1.expect_quiet(QUIET).await;

    // How shards are chosen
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

    // Only shard 0 disconnects
    conn0.close(4000).await;
    let e = next_shard(&mut events).await;
    assert_eq!(e.shard, 0);
    assert!(matches!(
        e.event,
        GatewayEvent::Disconnected(GatewayDisconnected {
            code: Some(4000),
            resume: true
        })
    ));

    // Shard 1 keeps running meanwhile
    conn1.dispatch("TYPING_START", 2, json!({})).await;
    let e = next_shard(&mut events).await;
    assert!(matches!((e.shard, e.event), (1, GatewayEvent::Dispatch(d)) if d.seq == 2));

    // Shard 0 Resumes with its own session
    let (mut conn0, _) = server.accept().await;
    let resume = conn0.expect_resume().await;
    assert_eq!(resume["d"]["seq"], 1);
    conn0.dispatch("RESUMED", 2, json!({})).await;
    let e = next_shard(&mut events).await;
    assert!(matches!((e.shard, e.event), (0, GatewayEvent::Resumed)));

    // Shard 1 did not disconnect (it sent neither Identify nor Resume)
    conn1.expect_quiet(QUIET).await;

    // A single shard can also be stopped
    handle.shard(0).unwrap().shutdown();
    assert_eq!(conn0.expect_close().await, Some(1000));
    conn1.dispatch("TYPING_START", 3, json!({})).await;
    let e = next_shard(&mut events).await;
    assert!(matches!((e.shard, e.event), (1, GatewayEvent::Dispatch(d)) if d.seq == 3));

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
    // The other shards close normally too
    assert_eq!(conn0.expect_close().await, Some(1000));
    let err = join(task).await.unwrap_err();
    assert_eq!(err.close_code(), 4004);
    assert_eq!(err.shard(), Some(1));
    assert!(err.to_string().starts_with("shard 1: "), "{err}");
}

/// Shards with different keys (`shard_id % max_concurrency`) Identify without waiting for the interval.
#[tokio::test]
async fn shards_in_different_buckets_identify_together() {
    let server = FakeGateway::new().await;
    let mut config = server.config();
    // Waiting would exceed the test's wait limit (WAIT)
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

/// Shards with the same key Identify spaced apart. Heartbeats are still sent while waiting,
/// and other shards' Resume is not held up.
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

    // Whichever receives Hello first Identifies immediately
    first.hello(LONG_INTERVAL_MS).await;
    let identify = first.recv_op(IDENTIFY).await;
    let first_shard = identify["d"]["shard"][0].as_u64().unwrap();
    first.send(server.ready(1)).await;
    assert!(matches!(
        next_shard(&mut events).await.event,
        GatewayEvent::Ready(_)
    ));

    // The other waits 10 seconds. It keeps sending heartbeats meanwhile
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

    // Resume is not subject to the Identify limit
    first.close(4000).await;
    let (mut first, _) = server.accept().await;
    let resume = first.expect_resume().await;
    assert_eq!(resume["d"]["seq"], 1);
    let e = next_shard(&mut events).await;
    assert_eq!(u64::from(e.shard), first_shard);
    assert!(matches!(e.event, GatewayEvent::Disconnected(_)));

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

    // Cannot send to a guild whose shard is not run
    let err = handle
        .update_voice_state(UpdateVoiceState {
            guild_id: guild(1),
            channel_id: None,
            self_mute: false,
            self_deaf: false,
        })
        .await
        .unwrap_err();
    assert_eq!(err, GatewayHandleError::ShardNotRunning(1));
    let err = handle
        .send(Command::RequestSoundboardSounds(RequestSoundboardSounds {
            guild_ids: vec![guild(2), guild(5)],
        }))
        .await
        .unwrap_err();
    assert_eq!(err, GatewayHandleError::ShardNotRunning(1));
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

/// When `identify_limiter` is given, `max_concurrency` is unused, so it starts even with 0
/// (previously it was rejected with `NoConcurrency` despite the value being unused).
#[tokio::test]
async fn identify_limiter_overrides_zero_max_concurrency() {
    let server = FakeGateway::new().await;
    let sharding = Sharding::new(1).max_concurrency(0);
    // validate, which checks only its own values, still rejects 0 as before
    assert_eq!(sharding.validate(), Err(ShardError::NoConcurrency));
    let config = server
        .config()
        .identify_limiter(IdentifyLimiter::new(1).unwrap());
    let ShardGroup {
        handle,
        events: _events,
        task,
    } = ShardGroup::spawn(config, sharding).unwrap();
    accept_shards(&server, 1).await;
    stop_group(&handle, task).await;
}

/// Commands sent to multiple shards are still sent to the rest even if some shards have stopped,
/// and the error of the failing shard (`Closed`) is returned.
#[tokio::test]
async fn sends_to_running_shards_when_one_has_stopped() {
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

    // Stop only shard 0 and wait until it no longer accepts commands
    let shard0 = handle.shard(0).unwrap();
    shard0.shutdown();
    assert_eq!(conn0.expect_close().await, Some(1000));
    let presence = || UpdatePresence::status(Status::Idle);
    timeout(WAIT, async {
        while shard0
            .send(Command::UpdatePresence(presence()))
            .await
            .is_ok()
        {
            tokio::time::sleep(Duration::from_millis(5)).await;
        }
    })
    .await
    .expect("stopped shard still accepts commands");

    assert_eq!(
        handle.update_presence(presence()).await,
        Err(GatewayHandleError::Closed)
    );
    // It also arrives on shards after the stopped one
    assert_eq!(
        conn1.recv_op(UpdatePresence::OPCODE.value()).await["d"]["status"],
        "idle"
    );
    // The same for commands split by guild per shard (shard 0's part cannot be sent)
    assert_eq!(
        handle
            .send(Command::RequestSoundboardSounds(RequestSoundboardSounds {
                guild_ids: vec![guild(2), guild(1)],
            }))
            .await,
        Err(GatewayHandleError::Closed)
    );
    assert_eq!(
        conn1.recv_op(RequestSoundboardSounds::OPCODE.value()).await["d"]["guild_ids"],
        json!([guild(1).to_string()])
    );

    stop_group(&handle, task).await;
}

/// With only a single shard, shard is not sent (the same as a single connection).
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
