//! サーバーの管理まわりの型の、公式ドキュメントの例を使ったテスト。

use serde_json::json;

use super::*;
use crate::{
    ChannelId, ChannelType, EditMessage, GuildFeature, Locale, Nullable, RoleId, ScheduledEventId,
    UserId, VerificationLevel,
};

#[test]
fn decodes_audit_log() {
    let log: AuditLog = serde_json::from_value(json!({
        "audit_log_entries": [
            {
                "id": "1100000000000000001",
                "action_type": 25,
                "user_id": "53908232506183680",
                "target_id": "190320984123768832",
                "changes": [
                    {"key": "$add", "new_value": [{"id": "982014491980083211", "name": "Mod"}]}
                ],
                "reason": "promotion"
            },
            {
                "id": "1100000000000000002",
                "action_type": 14,
                "user_id": "53908232506183680",
                "target_id": "697138785317814292",
                "changes": [
                    {"key": "allow", "old_value": "0", "new_value": "1024"}
                ],
                "options": {"id": "982014491980083211", "type": "0", "role_name": "Mod"}
            },
            {
                "id": "1100000000000000003",
                "action_type": 72,
                "user_id": "53908232506183680",
                "target_id": "190320984123768832",
                "options": {"channel_id": "697138785317814292", "count": "3", "new_key": "x"}
            },
            {
                "id": "1100000000000000004",
                "action_type": 9999,
                "user_id": null,
                "target_id": null
            }
        ],
        "users": [{
            "id": "53908232506183680",
            "username": "Mason",
            "discriminator": "9999",
            "global_name": null,
            "avatar": null
        }],
        "integrations": [{
            "id": "33590653072239123",
            "name": "A Name",
            "type": "twitch",
            "account": {"name": "twitchusername", "id": "1234567"},
            "application_id": "94651234501213162"
        }],
        "webhooks": [],
        "guild_scheduled_events": [],
        "threads": [],
        "application_commands": [],
        "auto_moderation_rules": [null]
    }))
    .unwrap();
    assert_eq!(log.audit_log_entries.len(), 4);
    let role_update = &log.audit_log_entries[0];
    assert_eq!(role_update.action_type, AuditLogEvent::MemberRoleUpdate);
    assert_eq!(role_update.changes[0].key.as_deref(), Some("$add"));
    assert_eq!(
        role_update.changes[0].new_value.as_ref().unwrap()[0]["name"],
        "Mod"
    );
    assert_eq!(role_update.reason.as_deref(), Some("promotion"));

    let overwrite = log.audit_log_entries[1].options.as_ref().unwrap();
    assert_eq!(overwrite.kind.as_deref(), Some("0"));
    assert_eq!(overwrite.role_name.as_deref(), Some("Mod"));

    let delete = log.audit_log_entries[2].options.as_ref().unwrap();
    assert_eq!(
        delete.channel_id,
        Some(ChannelId::new(697_138_785_317_814_292))
    );
    assert_eq!(delete.count.as_deref(), Some("3"));
    // 知らない項目も捨てずに持つ
    assert_eq!(delete.other["new_key"], "x");

    assert_eq!(
        log.audit_log_entries[3].action_type,
        AuditLogEvent::Unknown(9999)
    );
    assert_eq!(log.integrations[0].kind, crate::IntegrationType::Twitch);
    assert_eq!(log.integrations[0].enabled, None);
    // 要素の null は読み飛ばす
    assert!(log.auto_moderation_rules.is_empty());

    // 書き戻しても options の知らない項目が残る
    let written = serde_json::to_value(&log.audit_log_entries[2]).unwrap();
    assert_eq!(written["options"]["new_key"], "x");
    assert!(written.get("changes").is_none());
}

