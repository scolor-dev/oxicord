//! Checks the connection flow by connecting to a local fake voice server (Voice Gateway and UDP).

use std::time::Duration;

use oxicord_model::{
    ChannelId, DaveBinaryMessage, GuildId, UserId, VoiceCloseCode, VoiceOpcode as Op,
};
use serde_json::json;
use tokio::time::{Instant, timeout};

use crate::dave::tests::TestExternalSender;
use crate::packet::{Incoming, Outgoing, open};
use crate::testing::{ClientMessage, FakeVoiceConn, FakeVoiceServer, WAIT};
use crate::*;

const GUILD: u64 = 10;
const CHANNEL: u64 = 20;
const ME: u64 = 30;
const SSRC: u32 = 42;

fn config(server: &FakeVoiceServer) -> VoiceConfig {
    let mut c = VoiceConfig::new(
        GuildId::new(GUILD),
        ChannelId::new(CHANNEL),
        UserId::new(ME),
        "session-1",
        VoiceServer::new(&server.endpoint, "voice-token"),
    );
    c.timings.backoff_unit = Duration::from_millis(10);
    c.timings.backoff_max = Duration::from_millis(50);
    c.timings.ready_timeout = Duration::from_secs(3);
    c
}

async fn next_event(events: &mut VoiceEvents) -> VoiceEvent {
    timeout(WAIT, events.recv())
        .await
        .expect("no voice event")
        .expect("voice task ended")
}

/// Waits for the task to end.
async fn join(voice: Voice) -> Result<(), Error> {
    timeout(WAIT, voice.task)
        .await
        .expect("voice task did not stop")
        .expect("voice task panicked")
}

/// Skips events until one matches the condition.
async fn wait_event(events: &mut VoiceEvents, f: impl Fn(&VoiceEvent) -> bool) -> VoiceEvent {
    loop {
        let e = next_event(events).await;
        if f(&e) {
            return e;
        }
    }
}

/// Connects and proceeds up to Session Description.
async fn connect(dave: u16) -> (FakeVoiceServer, FakeVoiceConn, Voice) {
    let server = FakeVoiceServer::new().await;
    let mut voice = Voice::spawn(config(&server));
    let mut conn = server.accept().await;
    let identify = conn.handshake(&server, SSRC, dave).await;
    assert_eq!(identify["server_id"], GUILD.to_string());
    assert_eq!(identify["user_id"], ME.to_string());
    assert_eq!(identify["session_id"], "session-1");
    assert_eq!(identify["token"], "voice-token");
    assert_eq!(identify["max_dave_protocol_version"], 1);
    let ready = next_event(&mut voice.events).await;
    assert_eq!(
        ready,
        VoiceEvent::Ready(VoiceSessionReady {
            ssrc: SSRC,
            mode: EncryptionMode::AeadAes256GcmRtpsize,
            dave_protocol_version: dave,
        })
    );
    (server, conn, voice)
}

