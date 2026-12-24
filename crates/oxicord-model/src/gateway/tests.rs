//! The examples from the official docs (developers/events/gateway-events.mdx), and real shapes modeled on them,
//! can be read and written in the shape for sending.

use serde_json::{Value, json};

use super::*;
use crate::test_util::decode;
use crate::{
    ApplicationId, ChannelId, ChannelType, GuildId, Known, Nullable, ReactionType,
    SoundboardSoundId, UserId,
};

fn event(name: &str, data: Value) -> DispatchEvent {
    let event = DispatchEvent::from_value(name, data).unwrap();
    assert!(event.is_known(), "{name}");
    assert_eq!(event.name().as_str(), name);
    event
}

#[test]
fn decodes_documented_identify() {
    // Example Identify (comments removed)
    let identify: Identify = decode(json!({
        "token": "my_token",
        "properties": {"os": "linux", "browser": "disco", "device": "disco"},
        "compress": true,
        "large_threshold": 250,
        "shard": [0, 1],
        "presence": {
            "activities": [{"name": "Cards Against Humanity", "type": 0}],
            "status": "dnd",
            "since": 91_879_201,
            "afk": false
        },
        "intents": 5
    }));
    assert_eq!(identify.token.expose(), "my_token");
    assert_eq!(identify.properties.os, "linux");
    assert_eq!(identify.compress, Some(true));
    assert_eq!(identify.large_threshold, Some(250));
    assert_eq!(identify.shard, Some([0, 1]));
    assert_eq!(
        identify.intents,
        Intents::GUILDS | Intents::GUILD_MODERATION
    );
    let presence = identify.presence.as_ref().unwrap();
    assert_eq!(presence.status, Status::Dnd);
    assert_eq!(presence.since, Some(91_879_201));
    assert_eq!(presence.activities[0].kind, ActivityKind::Playing);
    // The token does not appear in Debug
    assert!(!format!("{identify:?}").contains("my_token"));
    assert_eq!(Identify::OPCODE, Opcode::Identify);
}

#[test]
fn encodes_minimal_identify() {
    let identify = Identify::new(
        "Bot my_token",
        Intents::GUILDS | Intents::GUILD_MESSAGES,
        ConnectionProperties {
            os: "linux".into(),
            browser: "my_library".into(),
            device: "my_library".into(),
        },
    );
    // The same contents as the Example Identify Payload (developers/events/gateway.mdx)
    assert_eq!(
        serde_json::to_value(&identify).unwrap(),
        json!({
            "token": "my_token",
            "intents": 513,
            "properties": {"os": "linux", "browser": "my_library", "device": "my_library"}
        })
    );
}

#[test]
fn decodes_documented_resume_and_heartbeat() {
    let resume: Resume = decode(json!({
        "token": "randomstring",
        "session_id": "evenmorerandomstring",
        "seq": 1337
    }));
    assert_eq!(resume.session_id, "evenmorerandomstring");
    assert_eq!(resume.seq, 1337);
    assert!(!format!("{resume:?}").contains("\"randomstring\""));
    assert_eq!(Resume::OPCODE, Opcode::Resume);

    let hb: Heartbeat = decode(json!(251));
    assert_eq!(hb, Heartbeat(Some(251)));
    assert_eq!(serde_json::to_string(&Heartbeat(None)).unwrap(), "null");
    assert_eq!(Heartbeat::OPCODE, Opcode::Heartbeat);
}

