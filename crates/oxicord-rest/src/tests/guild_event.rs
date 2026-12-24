//! Area: `guild_event` (invites, events, soundboard). Checked by sending to a fake HTTP server.

use oxicord_model::{self as model, GuildId, ScheduledEventId, SoundboardSoundId, UserId};

use super::*;
use crate::endpoints::{
    CreateGuildScheduledEvent, CreateGuildSoundboardSound, GetInviteTargetUsers, InviteResolve,
    ListGuildScheduledEventUsers,
};

#[tokio::test]
async fn resolves_an_invite_with_query() {
    let server = Server::start(vec![reply("200 OK", r#"{"type":0,"code":"a/b c"}"#)]).await;
    let request = InviteResolve::new("a/b c")
        .with_counts(true)
        .guild_scheduled_event_id(ScheduledEventId::new(42));
    let invite = send(&rest(&server.base), &request).await.unwrap();
    assert_eq!(invite.code, "a/b c");

    let head = &server.requests().await[0];
    // `/` and spaces in the code are encoded so they do not act as path separators
    assert!(
        head.starts_with(
            "get /invites/a%2fb%20c?with_counts=true&guild_scheduled_event_id=42 http/1.1"
        ),
        "{head}"
    );
}

#[tokio::test]
async fn reads_invite_target_users_as_csv() {
    let server = Server::start(vec![
        reply("200 OK", "user_id\n1\n2\n").header("content-type", "text/csv"),
    ])
    .await;
    let csv = send(&rest(&server.base), &GetInviteTargetUsers::new("abc"))
        .await
        .unwrap();
    assert_eq!(csv.content_type.as_deref(), Some("text/csv"));
    assert_eq!(csv.bytes, b"user_id\n1\n2\n");

    let head = &server.requests().await[0];
    assert!(
        head.contains("/invites/abc/target-users http/1.1"),
        "{head}"
    );
}

const EVENT: &str = r#"{
    "id": "10", "guild_id": "1", "channel_id": "2", "creator_id": null,
    "name": "event", "description": null,
    "scheduled_start_time": "2026-01-01T00:00:00+00:00", "scheduled_end_time": null,
    "privacy_level": 2, "status": 1, "entity_type": 2, "entity_id": null,
    "image": null, "recurrence_rule": null
}"#;

#[tokio::test]
async fn creates_a_scheduled_event_with_reason() {
    let server = Server::start(vec![reply("200 OK", EVENT)]).await;
    let body = serde_json::from_value(json!({
        "name": "event",
        "privacy_level": 2,
        "scheduled_start_time": "2026-01-01T00:00:00+00:00",
        "entity_type": 2,
        "channel_id": "2",
    }))
    .unwrap();
    let request = CreateGuildScheduledEvent::new(GuildId::new(1), body).reason("定例会");
    let event = send(&rest(&server.base), &request).await.unwrap();
    assert_eq!(event.id, ScheduledEventId::new(10));

    let (head, body) = server.requests_with_bodies().await.remove(0);
    assert!(
        head.starts_with("post /guilds/1/scheduled-events http/1.1"),
        "{head}"
    );
    assert!(
        head.contains("x-audit-log-reason: %e5%ae%9a%e4%be%8b%e4%bc%9a\r\n"),
        "{head}"
    );
    let sent: Value = serde_json::from_slice(&body).unwrap();
    assert_eq!(sent["name"], "event");
    assert_eq!(sent["channel_id"], "2");
    assert!(sent.get("scheduled_end_time").is_none(), "{sent}");
}

#[tokio::test]
async fn pages_scheduled_event_users() {
    let server = Server::start(vec![reply(
        "200 OK",
        r#"[{"guild_scheduled_event_id":"10","user_id":"5","response":1}]"#,
    )])
    .await;
    let request = ListGuildScheduledEventUsers::new(GuildId::new(1), ScheduledEventId::new(10))
        .with_member(true)
        .limit(50)
        .after(UserId::new(4));
    let users = send(&rest(&server.base), &request).await.unwrap();
    assert_eq!(users[0].user_id, UserId::new(5));

    let head = &server.requests().await[0];
    assert!(
        head.contains(
            "/guilds/1/scheduled-events/10/users?with_member=true&limit=50&after=4 http/1.1"
        ),
        "{head}"
    );
}

#[tokio::test]
async fn creates_a_soundboard_sound() {
    let server = Server::start(vec![reply(
        "201 Created",
        r#"{"name":"ding","sound_id":"7","volume":0.5,"emoji_id":null,"emoji_name":"🔔","guild_id":"1"}"#,
    )])
    .await;
    let body = model::CreateSoundboardSound {
        name: "ding".into(),
        sound: "data:audio/ogg;base64,AAAA".into(),
        volume: Some(0.5),
        emoji_name: Some("🔔".into()),
        ..Default::default()
    };
    let request = CreateGuildSoundboardSound::new(GuildId::new(1), body);
    let sound = send(&rest(&server.base), &request).await.unwrap();
    assert_eq!(sound.sound_id, SoundboardSoundId::new(7));
    assert!(sound.available);

    let (head, body) = server.requests_with_bodies().await.remove(0);
    assert!(
        head.contains("/guilds/1/soundboard-sounds http/1.1"),
        "{head}"
    );
    assert!(!head.contains("x-audit-log-reason"), "{head}");
    let sent: Value = serde_json::from_slice(&body).unwrap();
    assert_eq!(
        sent,
        json!({
            "name": "ding",
            "sound": "data:audio/ogg;base64,AAAA",
            "volume": 0.5,
            "emoji_name": "🔔",
        })
    );
}