#[tokio::test]
async fn connects_and_sends_and_receives_audio() {
    let (server, mut conn, mut voice) = connect(0).await;
    let client = conn.client_udp.unwrap();

    // Other users joining and leaving, and the SSRC mapping
    conn.send_json(Op::ClientsConnect, json!({"user_ids": ["7"]}), None)
        .await;
    conn.send_json(
        Op::Speaking,
        json!({"user_id": "7", "ssrc": 99, "speaking": 1}),
        None,
    )
    .await;
    assert_eq!(
        next_event(&mut voice.events).await,
        VoiceEvent::ClientsConnect(VoiceClientsConnect {
            user_ids: vec![UserId::new(7)]
        })
    );
    assert!(matches!(
        next_event(&mut voice.events).await,
        VoiceEvent::Speaking(VoiceSpeaking { user_id, ssrc: 99, .. }) if user_id == UserId::new(7)
    ));

    // Receiving: audio from user 7 (the same packet sent twice arrives only once)
    let cipher = FakeVoiceServer::cipher(&EncryptionMode::AeadAes256GcmRtpsize);
    let mut out = Outgoing::starting_at(cipher.clone(), 99, 100, 5000, 0);
    let packet = out.seal(b"opus!").unwrap();
    server.udp.send_to(&packet, client).await.unwrap();
    server.udp.send_to(&packet, client).await.unwrap();
    let packet = out.seal(b"next").unwrap();
    server.udp.send_to(&packet, client).await.unwrap();
    let VoiceEvent::Audio(a) = next_event(&mut voice.events).await else {
        panic!("not audio");
    };
    assert_eq!(a.user_id, Some(UserId::new(7)));
    assert_eq!((a.ssrc, a.sequence, a.timestamp), (99, 100, 5000));
    assert_eq!(a.opus, b"opus!");
    let VoiceEvent::Audio(a) = next_event(&mut voice.events).await else {
        panic!("not audio");
    };
    assert_eq!((a.sequence, a.opus.as_slice()), (101, b"next".as_slice()));

    // Sending: Speaking, then audio, then five silence frames and Speaking 0
    voice.handle.send_opus(vec![1, 2, 3]).await.unwrap();
    voice.handle.send_opus(vec![4, 5]).await.unwrap();
    let speaking = conn.expect(Op::Speaking).await;
    assert_eq!(speaking, json!({"speaking": 1, "ssrc": SSRC, "delay": 0}));
    let mut frames = Vec::new();
    let mut sequences = Vec::new();
    for _ in 0..7 {
        let (packet, _) = server.recv_udp().await;
        let Incoming::Audio(a) = open(&cipher, &packet).unwrap() else {
            panic!("not audio");
        };
        assert_eq!(a.ssrc, SSRC);
        sequences.push(a.sequence);
        frames.push(a.frame);
    }
    assert_eq!(frames[0], [1, 2, 3]);
    assert_eq!(frames[1], [4, 5]);
    for f in &frames[2..] {
        assert_eq!(f, &SILENCE_FRAME);
    }
    // The sequence advances by 1
    for w in sequences.windows(2) {
        assert_eq!(w[1], w[0].wrapping_add(1));
    }
    let stopped = conn.expect(Op::Speaking).await;
    assert_eq!(stopped["speaking"], 0);

    // The SSRC of a user who left is forgotten
    conn.send_json(Op::ClientDisconnect, json!({"user_id": "7"}), None)
        .await;
    assert_eq!(
        next_event(&mut voice.events).await,
        VoiceEvent::ClientDisconnect(VoiceClientDisconnect {
            user_id: UserId::new(7)
        })
    );
    let packet = out.seal(b"after").unwrap();
    server.udp.send_to(&packet, client).await.unwrap();
    let VoiceEvent::Audio(a) = next_event(&mut voice.events).await else {
        panic!("not audio");
    };
    assert_eq!(a.user_id, None);

    voice.handle.shutdown();
    assert_eq!(conn.wait_closed().await, Some(1000));
    join(voice).await.unwrap();
}

#[tokio::test]
async fn clear_drops_queued_frames() {
    let (server, mut conn, voice) = connect(0).await;
    let cipher = FakeVoiceServer::cipher(&EncryptionMode::AeadAes256GcmRtpsize);
    for i in 0..20u8 {
        voice.handle.send_opus(vec![i]).await.unwrap();
    }
    conn.expect(Op::Speaking).await;
    voice.handle.clear().await.unwrap();
    // After clearing, it stops with five silence frames (not all 20 are sent)
    let mut sent = 0;
    loop {
        let (packet, _) = server.recv_udp().await;
        let Incoming::Audio(a) = open(&cipher, &packet).unwrap() else {
            panic!("not audio");
        };
        if a.frame == SILENCE_FRAME {
            break;
        }
        sent += 1;
    }
    assert!(sent < 20, "sent {sent} frames");
    assert_eq!(conn.expect(Op::Speaking).await["speaking"], 0);
    voice.handle.shutdown();
}

