//! Tests for the server settings types (scheduled events, widgets, welcome screens, onboarding,
//! templates, soundboard, stages).

use serde_json::json;

use crate::{
    ChannelId, ChannelType, EditScheduledEvent, EditSoundboardSound, EditWelcomeScreen,
    GuildTemplate, Locale, Nullable, Onboarding, OnboardingPromptType, RecurrenceFrequency,
    RecurrenceNWeekday, RecurrenceWeekday, RoleId, ScheduledEvent, ScheduledEventEntityType,
    ScheduledEventId, ScheduledEventPrivacyLevel, ScheduledEventStatus, SoundboardSound,
    StageInstance, StagePrivacyLevel, WelcomeScreen, Widget, WidgetDiscriminator, WidgetSettings,
    WidgetStyle,
};

#[test]
fn decodes_scheduled_event_with_recurrence() {
    let event: ScheduledEvent = serde_json::from_value(json!({
        "id": "1000000000000000001",
        "guild_id": "613425648685547541",
        "channel_id": null,
        "creator_id": "423457898095789043",
        "creator": {
            "id": "423457898095789043",
            "username": "host",
            "discriminator": "0",
            "global_name": null,
            "avatar": null
        },
        "name": "Monthly meetup",
        "description": "On the fourth Wednesday",
        "scheduled_start_time": "2026-01-28T19:00:00+00:00",
        "scheduled_end_time": "2026-01-28T21:00:00+00:00",
        "privacy_level": 2,
        "status": 1,
        "entity_type": 3,
        "entity_id": null,
        "entity_metadata": {"location": "Community hall"},
        "user_count": 12,
        "image": null,
        "recurrence_rule": {
            "start": "2026-01-28T19:00:00+00:00",
            "end": null,
            "frequency": 1,
            "interval": 1,
            "by_weekday": null,
            "by_n_weekday": [{"n": 4, "day": 2}],
            "by_month": null,
            "by_month_day": null,
            "by_year_day": null,
            "count": null
        },
        "guild_scheduled_event_exceptions": [{
            "event_id": "1000000000000000001",
            "event_exception_id": "1000000000000000002",
            "scheduled_start_time": null,
            "scheduled_end_time": null,
            "is_canceled": true
        }]
    }))
    .unwrap();
    assert_eq!(event.entity_type, ScheduledEventEntityType::External);
    assert_eq!(event.status, ScheduledEventStatus::Scheduled);
    assert_eq!(event.privacy_level, ScheduledEventPrivacyLevel::GuildOnly);
    assert_eq!(
        event.entity_metadata.unwrap().location.as_deref(),
        Some("Community hall")
    );
    let rule = event.recurrence_rule.unwrap();
    assert_eq!(rule.frequency, RecurrenceFrequency::Monthly);
    assert_eq!(
        rule.by_n_weekday.unwrap(),
        vec![RecurrenceNWeekday {
            n: 4,
            day: RecurrenceWeekday::Wednesday
        }]
    );
    assert!(event.guild_scheduled_event_exceptions[0].is_canceled);
    assert_eq!(event.creator.unwrap().username, "host");

    // When editing: sending null clears it, not sending leaves it unchanged
    let edit = EditScheduledEvent {
        channel_id: Nullable::Null,
        entity_type: Some(ScheduledEventEntityType::External),
        recurrence_rule: Nullable::Null,
        ..EditScheduledEvent::default()
    };
    assert_eq!(
        serde_json::to_value(&edit).unwrap(),
        json!({"channel_id": null, "entity_type": 3, "recurrence_rule": null})
    );
}