#[test]
fn decodes_auto_moderation_rules() {
    // 公式ドキュメントの例 (キーワード)
    let keyword: AutoModerationRule = serde_json::from_value(json!({
        "id": "969707018069872670",
        "guild_id": "613425648685547541",
        "name": "Keyword Filter 1",
        "creator_id": "423457898095789043",
        "trigger_type": 1,
        "event_type": 1,
        "actions": [
            {
                "type": 1,
                "metadata": {"custom_message": "Please keep financial discussions limited to the #finance channel"}
            },
            {"type": 2, "metadata": {"channel_id": "123456789123456789"}},
            {"type": 3, "metadata": {"duration_seconds": 60}}
        ],
        "trigger_metadata": {
            "keyword_filter": ["cat*", "*dog", "*ana*", "i like c++"],
            "regex_patterns": ["(b|c)at", "^(?:[0-9]{1,3}\\.){3}[0-9]{1,3}$"]
        },
        "enabled": true,
        "exempt_roles": ["323456789123456789", "423456789123456789"],
        "exempt_channels": ["523456789123456789"]
    }))
    .unwrap();
    assert_eq!(keyword.trigger_type, AutoModerationTriggerType::Keyword);
    assert_eq!(keyword.event_type, AutoModerationEventType::MessageSend);
    assert_eq!(
        keyword.trigger_metadata.keyword_filter.as_ref().unwrap()[3],
        "i like c++"
    );
    assert_eq!(keyword.actions.len(), 3);
    assert_eq!(
        keyword.actions[2].kind,
        AutoModerationActionType::UserCommunicationDisabled
    );
    assert_eq!(
        keyword.actions[2]
            .metadata
            .as_ref()
            .unwrap()
            .duration_seconds,
        Some(60)
    );
    assert_eq!(keyword.exempt_roles.len(), 2);

    // メンションのスパム
    let mention: AutoModerationRule = serde_json::from_value(json!({
        "id": "969707018069872671",
        "guild_id": "613425648685547541",
        "name": "Mention Spam",
        "creator_id": "423457898095789043",
        "trigger_type": 5,
        "event_type": 1,
        "actions": [{"type": 1, "metadata": {}}, {"type": 4}],
        "trigger_metadata": {"mention_total_limit": 10, "mention_raid_protection_enabled": true},
        "enabled": false,
        "exempt_roles": [],
        "exempt_channels": []
    }))
    .unwrap();
    assert_eq!(mention.trigger_type, AutoModerationTriggerType::MentionSpam);
    assert_eq!(mention.trigger_metadata.mention_total_limit, Some(10));
    assert_eq!(
        mention.trigger_metadata.mention_raid_protection_enabled,
        Some(true)
    );
    assert_eq!(
        mention.actions[1].kind,
        AutoModerationActionType::QuarantineUser
    );
    assert!(mention.actions[1].metadata.is_none());

    // 作るときは入れなかった項目を送らない
    let create = CreateAutoModerationRule {
        name: "no spam".into(),
        event_type: AutoModerationEventType::MessageSend,
        trigger_type: AutoModerationTriggerType::MlSpam,
        trigger_metadata: None,
        actions: Some(vec![AutoModerationAction {
            kind: AutoModerationActionType::BlockMessage,
            metadata: None,
        }]),
        enabled: Some(true),
        exempt_roles: None,
        exempt_channels: None,
    };
    assert_eq!(
        serde_json::to_value(&create).unwrap(),
        json!({
            "name": "no spam",
            "event_type": 1,
            "trigger_type": 3,
            "actions": [{"type": 1}],
            "enabled": true
        })
    );
}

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

    // 変えるとき: null を送ると消える、送らなければそのまま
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
fn decodes_invite_with_target_and_guild() {
    // 公式ドキュメントの例
    let invite: Invite = serde_json::from_value(json!({
        "type": 0,
        "code": "0vCdhLbwjZZTWZLD",
        "guild": {
            "id": "165176875973476352",
            "name": "CS:GO Fraggers Only",
            "splash": null,
            "banner": null,
            "description": "Very good description",
            "icon": null,
            "features": ["NEWS", "DISCOVERABLE"],
            "verification_level": 2,
            "vanity_url_code": null,
            "nsfw_level": 0,
            "premium_subscription_count": 5
        },
        "channel": {
            "id": "165176875973476352",
            "name": "illuminati",
            "type": 0
        },
        "inviter": {
            "id": "115590097100865541",
            "username": "speed",
            "avatar": "deadbeef",
            "discriminator": "7653",
            "public_flags": 131328
        },
        "target_type": 1,
        "target_user": {
            "id": "165176875973476352",
            "username": "bob",
            "avatar": "deadbeef",
            "discriminator": "1234",
            "public_flags": 64
        },
        "expires_at": null,
        "flags": 1
    }))
    .unwrap();
    assert_eq!(invite.kind, InviteType::Guild);
    let guild = invite.guild.unwrap();
    assert_eq!(guild.verification_level, Some(VerificationLevel::Medium));
    assert!(guild.features.contains(&GuildFeature::Discoverable));
    assert_eq!(guild.premium_subscription_count, 5);
    assert_eq!(invite.channel.unwrap().kind, ChannelType::GuildText);
    assert_eq!(invite.target_type, Some(InviteTargetType::Stream));
    assert_eq!(invite.target_user.unwrap().username, "bob");
    assert_eq!(invite.flags, Some(InviteFlags::IS_GUEST_INVITE));
    assert_eq!(invite.expires_at, None);
}