#[tokio::test]
async fn resumes_after_a_resumable_close() {
    let (server, mut conn, mut voice) = connect(0).await;
    // A message with a sequence number
    conn.send_json(Op::ClientsConnect, json!({"user_ids": ["7"]}), Some(5))
        .await;
    next_event(&mut voice.events).await;
    conn.close(VoiceCloseCode::VoiceServerCrashed.value()).await;
    assert_eq!(
        next_event(&mut voice.events).await,
        VoiceEvent::Disconnected(VoiceDisconnected {
            code: Some(4015),
            resume: true
        })
    );

    let mut conn = server.accept().await;
    let resume = conn.hello().await;
    assert_eq!(
        resume,
        json!({"server_id": GUILD.to_string(), "session_id": "session-1", "token": "voice-token", "seq_ack": 5})
    );
    conn.send_json(Op::Resumed, json!(null), None).await;
    assert_eq!(next_event(&mut voice.events).await, VoiceEvent::Resumed);

    // The UDP socket and keys are reused
    voice.handle.send_opus(vec![9]).await.unwrap();
    conn.expect(Op::Speaking).await;
    let (packet, _) = server.recv_udp().await;
    let cipher = FakeVoiceServer::cipher(&EncryptionMode::AeadAes256GcmRtpsize);
    let Incoming::Audio(a) = open(&cipher, &packet).unwrap() else {
        panic!("not audio");
    };
    assert_eq!(a.frame, [9]);
    voice.handle.shutdown();
}

#[tokio::test]
async fn identifies_again_when_the_session_is_invalid() {
    let (server, mut conn, mut voice) = connect(0).await;
    conn.close(VoiceCloseCode::SessionNoLongerValid.value())
        .await;
    assert_eq!(
        next_event(&mut voice.events).await,
        VoiceEvent::Disconnected(VoiceDisconnected {
            code: Some(4006),
            resume: false
        })
    );
    let mut conn = server.accept().await;
    let identify = conn.handshake(&server, SSRC + 1, 0).await;
    assert_eq!(identify["session_id"], "session-1");
    assert!(matches!(
        next_event(&mut voice.events).await,
        VoiceEvent::Ready(VoiceSessionReady { ssrc, .. }) if ssrc == SSRC + 1
    ));
    voice.handle.shutdown();
}

#[tokio::test]
async fn stops_on_a_close_code_that_must_not_reconnect() {
    for code in [VoiceCloseCode::Disconnected, VoiceCloseCode::CallTerminated] {
        let (_server, mut conn, voice) = connect(0).await;
        conn.close(code.value()).await;
        let err = join(voice).await.unwrap_err();
        assert!(matches!(err, Error::Closed(c) if c == code), "{err:?}");
    }
}

#[tokio::test]
async fn gives_up_after_repeated_failures() {
    let server = FakeVoiceServer::new().await;
    let mut c = config(&server);
    c.timings.max_failures = 2;
    let voice = Voice::spawn(c);
    // All three times, close after Hello without answering Identify
    for _ in 0..3 {
        let mut conn = server.accept().await;
        conn.hello().await;
        conn.close(VoiceCloseCode::SessionNoLongerValid.value())
            .await;
    }
    let err = join(voice).await.unwrap_err();
    assert!(matches!(err, Error::Failed { attempts: 3, .. }), "{err:?}");
}

#[tokio::test]
async fn moves_to_a_new_server() {
    let (_old, mut conn, mut voice) = connect(0).await;
    let new = FakeVoiceServer::new().await;
    voice
        .handle
        .update_session("session-2", ChannelId::new(CHANNEL))
        .await
        .unwrap();
    voice
        .handle
        .update_server(Some(VoiceServer::new(&new.endpoint, "token-2")))
        .await
        .unwrap();
    assert_eq!(conn.wait_closed().await, Some(1000));
    let mut conn = new.accept().await;
    let identify = conn.handshake(&new, 77, 0).await;
    assert_eq!(identify["session_id"], "session-2");
    assert_eq!(identify["token"], "token-2");
    assert!(matches!(
        next_event(&mut voice.events).await,
        VoiceEvent::Ready(VoiceSessionReady { ssrc: 77, .. })
    ));
    voice.handle.shutdown();
}