#[test]
fn decodes_documented_requests() {
    let members: RequestGuildMembers = decode(json!({
        "guild_id": "41771983444115456",
        "query": "",
        "limit": 0
    }));
    assert_eq!(members.query.as_deref(), Some(""));
    assert_eq!(members.user_ids, None);
    // user_ids may also be a single ID
    let one: RequestGuildMembers = decode(json!({
        "guild_id": "1", "limit": 0, "user_ids": "2"
    }));
    assert_eq!(one.user_ids, Some(vec![UserId::new(2)]));
    assert_eq!(
        serde_json::to_value(&one).unwrap(),
        json!({"guild_id": "1", "limit": 0, "user_ids": ["2"]})
    );

    let sounds: RequestSoundboardSounds = decode(json!({
        "guild_ids": ["613425648685547541", "81384788765712384"]
    }));
    assert_eq!(sounds.guild_ids.len(), 2);
    assert_eq!(RequestSoundboardSounds::OPCODE.value(), 31);

    let info: RequestChannelInfo = decode(json!({
        "guild_id": "613425648685547541",
        "fields": ["status", "voice_start_time"]
    }));
    assert_eq!(
        info.fields,
        vec![ChannelInfoField::Status, ChannelInfoField::VoiceStartTime]
    );
    assert_eq!(RequestChannelInfo::OPCODE.value(), 43);
}

#[test]
fn decodes_documented_voice_state_update() {
    let update: GatewayVoiceStateUpdate = decode(json!({
        "guild_id": "41771983423143937",
        "channel_id": "127121515262115840",
        "self_mute": false,
        "self_deaf": false
    }));
    assert_eq!(
        update.channel_id,
        Some(ChannelId::new(127_121_515_262_115_840))
    );
    // Leaving is sent with channel_id set to null
    let leave = GatewayVoiceStateUpdate {
        channel_id: None,
        ..update
    };
    assert_eq!(
        serde_json::to_value(leave).unwrap()["channel_id"],
        Value::Null
    );
    assert_eq!(GatewayVoiceStateUpdate::OPCODE, Opcode::VoiceStateUpdate);
}

#[test]
fn decodes_documented_presence_update_command() {
    let presence: UpdatePresence = decode(json!({
        "since": 91_879_201,
        "activities": [{"name": "Save the Oxford Comma", "type": 0}],
        "status": "online",
        "afk": false
    }));
    assert_eq!(presence.status, Status::Online);
    assert_eq!(presence.activities[0].name, "Save the Oxford Comma");
    assert_eq!(UpdatePresence::OPCODE, Opcode::PresenceUpdate);
    assert_eq!(
        serde_json::to_value(UpdatePresence::status(Status::Idle).activity(Activity::custom("x")))
            .unwrap(),
        json!({
            "since": null,
            "activities": [{"name": "Custom Status", "type": 4, "state": "x"}],
            "status": "idle",
            "afk": false
        })
    );
}

#[test]
fn decodes_documented_hello() {
    let hello: Hello = decode(json!({"heartbeat_interval": 45000}));
    assert_eq!(hello.heartbeat_interval, 45000);
    assert_eq!(Opcode::from(10), Opcode::Hello);
    assert_eq!(Opcode::from(7), Opcode::Reconnect);
    // The d of Invalid Session is a bool
    assert!(!decode::<bool>(json!(false)));
}

#[test]
fn decodes_ready() {
    let e = event(
        "READY",
        json!({
            "v": 10,
            "user": {"id": "1", "username": "oxicord", "discriminator": "0", "global_name": null,
                     "avatar": null, "bot": true, "verified": true, "email": null,
                     "mfa_enabled": false, "flags": 0},
            "guilds": [{"id": "2", "unavailable": true}],
            "session_id": "abc",
            "resume_gateway_url": "wss://gateway-us-east1-b.discord.gg",
            "shard": [0, 1],
            "application": {"id": "3", "flags": 565248, "flags_new": "565248"},
            "private_channels": [],
            "_trace": ["x"]
        }),
    );
    let DispatchEvent::Ready(ready) = e else {
        panic!("{e:?}")
    };
    assert_eq!(ready.version, 10);
    assert!(ready.user.bot);
    assert_eq!(
        ready.guilds,
        vec![UnavailableGuild {
            id: GuildId::new(2),
            unavailable: true
        }]
    );
    assert_eq!(ready.session_id, "abc");
    assert_eq!(ready.shard, Some([0, 1]));
    assert_eq!(ready.application.id, ApplicationId::new(3));
    assert_eq!(ready.application.all_flags().bits(), 565_248);
}

