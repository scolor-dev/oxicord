//! 招待と Webhookの型のテスト。

use serde_json::json;

use crate::{
    BeginPrune, ChannelType, CreateInvite, EditMessage, ExecuteWebhook, GuildFeature, Invite,
    InviteFlags, InviteTargetType, InviteType, Nullable, RoleId, VerificationLevel, Webhook,
    WebhookType,
};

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
fn decodes_comma_separated_ids_in_create_invite() {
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
    assert!(debug.contains("WebhookUrl(<redacted>)"), "{debug}");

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
fn shares_message_fields_in_execute_webhook() {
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
fn decodes_dispatch_event_names() {
    let name: crate::DispatchEventName =
        serde_json::from_value(json!("GUILD_AUDIT_LOG_ENTRY_CREATE")).unwrap();
    assert_eq!(name, crate::DispatchEventName::GuildAuditLogEntryCreate);
    assert_eq!(
        crate::DispatchEventName::from("SOMETHING_NEW"),
        crate::DispatchEventName::Unknown("SOMETHING_NEW".into())
    );
}

#[test]
fn decodes_webhook_in_access_token() {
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