#[test]
fn decodes_widget() {
    // The example from the official docs
    let widget: Widget = serde_json::from_value(json!({
        "id": "290926798626999250",
        "name": "Test Server",
        "instant_invite": "https://discord.com/invite/abcdefg",
        "channels": [
            {"id": "705216630279993882", "name": "elephant", "position": 2},
            {"id": "669583461748992190", "name": "groovy-music", "position": 1}
        ],
        "members": [{
            "id": "0",
            "username": "1234",
            "discriminator": "0000",
            "avatar": null,
            "status": "online",
            "avatar_url": "https://cdn.discordapp.com/widget-avatars/FfvURgcr3Za92K3JtoCppqnYMppMDc5B-Rll74YrGCU/C-1DyBZPQ6t5q2RuATFuMFgq0_uEMZVzd_6LbGN_uJKvZflobA9diAlTjhf6CAESLLeTuu4dLuHFWOb_PNLteooNfhC4C6k5QgAGuxEOP12tVVVCvX6t64k14PMXZrGTDq8pWZhukP40Wg"
        }],
        "presence_count": 1
    }))
    .unwrap();
    assert_eq!(widget.channels.len(), 2);
    assert_eq!(widget.members[0].discriminator, WidgetDiscriminator::Zeroes);
    assert_eq!(widget.members[0].status, "online");
    assert_eq!(widget.presence_count, 1);

    let settings: WidgetSettings =
        serde_json::from_value(json!({"enabled": true, "channel_id": "41771983444115456"}))
            .unwrap();
    assert!(settings.enabled);
    assert_eq!(WidgetStyle::from("banner2"), WidgetStyle::Banner2);
}

#[test]
fn decodes_welcome_screen() {
    // The example from the official docs (partial)
    let screen: WelcomeScreen = serde_json::from_value(json!({
        "description": "Discord Developers is a place to learn about Discord's API, bots, and SDKs and integrations. This is NOT a general Discord support server.",
        "welcome_channels": [
            {
                "channel_id": "697138785317814292",
                "description": "Follow for official Discord API updates",
                "emoji_id": null,
                "emoji_name": "📡"
            },
            {
                "channel_id": "697236247739105340",
                "description": "Get help with Bot Verifications",
                "emoji_id": null,
                "emoji_name": "📸"
            }
        ]
    }))
    .unwrap();
    assert_eq!(screen.welcome_channels.len(), 2);
    assert_eq!(screen.welcome_channels[0].emoji_name.as_deref(), Some("📡"));

    let edit = EditWelcomeScreen {
        enabled: Some(true),
        description: Nullable::Null,
        ..EditWelcomeScreen::default()
    };
    assert_eq!(
        serde_json::to_value(&edit).unwrap(),
        json!({"enabled": true, "description": null})
    );
}

#[test]
fn decodes_onboarding() {
    // The example from the official docs (partial; no `mode`)
    let onboarding: Onboarding = serde_json::from_value(json!({
        "guild_id": "960007075288915998",
        "prompts": [{
            "id": "1067461047608422473",
            "title": "What do you want to do in this community?",
            "options": [
                {
                    "id": "1067461047608422476",
                    "title": "Chat with Friends",
                    "description": "",
                    "emoji": {"id": "1070002302032826408", "name": "chat", "animated": false},
                    "role_ids": [],
                    "channel_ids": ["962007075288916001"]
                },
                {
                    "id": "1070004843541954678",
                    "title": "Get Gud",
                    "description": "We have excellent teachers!",
                    "emoji": {"id": null, "name": "😀", "animated": false},
                    "role_ids": ["982014491980083211"],
                    "channel_ids": []
                }
            ],
            "single_select": false,
            "required": false,
            "in_onboarding": true,
            "type": 0
        }],
        "default_channel_ids": ["998678771706110023", "998678693058719784"],
        "enabled": true
    }))
    .unwrap();
    let prompt = &onboarding.prompts[0];
    assert_eq!(prompt.kind, OnboardingPromptType::MultipleChoice);
    assert!(prompt.in_onboarding);
    assert_eq!(
        prompt.options[1].emoji.as_ref().unwrap().name.as_deref(),
        Some("😀")
    );
    assert_eq!(
        prompt.options[1].role_ids,
        vec![RoleId::new(982_014_491_980_083_211)]
    );
    assert_eq!(onboarding.mode, None);
    assert_eq!(onboarding.default_channel_ids.len(), 2);
}