#[test]
fn decodes_guild_create_with_extra_fields() {
    let e = event(
        "GUILD_CREATE",
        serde_json::from_str(
            r#"{
            "id": "1", "name": "oxicord", "icon": null, "splash": null, "discovery_splash": null,
            "owner_id": "2", "afk_channel_id": null, "afk_timeout": 300,
            "verification_level": 1, "default_message_notifications": 1,
            "explicit_content_filter": 2, "roles": [], "emojis": [], "features": [],
            "mfa_level": 0, "application_id": null, "system_channel_id": null,
            "system_channel_flags": 0, "rules_channel_id": null, "vanity_url_code": null,
            "description": null, "banner": null, "premium_tier": 0, "preferred_locale": "ja",
            "public_updates_channel_id": null, "nsfw_level": 0,
            "safety_alerts_channel_id": null, "incidents_data": null,
            "joined_at": "2024-01-01T00:00:00.000000+00:00",
            "large": false,
            "unavailable": false,
            "member_count": 2,
            "voice_states": [{
                "user_id": "2", "channel_id": "5", "session_id": "s", "deaf": false,
                "mute": false, "self_deaf": false, "self_mute": true, "self_video": false,
                "suppress": false, "request_to_speak_timestamp": null
            }],
            "members": [{
                "user": {"id": "2", "username": "a", "discriminator": "0",
                         "global_name": null, "avatar": null},
                "roles": [], "joined_at": "2024-01-01T00:00:00+00:00", "deaf": false,
                "mute": false, "flags": 0
            }],
            "channels": [{"id": "5", "type": 2, "name": "VC", "position": 0,
                          "bitrate": 64000, "user_limit": 0}],
            "threads": [{"id": "6", "type": 11, "parent_id": "4", "name": "t",
                         "thread_metadata": {"archived": false, "auto_archive_duration": 1440,
                                             "archive_timestamp": "2024-01-01T00:00:00+00:00",
                                             "locked": false}}],
            "presences": [{"user": {"id": "2"}, "status": "online",
                           "client_status": {"desktop": "online"}, "activities": []}],
            "stage_instances": [],
            "guild_scheduled_events": [],
            "soundboard_sounds": []
        }"#,
        )
        .unwrap(),
    );
    let DispatchEvent::GuildCreate(GuildCreate::Available(guild)) = e else {
        panic!("{e:?}")
    };
    assert_eq!(guild.member_count, Some(2));
    assert!(guild.joined_at.is_some());
    assert_eq!(guild.voice_states[0].guild_id, None);
    assert!(guild.voice_states[0].self_mute);
    assert_eq!(guild.members[0].user.as_ref().unwrap().username, "a");
    assert_eq!(guild.channels[0].kind, ChannelType::GuildVoice);
    assert_eq!(guild.threads[0].kind, ChannelType::PublicThread);
    assert_eq!(guild.presences[0].guild_id, None);
    assert_eq!(guild.presences[0].status, Some(Status::Online));

    // A guild unavailable due to an outage
    let e = event("GUILD_CREATE", json!({"id": "1", "unavailable": true}));
    assert_eq!(
        e,
        DispatchEvent::GuildCreate(GuildCreate::Unavailable(UnavailableGuild {
            id: GuildId::new(1),
            unavailable: true
        }))
    );
    // Left (no unavailable)
    let e = event("GUILD_DELETE", json!({"id": "1"}));
    assert_eq!(
        e,
        DispatchEvent::GuildDelete(UnavailableGuild {
            id: GuildId::new(1),
            unavailable: false
        })
    );
}

