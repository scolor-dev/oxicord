//! Tests for the audit log, auto moderation, ban, and join request types.

use serde_json::json;

use crate::{
    AuditLog, AuditLogEvent, AutoModerationAction, AutoModerationActionType,
    AutoModerationEventType, AutoModerationRule, AutoModerationTriggerType, Ban, BulkBan,
    ChannelId, CreateAutoModerationRule, JoinRequest, JoinRequestStatus, UserId,
    VerificationFormResponse,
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
    // Unknown fields are kept, not discarded
    assert_eq!(delete.other["new_key"], "x");

    assert_eq!(
        log.audit_log_entries[3].action_type,
        AuditLogEvent::Unknown(9999)
    );
    assert_eq!(log.integrations[0].kind, crate::IntegrationType::Twitch);
    assert_eq!(log.integrations[0].enabled, None);
    // Null elements are skipped
    assert!(log.auto_moderation_rules.is_empty());

    // Unknown fields in options remain after writing back
    let written = serde_json::to_value(&log.audit_log_entries[2]).unwrap();
    assert_eq!(written["options"]["new_key"], "x");
    assert!(written.get("changes").is_none());
}

#[test]
fn decodes_auto_moderation_rules() {
    // The example from the official docs (keyword)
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

    // Mention spam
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

    // When creating, fields not set are not sent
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
fn decodes_ban() {
    // The example from the official docs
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
fn decodes_dispatch_event_names() {
    let name: crate::DispatchEventName =
        serde_json::from_value(json!("GUILD_AUDIT_LOG_ENTRY_CREATE")).unwrap();
    assert_eq!(name, crate::DispatchEventName::GuildAuditLogEntryCreate);
    assert_eq!(
        crate::DispatchEventName::from("SOMETHING_NEW"),
        crate::DispatchEventName::Unknown("SOMETHING_NEW".into())
    );
}