#[test]
fn create_invite_reads_comma_separated_ids() {
    let create: CreateInvite =
        serde_json::from_value(json!({"max_age": 0, "role_ids": "1, 2,3"})).unwrap();
    assert_eq!(
        create.role_ids,
        Some(vec![RoleId::new(1), RoleId::new(2), RoleId::new(3)])
    );
    // 書き出すときは配列
    assert_eq!(
        serde_json::to_value(&create).unwrap(),
        json!({"max_age": 0, "role_ids": ["1", "2", "3"]})
    );
    let prune: BeginPrune =
        serde_json::from_value(json!({"days": 7, "include_roles": ["5"]})).unwrap();
    assert_eq!(prune.include_roles, Some(vec![RoleId::new(5)]));
    assert_eq!(
        serde_json::to_value(BeginPrune::default()).unwrap(),
        json!({})
    );
}

#[test]
fn decodes_webhooks_and_hides_token() {
    // 公式ドキュメントの例 (受信の Webhook)
    let incoming: Webhook = serde_json::from_value(json!({
        "name": "test webhook",
        "type": 1,
        "channel_id": "199737254929760256",
        "token": "3d89bb7572e0fb30d8128367b3b1b44fecd1726de135cbe28a41f8b2f777c372ba2939e72279b94526ff5d1bd4358d65cf11",
        "avatar": null,
        "guild_id": "199737254929760256",
        "id": "223704706495545344",
        "application_id": null,
        "url": "https://discord.com/api/webhooks/223704706495545344/3d89bb7572e0fb30d8128367b3b1b44fecd1726de135cbe28a41f8b2f777c372ba2939e72279b94526ff5d1bd4358d65cf11",
        "user": {
            "username": "test",
            "discriminator": "7479",
            "id": "190320984123768832",
            "avatar": "b004ec1740a63ca06ae2e14c5cee11f3",
            "public_flags": 131328
        }
    }))
    .unwrap();
    assert_eq!(incoming.kind, WebhookType::GuildIncoming);
    assert!(
        incoming
            .token
            .as_ref()
            .unwrap()
            .expose()
            .starts_with("3d89bb")
    );
    let debug = format!("{incoming:?}");
    assert!(!debug.contains("3d89bb"), "{debug}");
    assert!(debug.contains("WebhookToken(<redacted>)"), "{debug}");

    // 公式ドキュメントの例 (チャンネルのフォロー)
    let follower: Webhook = serde_json::from_value(json!({
        "type": 2,
        "id": "752831914402115456",
        "name": "Guildy name",
        "avatar": "bb71f469c158984e265093a81b3397fb",
        "channel_id": "561885260615255432",
        "guild_id": "56188498421443265",
        "application_id": null,
        "source_guild": {
            "id": "56188498421476534",
            "name": "Guildy name",
            "icon": "bb71f469c158984e265093a81b3397fb"
        },
        "source_channel": {"id": "5618852344134324", "name": "announcements"},
        "user": {
            "username": "test",
            "discriminator": "7479",
            "id": "190320984123768832",
            "avatar": "b004ec1740a63ca06ae2e14c5cee11f3",
            "public_flags": 131328
        }
    }))
    .unwrap();
    assert_eq!(follower.kind, WebhookType::ChannelFollower);
    assert_eq!(follower.token, None);
    assert_eq!(follower.source_channel.unwrap().name, "announcements");

    // 公式ドキュメントの例 (アプリの Webhook)
    let application: Webhook = serde_json::from_value(json!({
        "type": 3,
        "id": "658822586720976555",
        "name": "Clyde",
        "avatar": "689161dc90ac261d00f1608694ac6bfd",
        "channel_id": null,
        "guild_id": null,
        "application_id": "658822586720976555"
    }))
    .unwrap();
    assert_eq!(application.kind, WebhookType::ApplicationIncoming);
}

#[test]
fn execute_webhook_shares_message_fields() {
    let execute = ExecuteWebhook {
        message: crate::CreateMessage {
            content: Some("hello".into()),
            ..crate::CreateMessage::default()
        },
        username: Some("bot".into()),
        thread_name: Some("new thread".into()),
        ..ExecuteWebhook::default()
    };
    assert_eq!(
        serde_json::to_value(&execute).unwrap(),
        json!({"content": "hello", "username": "bot", "thread_name": "new thread"})
    );
    let read: ExecuteWebhook =
        serde_json::from_value(json!({"content": "hi", "avatar_url": "https://example.com/a.png"}))
            .unwrap();
    assert_eq!(read.message.content.as_deref(), Some("hi"));
    assert_eq!(
        read.avatar_url.as_deref(),
        Some("https://example.com/a.png")
    );
    // 送ったメッセージの編集は EditMessage
    let edit = EditMessage {
        content: Nullable::Null,
        ..EditMessage::default()
    };
    assert_eq!(
        serde_json::to_value(&edit).unwrap(),
        json!({"content": null})
    );
}

