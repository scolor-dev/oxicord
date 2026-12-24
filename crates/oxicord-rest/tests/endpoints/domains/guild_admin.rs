//! Area: `guild_admin` (audit log, `AutoMod`, bans, integrations, prune, widget, welcome screen, onboarding, templates, join requests, etc.)

use oxicord_model::RoleId;
use oxicord_rest::endpoints::*;

use crate::registry::Registry;

pub fn register(r: &mut Registry) {
    templates(r);
    r.op("list_guild_audit_log_entries", |s| {
        ListGuildAuditLogEntries::new(s.path("guild_id"))
            .user_id(s.query("user_id"))
            .target_id(s.query("target_id"))
            .action_type(s.query("action_type"))
            .before(s.query("before"))
            .after(s.query("after"))
            .limit(s.query("limit"))
    });
    auto_moderation(r);
    bans(r);
    r.op("list_guild_integrations", |s| {
        ListGuildIntegrations::new(s.path("guild_id"))
    });
    r.op("delete_guild_integration", |s| {
        DeleteGuildIntegration::new(s.path("guild_id"), s.path("integration_id")).reason(s.reason())
    });
    prune(r);
    welcome(r);
    widget(r);
    r.op("get_guild_join_requests", |s| {
        GetGuildJoinRequests::new(s.path("guild_id"))
            .status(s.query("status"))
            .limit(s.query("limit"))
            .before(s.query("before"))
            .after(s.query("after"))
    });
    r.op("action_guild_join_request", |s| {
        ActionGuildJoinRequest::new(s.path("guild_id"), s.path("request_id"), s.body())
    });
}

fn templates(r: &mut Registry) {
    r.op("get_guild_template", |s| {
        GetGuildTemplate::new(s.path::<String>("code"))
    });
    r.op("list_guild_templates", |s| {
        ListGuildTemplates::new(s.path("guild_id"))
    });
    r.op("create_guild_template", |s| {
        CreateGuildTemplate::new(s.path("guild_id"), s.body())
    });
    r.op("sync_guild_template", |s| {
        SyncGuildTemplate::new(s.path("guild_id"), s.path::<String>("code"))
    });
    r.op("update_guild_template", |s| {
        UpdateGuildTemplate::new(s.path("guild_id"), s.path::<String>("code"), s.body())
    });
    r.op("delete_guild_template", |s| {
        DeleteGuildTemplate::new(s.path("guild_id"), s.path::<String>("code"))
    });
}

fn auto_moderation(r: &mut Registry) {
    r.op("list_auto_moderation_rules", |s| {
        ListAutoModerationRules::new(s.path("guild_id"))
    });
    r.op("get_auto_moderation_rule", |s| {
        GetAutoModerationRule::new(s.path("guild_id"), s.path("rule_id"))
    });
    r.op("create_auto_moderation_rule", |s| {
        CreateAutoModerationRule::new(s.path("guild_id"), s.body()).reason(s.reason())
    });
    r.op("update_auto_moderation_rule", |s| {
        UpdateAutoModerationRule::new(s.path("guild_id"), s.path("rule_id"), s.body())
            .reason(s.reason())
    });
    r.op("delete_auto_moderation_rule", |s| {
        DeleteAutoModerationRule::new(s.path("guild_id"), s.path("rule_id")).reason(s.reason())
    });
}

fn bans(r: &mut Registry) {
    r.op("list_guild_bans", |s| {
        ListGuildBans::new(s.path("guild_id"))
            .limit(s.query("limit"))
            .before(s.query("before"))
            .after(s.query("after"))
    });
    r.op("get_guild_ban", |s| {
        GetGuildBan::new(s.path("guild_id"), s.path("user_id"))
    });
    r.op("ban_user_from_guild", |s| {
        BanUserFromGuild::new(s.path("guild_id"), s.path("user_id"), s.body()).reason(s.reason())
    });
    r.op("unban_user_from_guild", |s| {
        UnbanUserFromGuild::new(s.path("guild_id"), s.path("user_id")).reason(s.reason())
    });
    r.op("bulk_ban_users_from_guild", |s| {
        BulkBanUsersFromGuild::new(s.path("guild_id"), s.body()).reason(s.reason())
    });
    r.op("update_guild_incident_actions", |s| {
        UpdateGuildIncidentActions::new(s.path("guild_id"), s.body())
    });
}

fn prune(r: &mut Registry) {
    r.op("preview_prune_guild", |s| {
        // The spec's example is a comma-separated string
        let roles: Vec<RoleId> = s
            .query::<String>("include_roles")
            .split(',')
            .map(|id| id.parse().expect("role id"))
            .collect();
        PreviewPruneGuild::new(s.path("guild_id"))
            .days(s.query("days"))
            .include_roles(roles)
    });
    r.op("prune_guild", |s| {
        PruneGuild::new(s.path("guild_id"), s.body()).reason(s.reason())
    });
}

fn welcome(r: &mut Registry) {
    r.op("get_guild_welcome_screen", |s| {
        GetGuildWelcomeScreen::new(s.path("guild_id"))
    });
    r.op("update_guild_welcome_screen", |s| {
        UpdateGuildWelcomeScreen::new(s.path("guild_id"), s.body()).reason(s.reason())
    });
    r.op("get_guild_new_member_welcome", |s| {
        GetGuildNewMemberWelcome::new(s.path("guild_id"))
    });
    r.op("get_guild_vanity_url", |s| {
        GetGuildVanityUrl::new(s.path("guild_id"))
    });
    r.op("get_guilds_onboarding", |s| {
        GetGuildsOnboarding::new(s.path("guild_id"))
    });
    r.op("put_guilds_onboarding", |s| {
        PutGuildsOnboarding::new(s.path("guild_id"), s.body()).reason(s.reason())
    });
}

fn widget(r: &mut Registry) {
    r.op("get_guild_widget_settings", |s| {
        GetGuildWidgetSettings::new(s.path("guild_id"))
    });
    r.op("update_guild_widget_settings", |s| {
        UpdateGuildWidgetSettings::new(s.path("guild_id"), s.body()).reason(s.reason())
    });
    r.op("get_guild_widget", |s| {
        GetGuildWidget::new(s.path("guild_id"))
    });
    r.raw("get_guild_widget_png", |s| {
        GetGuildWidgetPng::new(s.path("guild_id")).style(s.query("style"))
    });
}
