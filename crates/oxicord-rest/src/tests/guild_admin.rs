//! Area: `guild_admin`. Checked by sending to a fake HTTP server.

use oxicord_model::{
    AuditLogEntryId, AuditLogEvent, BulkBan, GuildId, RoleId, UserId, WidgetStyle,
};

use super::*;
use crate::endpoints::{
    BulkBanUsersFromGuild, GetGuildWidgetPng, ListGuildAuditLogEntries, PreviewPruneGuild,
};

#[tokio::test]
async fn lists_audit_log_entries_with_query() {
    let server = Server::start(vec![reply(
        "200 OK",
        r#"{"audit_log_entries":[],"application_commands":[],"auto_moderation_rules":[],
            "guild_scheduled_events":[],"integrations":[],"threads":[],"users":[],"webhooks":[]}"#,
    )])
    .await;
    let request = ListGuildAuditLogEntries::new(GuildId::new(1))
        .user_id(UserId::new(2))
        .action_type(AuditLogEvent::MemberBanAdd)
        .before(AuditLogEntryId::new(3))
        .after(AuditLogEntryId::new(4))
        .limit(50);
    send(&rest(&server.base), &request).await.unwrap();

    let head = &server.requests().await[0];
    assert!(
        head.contains(
            "/guilds/1/audit-logs?user_id=2&action_type=22&before=3&after=4&limit=50 http/1.1"
        ),
        "{head}"
    );
}

#[tokio::test]
async fn bulk_bans_with_reason() {
    let server = Server::start(vec![reply(
        "200 OK",
        r#"{"banned_users":["2"],"failed_users":["3"]}"#,
    )])
    .await;
    let body = BulkBan {
        user_ids: vec![UserId::new(2), UserId::new(3)],
        delete_message_seconds: Some(60),
    };
    let result = send(
        &rest(&server.base),
        &BulkBanUsersFromGuild::new(GuildId::new(1), body).reason("荒らし"),
    )
    .await
    .unwrap();
    assert_eq!(result.banned_users, [UserId::new(2)]);
    assert_eq!(result.failed_users, [UserId::new(3)]);

    let (head, body) = &server.requests_with_bodies().await[0];
    assert!(head.contains("/guilds/1/bulk-ban http/1.1"), "{head}");
    assert!(
        head.contains("x-audit-log-reason: %e8%8d%92%e3%82%89%e3%81%97\r\n"),
        "{head}"
    );
    let body: Value = serde_json::from_slice(body).unwrap();
    assert_eq!(
        body,
        json!({"user_ids": ["2", "3"], "delete_message_seconds": 60})
    );
}

#[tokio::test]
async fn reads_the_widget_png_as_bytes() {
    let server = Server::start(vec![
        reply("200 OK", "\u{1}PNG").header("content-type", "image/png"),
    ])
    .await;
    let image = send(
        &rest(&server.base),
        &GetGuildWidgetPng::new(GuildId::new(1)).style(WidgetStyle::Banner2),
    )
    .await
    .unwrap();
    assert_eq!(image.content_type.as_deref(), Some("image/png"));
    assert_eq!(image.bytes, b"\x01PNG");

    let head = &server.requests().await[0];
    assert!(
        head.contains("/guilds/1/widget.png?style=banner2 http/1.1"),
        "{head}"
    );
}

#[tokio::test]
async fn previews_prune_with_comma_joined_roles() {
    let server = Server::start(vec![reply("200 OK", r#"{"pruned":3}"#)]).await;
    let request = PreviewPruneGuild::new(GuildId::new(1))
        .days(7)
        .include_roles(vec![RoleId::new(10), RoleId::new(11)]);
    let count = send(&rest(&server.base), &request).await.unwrap();
    assert_eq!(count.pruned, Some(3));

    let head = &server.requests().await[0];
    assert!(
        head.contains("/guilds/1/prune?days=7&include_roles=10%2c11 http/1.1"),
        "{head}"
    );
}