#[tokio::test]
async fn drops_audio_until_dave_has_a_key() {
    let (server, mut conn, voice) = connect(1).await;
    let ClientMessage::Binary(DaveBinaryMessage::KeyPackage(_)) = conn.recv().await else {
        panic!("expected a key package");
    };

    voice.handle.send_opus(vec![1, 2, 3]).await.unwrap();
    assert_eq!(conn.expect(Op::Speaking).await["speaking"], 1);
    assert_eq!(conn.expect(Op::Speaking).await["speaking"], 0);
    // Speaking has stopped, so all ticks for this frame and its trailing silence have run.
    let mut packet = [0; 2048];
    let err = server.udp.try_recv_from(&mut packet).unwrap_err();
    assert_eq!(err.kind(), std::io::ErrorKind::WouldBlock);
    voice.handle.shutdown();
    join(voice).await.unwrap();
}

#[tokio::test]
async fn sends_audio_while_preparing_to_enable_dave() {
    let (server, mut conn, voice) = connect(0).await;
    conn.send_json(
        Op::DavePrepareEpoch,
        json!({"protocol_version": 1, "epoch": 1}),
        None,
    )
    .await;
    let ClientMessage::Binary(DaveBinaryMessage::KeyPackage(_)) = conn.recv().await else {
        panic!("expected a key package");
    };

    voice.handle.send_opus(vec![1, 2, 3]).await.unwrap();
    assert_eq!(conn.expect(Op::Speaking).await["speaking"], 1);
    let (packet, _) = server.recv_udp().await;
    let cipher = FakeVoiceServer::cipher(&EncryptionMode::AeadAes256GcmRtpsize);
    let Incoming::Audio(audio) = open(&cipher, &packet).unwrap() else {
        panic!("not audio");
    };
    assert_eq!(audio.frame, [1, 2, 3]);
    voice.handle.shutdown();
    join(voice).await.unwrap();
}

#[tokio::test]
async fn sends_a_dave_key_package_and_recovers_from_an_invalid_commit() {
    let (_server, mut conn, mut voice) = connect(1).await;
    // After Session Description, it sends a key package (op 26)
    let ClientMessage::Binary(DaveBinaryMessage::KeyPackage(kp)) = conn.recv().await else {
        panic!("expected a key package");
    };
    assert!(!kp.is_empty());
    assert!(matches!(
        wait_event(&mut voice.events, |e| matches!(
            e,
            VoiceEvent::DaveProtocolChanged(_)
        ))
        .await,
        VoiceEvent::DaveProtocolChanged(VoiceDaveProtocolChanged { version: 1, .. })
    ));

    // The external sender (op 25). The commit before joining the group (op 29) is skipped
    let sender = TestExternalSender::new(CHANNEL);
    conn.send_binary(&DaveBinaryMessage::ExternalSender(sender.package()))
        .await;
    conn.send_binary(&DaveBinaryMessage::AnnounceCommitTransition {
        transition_id: 3,
        commit: b"not for us".to_vec(),
    })
    .await;
    // An unprocessable welcome (op 30) -> reported with op 31, and the key package is resent
    conn.send_binary(&DaveBinaryMessage::Welcome {
        transition_id: 4,
        welcome: b"broken".to_vec(),
    })
    .await;
    let (op, d) = conn.next_json().await;
    assert_eq!(
        (op, d),
        (
            Op::DaveMlsInvalidCommitWelcome.value(),
            json!({"transition_id": 4})
        )
    );
    let ClientMessage::Binary(DaveBinaryMessage::KeyPackage(_)) = conn.recv().await else {
        panic!("expected a new key package");
    };

    // A transition announcement (op 21) is answered with ready (op 23)
    conn.send_json(
        Op::DavePrepareTransition,
        json!({"protocol_version": 0, "transition_id": 6}),
        None,
    )
    .await;
    assert_eq!(
        conn.next_json().await,
        (Op::DaveTransitionReady.value(), json!({"transition_id": 6}))
    );
    conn.send_json(Op::DaveExecuteTransition, json!({"transition_id": 6}), None)
        .await;
    assert!(matches!(
        wait_event(&mut voice.events, |e| matches!(
            e,
            VoiceEvent::DaveProtocolChanged(_)
        ))
        .await,
        VoiceEvent::DaveProtocolChanged(VoiceDaveProtocolChanged { version: 0, .. })
    ));
    voice.handle.shutdown();
}