#[test]
fn decodes_message_create() {
    let e = event(
        "MESSAGE_CREATE",
        json!({
            "id": "10", "channel_id": "5", "guild_id": "1", "channel_type": 0,
            "author": {"id": "2", "username": "a", "discriminator": "0", "global_name": null,
                       "avatar": null},
            "member": {"roles": [], "joined_at": "2024-01-01T00:00:00+00:00", "deaf": false,
                       "mute": false, "flags": 0},
            "content": "<@3> こんにちは", "timestamp": "2024-01-01T00:00:00+00:00",
            "edited_timestamp": null, "tts": false, "mention_everyone": false,
            "mentions": [{"id": "3", "username": "b", "discriminator": "0",
                          "global_name": null, "avatar": null,
                          "member": {"roles": [], "joined_at": "2024-01-01T00:00:00+00:00",
                                     "deaf": false, "mute": false, "flags": 0}}],
            "mention_roles": [], "attachments": [], "embeds": [], "pinned": false, "type": 0,
            "flags": 0, "components": []
        }),
    );
    let DispatchEvent::MessageCreate(message) = e else {
        panic!("{e:?}")
    };
    assert_eq!(message.guild_id, Some(GuildId::new(1)));
    assert_eq!(message.channel_type, Some(ChannelType::GuildText));
    assert!(message.member.is_some());
    assert_eq!(message.mentions[0].user.username, "b");
    assert!(message.mentions[0].member.is_some());
}

#[test]
fn decodes_message_reaction_add_and_remove() {
    let e = event(
        "MESSAGE_REACTION_ADD",
        json!({
            "user_id": "2", "channel_id": "5", "message_id": "10", "guild_id": "1",
            "member": {"user": {"id": "2", "username": "a", "discriminator": "0",
                                "global_name": null, "avatar": null},
                       "roles": [], "joined_at": "2024-01-01T00:00:00+00:00", "deaf": false,
                       "mute": false, "flags": 0},
            "emoji": {"id": null, "name": "🔥"},
            "message_author_id": "3",
            "burst": true,
            "burst_colors": ["#ff0000"],
            "type": 1
        }),
    );
    let DispatchEvent::MessageReactionAdd(reaction) = e else {
        panic!("{e:?}")
    };
    assert_eq!(reaction.emoji.name.as_deref(), Some("🔥"));
    assert_eq!(reaction.kind, ReactionType::Burst);
    assert_eq!(reaction.burst_colors, vec!["#ff0000".to_owned()]);
    assert_eq!(reaction.message_author_id, Some(UserId::new(3)));

    let e = event(
        "MESSAGE_REACTION_REMOVE",
        json!({
            "user_id": "2", "channel_id": "5", "message_id": "10",
            "emoji": {"id": "7", "name": "x", "animated": true}, "burst": false, "type": 0
        }),
    );
    let DispatchEvent::MessageReactionRemove(reaction) = e else {
        panic!("{e:?}")
    };
    assert!(reaction.member.is_none());
    assert!(reaction.emoji.animated);
}

#[test]
fn decodes_typing_start() {
    let e = event(
        "TYPING_START",
        json!({"channel_id": "5", "guild_id": "1", "user_id": "2", "timestamp": 1_700_000_000,
               "member": {"user": {"id": "2", "username": "a", "discriminator": "0",
                                   "global_name": null, "avatar": null},
                          "roles": [], "joined_at": "2024-01-01T00:00:00+00:00",
                          "deaf": false, "mute": false, "flags": 0}}),
    );
    let DispatchEvent::TypingStart(typing) = e else {
        panic!("{e:?}")
    };
    assert_eq!(typing.timestamp, 1_700_000_000);
    assert!(typing.member.is_some());
}

