//! Area: interaction (application commands, interaction responses, Webhooks)

use oxicord_rest::endpoints::*;

use crate::registry::Registry;

pub fn register(r: &mut Registry) {
    commands(r);
    guild_commands(r);
    r.op("create_interaction_response", |s| {
        CreateInteractionResponse::new(
            s.path("interaction_id"),
            s.path("interaction_token"),
            s.body(),
        )
        .with_response(s.query("with_response"))
    });
    webhooks(r);
    webhook_messages(r);
}

fn commands(r: &mut Registry) {
    r.op("list_application_commands", |s| {
        ListApplicationCommands::new(s.path("application_id"))
            .with_localizations(s.query("with_localizations"))
    });
    r.op("create_application_command", |s| {
        CreateApplicationCommand::new(s.path("application_id"), s.body())
    });
    r.op("bulk_set_application_commands", |s| {
        BulkSetApplicationCommands::new(s.path("application_id"), s.body())
    });
    r.op("get_application_command", |s| {
        GetApplicationCommand::new(s.path("application_id"), s.path("command_id"))
    });
    r.op("update_application_command", |s| {
        UpdateApplicationCommand::new(s.path("application_id"), s.path("command_id"), s.body())
    });
    r.op("delete_application_command", |s| {
        DeleteApplicationCommand::new(s.path("application_id"), s.path("command_id"))
    });
}

fn guild_commands(r: &mut Registry) {
    r.op("list_guild_application_commands", |s| {
        ListGuildApplicationCommands::new(s.path("application_id"), s.path("guild_id"))
            .with_localizations(s.query("with_localizations"))
    });
    r.op("create_guild_application_command", |s| {
        CreateGuildApplicationCommand::new(s.path("application_id"), s.path("guild_id"), s.body())
    });
    r.op("bulk_set_guild_application_commands", |s| {
        BulkSetGuildApplicationCommands::new(s.path("application_id"), s.path("guild_id"), s.body())
    });
    r.op("get_guild_application_command", |s| {
        GetGuildApplicationCommand::new(
            s.path("application_id"),
            s.path("guild_id"),
            s.path("command_id"),
        )
    });
    r.op("update_guild_application_command", |s| {
        UpdateGuildApplicationCommand::new(
            s.path("application_id"),
            s.path("guild_id"),
            s.path("command_id"),
            s.body(),
        )
    });
    r.op("delete_guild_application_command", |s| {
        DeleteGuildApplicationCommand::new(
            s.path("application_id"),
            s.path("guild_id"),
            s.path("command_id"),
        )
    });
    r.op("list_guild_application_command_permissions", |s| {
        ListGuildApplicationCommandPermissions::new(s.path("application_id"), s.path("guild_id"))
    });
    r.op("get_guild_application_command_permissions", |s| {
        GetGuildApplicationCommandPermissions::new(
            s.path("application_id"),
            s.path("guild_id"),
            s.path("command_id"),
        )
    });
    r.op("set_guild_application_command_permissions", |s| {
        SetGuildApplicationCommandPermissions::new(
            s.path("application_id"),
            s.path("guild_id"),
            s.path("command_id"),
            s.body(),
            "user-access-token",
        )
    });
}

fn webhooks(r: &mut Registry) {
    r.op("list_channel_webhooks", |s| {
        ListChannelWebhooks::new(s.path("channel_id"))
    });
    r.op("create_webhook", |s| {
        CreateWebhook::new(s.path("channel_id"), s.body()).reason(s.reason())
    });
    r.op("get_guild_webhooks", |s| {
        GetGuildWebhooks::new(s.path("guild_id"))
    });
    r.op("get_webhook", |s| GetWebhook::new(s.path("webhook_id")));
    r.op("update_webhook", |s| {
        UpdateWebhook::new(s.path("webhook_id"), s.body()).reason(s.reason())
    });
    r.op("delete_webhook", |s| {
        DeleteWebhook::new(s.path("webhook_id")).reason(s.reason())
    });
    r.op("get_webhook_by_token", |s| {
        GetWebhookByToken::new(s.path("webhook_id"), s.path("webhook_token"))
    });
    r.op("update_webhook_by_token", |s| {
        UpdateWebhookByToken::new(s.path("webhook_id"), s.path("webhook_token"), s.body())
    });
    r.op("delete_webhook_by_token", |s| {
        DeleteWebhookByToken::new(s.path("webhook_id"), s.path("webhook_token"))
    });
    r.op("execute_webhook", |s| {
        ExecuteWebhook::new(s.path("webhook_id"), s.path("webhook_token"), s.body())
            .files(s.files())
            .wait(s.query("wait"))
            .thread_id(s.query("thread_id"))
            .with_components(s.query("with_components"))
    });
    // The OpenAPI spec says it is a JSON string, but it reportedly may come back as non-JSON (unconfirmed)
    r.raw_any("execute_slack_compatible_webhook", |s| {
        ExecuteSlackCompatibleWebhook::new(s.path("webhook_id"), s.path("webhook_token"), s.body())
            .wait(s.query("wait"))
            .thread_id(s.query("thread_id"))
    });
    r.op("execute_github_compatible_webhook", |s| {
        ExecuteGithubCompatibleWebhook::new(s.path("webhook_id"), s.path("webhook_token"), s.body())
            .wait(s.query("wait"))
            .thread_id(s.query("thread_id"))
    });
}

fn webhook_messages(r: &mut Registry) {
    r.op("get_original_webhook_message", |s| {
        GetOriginalWebhookMessage::new(s.path("webhook_id"), s.path("webhook_token"))
            .thread_id(s.query("thread_id"))
    });
    r.op("update_original_webhook_message", |s| {
        UpdateOriginalWebhookMessage::new(s.path("webhook_id"), s.path("webhook_token"), s.body())
            .files(s.files())
            .thread_id(s.query("thread_id"))
            .with_components(s.query("with_components"))
    });
    r.op("delete_original_webhook_message", |s| {
        DeleteOriginalWebhookMessage::new(s.path("webhook_id"), s.path("webhook_token"))
            .thread_id(s.query("thread_id"))
    });
    r.op("get_webhook_message", |s| {
        GetWebhookMessage::new(
            s.path("webhook_id"),
            s.path("webhook_token"),
            s.path("message_id"),
        )
        .thread_id(s.query("thread_id"))
    });
    r.op("update_webhook_message", |s| {
        UpdateWebhookMessage::new(
            s.path("webhook_id"),
            s.path("webhook_token"),
            s.path("message_id"),
            s.body(),
        )
        .files(s.files())
        .thread_id(s.query("thread_id"))
        .with_components(s.query("with_components"))
    });
    r.op("delete_webhook_message", |s| {
        DeleteWebhookMessage::new(
            s.path("webhook_id"),
            s.path("webhook_token"),
            s.path("message_id"),
        )
        .thread_id(s.query("thread_id"))
    });
}