#[test]
fn decodes_ban() {
    // 公式ドキュメントの例
    let ban: Ban = serde_json::from_value(json!({
        "reason": "mentioning b1nzy",
        "user": {
            "username": "Mason",
            "discriminator": "9999",
            "id": "53908099506183680",
            "avatar": "a_bab14f271d565501444b2ca3be944b25",
            "public_flags": 131141
        }
    }))
    .unwrap();
    assert_eq!(ban.reason.as_deref(), Some("mentioning b1nzy"));
    assert_eq!(ban.user.id, UserId::new(53_908_099_506_183_680));

    let bulk = BulkBan {
        user_ids: vec![UserId::new(1), UserId::new(2)],
        delete_message_seconds: Some(3600),
    };
    assert_eq!(
        serde_json::to_value(&bulk).unwrap(),
        json!({"user_ids": ["1", "2"], "delete_message_seconds": 3600})
    );
}

#[test]
fn decodes_widget() {
    // 公式ドキュメントの例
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
    // 公式ドキュメントの例 (一部)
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
    // 公式ドキュメントの例 (一部。`mode` はない)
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
    // 公式ドキュメントの例 (仮の番号の ID は整数で届く)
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
    // 公式ドキュメントの例 (サーバーの音)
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
    // 公式ドキュメントの例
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

#[test]
fn decodes_join_request_form_responses() {
    let request: JoinRequest = serde_json::from_value(json!({
        "id": "1200000000000000001",
        "created_at": "2026-01-01T00:00:00+00:00",
        "reviewed_at": null,
        "application_status": "SUBMITTED",
        "rejection_reason": null,
        "guild_id": "613425648685547541",
        "user_id": "53908232506183680",
        "form_responses": [
            {"field_type": "TERMS", "label": "Rules", "values": ["Be nice"], "required": true, "response": true},
            {"field_type": "MULTIPLE_CHOICE", "label": "Why?", "choices": ["a", "b"], "response": 1},
            {"field_type": "PARAGRAPH", "label": "About you", "response": "hello"}
        ]
    }))
    .unwrap();
    assert_eq!(
        request.application_status,
        Some(JoinRequestStatus::Submitted)
    );
    let responses = request.form_responses.unwrap();
    assert_eq!(
        responses[0].response,
        Some(VerificationFormResponse::Agreed(true))
    );
    assert_eq!(
        responses[1].response,
        Some(VerificationFormResponse::Choice(1))
    );
    assert_eq!(
        responses[2].response,
        Some(VerificationFormResponse::Text("hello".into()))
    );
}

#[test]
fn reads_dispatch_event_names() {
    let name: crate::DispatchEventName =
        serde_json::from_value(json!("GUILD_AUDIT_LOG_ENTRY_CREATE")).unwrap();
    assert_eq!(name, crate::DispatchEventName::GuildAuditLogEntryCreate);
    assert_eq!(
        crate::DispatchEventName::from("SOMETHING_NEW"),
        crate::DispatchEventName::Unknown("SOMETHING_NEW".into())
    );
}

#[test]
fn access_token_carries_webhook() {
    // 公式ドキュメントの Webhook Token Response の例 (developers/topics/oauth2.mdx)
    let token: crate::AccessToken = serde_json::from_value(json!({
        "token_type": "Bearer",
        "access_token": "GNaVzEtATqdh173tNHEXY9ZYAuhiYxvy",
        "scope": "webhook.incoming",
        "expires_in": 604800,
        "refresh_token": "PvPL7ELyMDc1836457XCDh1Y8jPbRm",
        "webhook": {
            "application_id": "310954232226357250",
            "name": "testwebhook",
            "url": "https://discord.com/api/webhooks/347114750880120863/kKDdjXa1g9tKNs0-_yOwLyALC9gydEWP6gr9sHabuK1vuofjhQDDnlOclJeRIvYK-pj_",
            "channel_id": "345626669224982402",
            "token": "kKDdjXa1g9tKNs0-_yOwLyALC9gydEWP6gr9sHabuK1vuofjhQDDnlOclJeRIvYK-pj_",
            "type": 1,
            "avatar": null,
            "guild_id": "290926792226357250",
            "id": "347114750880120863"
        }
    }))
    .unwrap();
    let webhook = token.webhook.as_ref().unwrap();
    assert_eq!(webhook.kind, WebhookType::GuildIncoming);
    assert_eq!(
        webhook.token.as_ref().unwrap().expose(),
        "kKDdjXa1g9tKNs0-_yOwLyALC9gydEWP6gr9sHabuK1vuofjhQDDnlOclJeRIvYK-pj_"
    );
    // トークンも、トークンを含む URL も Debug に出さない
    let shown = format!("{token:?}");
    assert!(!shown.contains("kKDdjXa1g9tKNs0"), "{shown}");
    assert!(!shown.contains("GNaVzEtATqdh"), "{shown}");
}