#[tokio::test]
async fn stops_when_all_handles_are_dropped() {
    let (_server, mut conn, voice) = connect(0).await;
    let Voice { handle, task, .. } = voice;
    drop(handle);
    assert_eq!(conn.wait_closed().await, Some(1000));
    timeout(WAIT, task).await.unwrap().unwrap().unwrap();
}

/// Even if the server sends a bad heartbeat interval, it does not panic but reconnects.
#[tokio::test]
async fn reconnects_after_a_broken_heartbeat_interval() {
    let server = FakeVoiceServer::new().await;
    let mut voice = Voice::spawn(config(&server));
    let mut conn = server.accept().await;
    conn.send_json(
        Op::Hello,
        json!({"heartbeat_interval": 1e300, "v": 8}),
        None,
    )
    .await;
    assert_eq!(
        next_event(&mut voice.events).await,
        VoiceEvent::Disconnected(VoiceDisconnected {
            code: None,
            resume: false
        })
    );
    let mut conn = server.accept().await;
    conn.handshake(&server, SSRC, 0).await;
    assert!(matches!(
        next_event(&mut voice.events).await,
        VoiceEvent::Ready(_)
    ));
    voice.handle.shutdown();
    join(voice).await.unwrap();
}

/// Even if a Hello arriving mid-connection has a bad interval, it keeps the connection going.
#[tokio::test]
async fn keeps_connection_after_a_broken_mid_connection_hello() {
    let (_server, mut conn, mut voice) = connect(0).await;
    conn.send_json(
        Op::Hello,
        json!({"heartbeat_interval": 1e300, "v": 8}),
        None,
    )
    .await;
    conn.send_json(Op::ClientsConnect, json!({"user_ids": ["7"]}), None)
        .await;
    assert_eq!(
        next_event(&mut voice.events).await,
        VoiceEvent::ClientsConnect(VoiceClientsConnect {
            user_ids: vec![UserId::new(7)]
        })
    );
    voice.handle.shutdown();
    join(voice).await.unwrap();
}

/// When connections keep getting closed right after Session Description, the delay keeps growing.
#[tokio::test]
async fn backs_off_when_closed_right_after_connecting() {
    const UNIT: Duration = Duration::from_millis(200);
    let server = FakeVoiceServer::new().await;
    let mut c = config(&server);
    c.timings.backoff_unit = UNIT;
    c.timings.backoff_max = Duration::from_secs(10);
    c.timings.stable_after = Duration::from_secs(60);
    let mut voice = Voice::spawn(c);
    let mut conn = server.accept().await;
    for expected in [UNIT, UNIT * 2] {
        conn.handshake(&server, SSRC, 0).await;
        wait_event(&mut voice.events, |e| matches!(e, VoiceEvent::Ready(_))).await;
        conn.close(VoiceCloseCode::SessionNoLongerValid.value())
            .await;
        let closed_at = Instant::now();
        conn = server.accept().await;
        let waited = closed_at.elapsed();
        assert!(
            waited >= expected,
            "waited {waited:?}, expected {expected:?}"
        );
    }
    voice.handle.shutdown();
}

/// After `update_session`, even a resumable disconnect leads to Identify with a new session.
#[tokio::test]
async fn identifies_with_the_new_session_after_update_session() {
    let (server, mut conn, mut voice) = connect(0).await;
    voice
        .handle
        .update_session("session-2", ChannelId::new(CHANNEL))
        .await
        .unwrap();
    // Close only after the commands have been processed
    voice.handle.wait_commands_taken().await;
    conn.close(VoiceCloseCode::VoiceServerCrashed.value()).await;
    assert_eq!(
        next_event(&mut voice.events).await,
        VoiceEvent::Disconnected(VoiceDisconnected {
            code: Some(4015),
            resume: false
        })
    );
    let mut conn = server.accept().await;
    let identify = conn.handshake(&server, SSRC, 0).await;
    assert_eq!(identify["session_id"], "session-2");
    assert_eq!(identify["user_id"], ME.to_string());
    voice.handle.shutdown();
}