#[test]
fn decodes_guild_members_chunk() {
    let e = event(
        "GUILD_MEMBERS_CHUNK",
        json!({
            "guild_id": "1",
            "members": [{"user": {"id": "2", "username": "a", "discriminator": "0",
                                  "global_name": null, "avatar": null},
                         "roles": [], "joined_at": "2024-01-01T00:00:00+00:00",
                         "deaf": false, "mute": false, "flags": 0}],
            "chunk_index": 0,
            "chunk_count": 1,
            "not_found": ["9"],
            "presences": [{"user": {"id": "2"}, "status": "idle", "activities": [],
                           "client_status": {"mobile": "idle"}}],
            "nonce": "n"
        }),
    );
    let DispatchEvent::GuildMembersChunk(chunk) = e else {
        panic!("{e:?}")
    };
    assert_eq!(chunk.members.len(), 1);
    assert_eq!(chunk.not_found, vec![UserId::new(9)]);
    assert_eq!(chunk.presences[0].client_status.mobile, Some(Status::Idle));
    assert_eq!(chunk.nonce.as_deref(), Some("n"));
}

#[test]
fn decodes_thread_events() {
    let e = event(
        "THREAD_LIST_SYNC",
        json!({
            "guild_id": "1",
            "channel_ids": ["4"],
            "threads": [{"id": "6", "type": 11, "guild_id": "1", "parent_id": "4", "name": "t"}],
            "members": [{"id": "6", "user_id": "2", "join_timestamp": "2024-01-01T00:00:00+00:00",
                         "flags": 1}]
        }),
    );
    let DispatchEvent::ThreadListSync(sync) = e else {
        panic!("{e:?}")
    };
    assert_eq!(sync.channel_ids, Some(vec![ChannelId::new(4)]));
    assert_eq!(sync.members[0].id, Some(ChannelId::new(6)));

    let e = event(
        "THREAD_MEMBERS_UPDATE",
        json!({
            "id": "6", "guild_id": "1", "member_count": 2,
            "added_members": [{
                "id": "6", "user_id": "3", "join_timestamp": "2024-01-01T00:00:00+00:00",
                "flags": 0,
                "member": {"user": {"id": "3", "username": "b", "discriminator": "0",
                                    "global_name": null, "avatar": null},
                           "roles": [], "joined_at": "2024-01-01T00:00:00+00:00",
                           "deaf": false, "mute": false, "flags": 0},
                "presence": null
            }],
            "removed_member_ids": ["4"]
        }),
    );
    let DispatchEvent::ThreadMembersUpdate(update) = e else {
        panic!("{e:?}")
    };
    assert!(update.added_members[0].member.is_some());
    assert!(update.added_members[0].presence.is_none());
    assert_eq!(update.removed_member_ids, vec![UserId::new(4)]);

    let e = event(
        "THREAD_MEMBER_UPDATE",
        json!({"id": "6", "user_id": "2", "join_timestamp": "2024-01-01T00:00:00+00:00",
               "flags": 0, "guild_id": "1"}),
    );
    let DispatchEvent::ThreadMemberUpdate(member) = e else {
        panic!("{e:?}")
    };
    assert_eq!(member.guild_id, Some(GuildId::new(1)));
}

#[test]
fn decodes_documented_voice_server_update() {
    let e = event(
        "VOICE_SERVER_UPDATE",
        json!({
            "token": "my_token",
            "guild_id": "41771983423143937",
            "endpoint": "sweetwater-12345.discord.media:2048"
        }),
    );
    let DispatchEvent::VoiceServerUpdate(update) = e else {
        panic!("{e:?}")
    };
    assert_eq!(update.token.expose(), "my_token");
    assert_eq!(
        update.endpoint.as_deref(),
        Some("sweetwater-12345.discord.media:2048")
    );
    assert!(!format!("{update:?}").contains("my_token"));

    // endpoint is null: the voice server is being reallocated
    let update: VoiceServerUpdate =
        decode(json!({"token": "t", "guild_id": "1", "endpoint": null}));
    assert_eq!(update.endpoint, None);
}