#[test]
fn decodes_guild_template_with_snapshot() {
    // The example from the official docs (placeholder IDs arrive as integers)
    let template: GuildTemplate = serde_json::from_value(json!({
        "code": "hgM48av5Q69A",
        "name": "Friends & Family",
        "description": "",
        "usage_count": 49605,
        "creator_id": "132837293881950208",
        "creator": {
            "id": "132837293881950208",
            "username": "hoges",
            "avatar": "79b0d9f8c340f2d43e1f78b09f175b62",
            "discriminator": "0001",
            "public_flags": 129
        },
        "created_at": "2020-04-02T21:10:38+00:00",
        "updated_at": "2020-05-01T17:57:38+00:00",
        "source_guild_id": "678070694164299796",
        "serialized_source_guild": {
            "name": "Friends & Family",
            "description": null,
            "region": "us-west",
            "verification_level": 0,
            "default_message_notifications": 0,
            "explicit_content_filter": 0,
            "preferred_locale": "en-US",
            "afk_timeout": 300,
            "roles": [{
                "id": 0,
                "name": "@everyone",
                "permissions": 104324689,
                "color": 0,
                "hoist": false,
                "mentionable": false
            }],
            "channels": [
                {
                    "name": "Text Channels",
                    "position": 1,
                    "topic": null,
                    "bitrate": 64000,
                    "user_limit": 0,
                    "nsfw": false,
                    "rate_limit_per_user": 0,
                    "parent_id": null,
                    "permission_overwrites": [],
                    "id": 1,
                    "type": 4
                },
                {
                    "name": "general",
                    "position": 1,
                    "topic": null,
                    "bitrate": 64000,
                    "user_limit": 0,
                    "nsfw": false,
                    "rate_limit_per_user": 0,
                    "parent_id": 1,
                    "permission_overwrites": [],
                    "id": 2,
                    "type": 0
                }
            ],
            "afk_channel_id": null,
            "system_channel_id": 2,
            "system_channel_flags": 0,
            "icon_hash": null
        },
        "is_dirty": null
    }))
    .unwrap();
    assert_eq!(template.usage_count, 49605);
    let guild = &template.serialized_source_guild;
    assert_eq!(guild.preferred_locale, Locale::EnglishUs);
    assert_eq!(guild.roles[0].id, RoleId::new(0));
    assert_eq!(guild.roles[0].permissions.bits(), 104_324_689);
    assert_eq!(guild.channels[0].kind, ChannelType::GuildCategory);
    assert_eq!(guild.channels[1].parent_id, Some(ChannelId::new(1)));
    assert_eq!(guild.system_channel_id, Some(ChannelId::new(2)));
    assert_eq!(template.is_dirty, None);
}

#[test]
fn decodes_soundboard_sound() {
    // The example from the official docs (a server sound)
    let sound: SoundboardSound = serde_json::from_value(json!({
        "name": "Yay",
        "sound_id": "1106714396018884649",
        "volume": 1,
        "emoji_id": "989193655938064464",
        "emoji_name": null,
        "guild_id": "613425648685547541",
        "available": true
    }))
    .unwrap();
    assert_eq!(sound.name, "Yay");
    assert!((sound.volume - 1.0).abs() < f64::EPSILON);
    assert!(sound.available);
    assert!(sound.user.is_none());

    let edit = EditSoundboardSound {
        emoji_id: Nullable::Null,
        ..EditSoundboardSound::default()
    };
    assert_eq!(
        serde_json::to_value(&edit).unwrap(),
        json!({"emoji_id": null})
    );
}

#[test]
fn decodes_stage_instance() {
    // The example from the official docs
    let stage: StageInstance = serde_json::from_value(json!({
        "id": "840647391636226060",
        "guild_id": "197038439483310086",
        "channel_id": "733488538393510049",
        "topic": "Testing Testing, 123",
        "privacy_level": 1,
        "discoverable_disabled": false,
        "guild_scheduled_event_id": "947656305244532806"
    }))
    .unwrap();
    assert_eq!(stage.privacy_level, StagePrivacyLevel::Public);
    assert_eq!(
        stage.guild_scheduled_event_id,
        Some(ScheduledEventId::new(947_656_305_244_532_806))
    );
}