#[test]
fn decodes_voice_channel_events() {
    let e = event(
        "VOICE_CHANNEL_STATUS_UPDATE",
        json!({"id": "5", "guild_id": "1", "status": null}),
    );
    let DispatchEvent::VoiceChannelStatusUpdate(info) = e else {
        panic!("{e:?}")
    };
    assert_eq!(info.status, Nullable::Null);
    assert_eq!(info.voice_start_time, Nullable::Absent);

    let e = event(
        "CHANNEL_INFO",
        json!({"guild_id": "1", "channels": [{"id": "5", "status": "雑談", "voice_start_time": 1_700_000_000}]}),
    );
    let DispatchEvent::ChannelInfo(info) = e else {
        panic!("{e:?}")
    };
    assert_eq!(info.channels[0].status, Nullable::Value("雑談".into()));
    assert_eq!(
        info.channels[0].voice_start_time,
        Nullable::Value(1_700_000_000)
    );

    let e = event(
        "VOICE_CHANNEL_EFFECT_SEND",
        json!({"channel_id": "5", "guild_id": "1", "user_id": "2",
               "emoji": {"id": null, "name": "🎉", "animated": false},
               "animation_type": 1, "animation_id": 3, "sound_id": 1, "sound_volume": 0.5}),
    );
    let DispatchEvent::VoiceChannelEffectSend(effect) = e else {
        panic!("{e:?}")
    };
    assert_eq!(
        effect.animation_type,
        Some(VoiceChannelEffectAnimationType::Basic)
    );
    // Default sound IDs arrive as numbers
    assert_eq!(effect.sound_id, Some(SoundboardSoundId::new(1)));
}

#[test]
fn decodes_documented_activities() {
    // Example Activity
    let activity: Activity = decode(json!({
        "details": "24H RL Stream for Charity",
        "state": "Rocket League",
        "name": "Twitch",
        "type": 1,
        "url": "https://www.twitch.tv/discord"
    }));
    assert_eq!(activity.kind, ActivityKind::Streaming);
    assert_eq!(
        activity.url.as_deref(),
        Some("https://www.twitch.tv/discord")
    );

    // Example Activity with Rich Presence
    let activity: Activity = decode(json!({
        "name": "Rocket League",
        "type": 0,
        "application_id": "379286085710381999",
        "state": "In a Match",
        "details": "Ranked Duos: 2-1",
        "timestamps": {"start": 15_112_000_660_000_u64},
        "party": {"id": "9dd6594e-81b3-49f6-a6b5-a679e6a060d3", "size": [2, 2]},
        "assets": {
            "large_image": "351371005538729000",
            "large_text": "DFH Stadium",
            "small_image": "351371005538729111",
            "small_text": "Silver III"
        },
        "secrets": {
            "join": "025ed05c71f639de8bfaa0d679d7c94b2fdce12f",
            "spectate": "e7eb30d2ee025ed05c71ea495f770b76454ee4e0",
            "match": "4b2fdce12f639de8bfa7e3591b71a0d679d7c93f"
        }
    }));
    assert_eq!(
        activity.application_id,
        Some(ApplicationId::new(379_286_085_710_381_999))
    );
    assert_eq!(activity.timestamps.unwrap().start, Some(15_112_000_660_000));
    assert_eq!(activity.party.unwrap().size, Some([2, 2]));
    assert_eq!(
        activity.assets.unwrap().small_text.as_deref(),
        Some("Silver III")
    );
    let secrets = activity.secrets.unwrap();
    assert_eq!(
        secrets.match_.as_ref().map(ActivitySecret::expose),
        Some("4b2fdce12f639de8bfa7e3591b71a0d679d7c93f")
    );
    assert!(!format!("{secrets:?}").contains("4b2fdce1"));
}

#[test]
fn decodes_presence_update() {
    let e = event(
        "PRESENCE_UPDATE",
        json!({
            "user": {"id": "2", "username": "a", "avatar": null},
            "guild_id": "1",
            "status": "dnd",
            "activities": [{"name": "Custom Status", "type": 4, "state": "作業中",
                            "emoji": {"name": "💻"}, "created_at": 1_700_000_000_000_u64},
                           {"name": "Spotify", "type": 2, "flags": 48, "created_at": 1,
                            "buttons": ["Play on Spotify"],
                            "status_display_type": 1}],
            "client_status": {"desktop": "dnd", "mobile": "idle"}
        }),
    );
    let DispatchEvent::PresenceUpdate(presence) = e else {
        panic!("{e:?}")
    };
    assert_eq!(presence.status, Some(Status::Dnd));
    assert_eq!(
        presence.activities[0]
            .emoji
            .as_ref()
            .unwrap()
            .name
            .as_deref(),
        Some("💻")
    );
    let spotify = &presence.activities[1];
    assert!(
        spotify
            .flags
            .unwrap()
            .contains(ActivityFlags::SYNC | ActivityFlags::PLAY)
    );
    assert_eq!(spotify.buttons[0].label, "Play on Spotify");
    assert_eq!(spotify.status_display_type, Some(StatusDisplayType::State));
    assert_eq!(presence.client_status.mobile, Some(Status::Idle));
    // user may be partial. If it has a username, it can be read as a User
    assert_eq!(presence.user.to_user().unwrap().username, "a");
}

#[test]
fn decodes_rate_limited() {
    let e = event(
        "RATE_LIMITED",
        json!({"opcode": 8, "retry_after": 23.5,
               "meta": {"guild_id": "1", "nonce": "n"}}),
    );
    let DispatchEvent::RateLimited(limited) = e else {
        panic!("{e:?}")
    };
    assert_eq!(limited.opcode, Opcode::RequestGuildMembers);
    assert!((limited.retry_after - 23.5).abs() < f64::EPSILON);
    assert_eq!(
        limited.meta,
        RateLimitMetadata::RequestGuildMembers(RequestGuildMembersRateLimit {
            guild_id: GuildId::new(1),
            nonce: Some("n".into())
        })
    );
    // The meta of an unknown op code is kept as-is
    let other: RateLimited = decode(json!({"opcode": 99, "retry_after": 1.0, "meta": {"x": 1}}));
    assert_eq!(other.meta, RateLimitMetadata::Unknown(json!({"x": 1})));
    assert_eq!(
        serde_json::to_value(&other).unwrap(),
        json!({"opcode": 99, "retry_after": 1.0, "meta": {"x": 1}})
    );
}

#[test]
fn decodes_small_events() {
    let e = event(
        "GUILD_BAN_ADD",
        json!({"guild_id": "1", "user": {"id": "2", "username": "a", "discriminator": "0",
                                         "global_name": null, "avatar": null}}),
    );
    assert!(matches!(e, DispatchEvent::GuildBanAdd(_)));
    let e = event(
        "MESSAGE_POLL_VOTE_ADD",
        json!({"user_id": "2", "channel_id": "5", "message_id": "10", "guild_id": "1",
               "answer_id": 1}),
    );
    assert!(matches!(e, DispatchEvent::MessagePollVoteAdd(v) if v.answer_id == 1));
    let e = event(
        "MESSAGE_DELETE_BULK",
        json!({"ids": ["10", "11"], "channel_id": "5"}),
    );
    assert!(matches!(e, DispatchEvent::MessageDeleteBulk(d) if d.ids.len() == 2));
    let e = event(
        "INVITE_CREATE",
        json!({"channel_id": "5", "code": "abc", "created_at": "2024-01-01T00:00:00+00:00",
               "guild_id": "1", "max_age": 0, "max_uses": 0, "temporary": false, "uses": 0,
               "expires_at": null}),
    );
    assert!(matches!(e, DispatchEvent::InviteCreate(i) if i.code == "abc"));
    let e = event(
        "GUILD_MEMBER_ADD",
        json!({"guild_id": "1",
               "user": {"id": "2", "username": "a", "discriminator": "0",
                        "global_name": null, "avatar": null},
               "roles": [], "joined_at": "2024-01-01T00:00:00+00:00", "deaf": false,
               "mute": false, "flags": 0, "pending": true}),
    );
    assert!(matches!(e, DispatchEvent::GuildMemberAdd(m) if m.guild_id == Some(GuildId::new(1))));
}
