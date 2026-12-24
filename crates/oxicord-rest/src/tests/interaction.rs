//! Area: interaction (interaction responses and Webhooks). Checked by sending to a fake HTTP server.

use oxicord_model::{
    self as model, ApplicationId, InteractionId, InteractionMessage, InteractionResponse,
    InteractionToken, SlackWebhook, WebhookId, WebhookToken,
};

use super::*;
use crate::endpoints::{
    CreateInteractionResponse, ExecuteSlackCompatibleWebhook, ExecuteWebhook, GetWebhookByToken,
    SetGuildApplicationCommandPermissions,
};

const INTERACTION_TOKEN: &str = "secret-interaction-token";

fn message_json() -> String {
    json!({
        "id": "10",
        "channel_id": "20",
        "author": {"id": "30", "username": "hook", "discriminator": "0000", "avatar": null, "global_name": null},
        "content": "hi",
        "timestamp": "2024-01-01T00:00:00+00:00",
        "edited_timestamp": null,
        "tts": false,
        "mention_everyone": false,
        "mentions": [],
        "mention_roles": [],
        "attachments": [],
        "embeds": [],
        "pinned": false,
        "type": 0
    })
    .to_string()
}

fn execute(wait: bool) -> ExecuteWebhook {
    let body = model::ExecuteWebhook {
        message: model::CreateMessage {
            content: Some("hi".into()),
            ..Default::default()
        },
        ..Default::default()
    };
    ExecuteWebhook::new(WebhookId::new(1), WebhookToken::new(WEBHOOK_TOKEN), body).wait(wait)
}

#[tokio::test]
async fn interaction_callback_sends_no_token_and_skips_the_global_limit() {
    let server = Server::start(vec![
        // Return a global 429 to a bot request (bot requests stop for a while)
        reply(
            "429 Too Many Requests",
            r#"{"message":"You are being rate limited.","retry_after":0.5,"global":true}"#,
        )
        .header("x-ratelimit-global", "true")
        .header("x-ratelimit-scope", "global"),
        reply("204 No Content", ""),
        reply("200 OK", "{}"),
    ])
    .await;
    let rest = rest(&server.base);

    let blocked = tokio::spawn({
        let rest = rest.clone();
        async move { send(&rest, &Get).await }
    });
    tokio::time::sleep(Duration::from_millis(100)).await;

    let callback = CreateInteractionResponse::new(
        InteractionId::new(5),
        InteractionToken::new(INTERACTION_TOKEN),
        InteractionResponse::ChannelMessageWithSource(InteractionMessage {
            content: Some("hi".into()),
            ..Default::default()
        }),
    );
    let start = Instant::now();
    assert_eq!(send(&rest, &callback).await.unwrap(), None);
    // Not subject to the global wait (0.5 s)
    assert!(start.elapsed() < Duration::from_millis(400));
    blocked.await.unwrap().unwrap();

    let requests = server.requests().await;
    assert!(requests[0].starts_with("get /test "), "{}", requests[0]);
    assert!(
        requests[1].starts_with(&format!(
            "post /interactions/5/{INTERACTION_TOKEN}/callback "
        )),
        "{}",
        requests[1]
    );
    assert!(!requests[1].contains("authorization"), "{}", requests[1]);
    assert!(requests[2].starts_with("get /test "), "{}", requests[2]);
}

#[tokio::test]
async fn execute_webhook_returns_the_message_only_when_waiting() {
    let server = Server::start(vec![
        reply("200 OK", message_json()),
        reply("204 No Content", ""),
    ])
    .await;
    let rest = rest(&server.base);

    let message = send(&rest, &execute(true)).await.unwrap().expect("message");
    assert_eq!(message.content, "hi");
    assert!(send(&rest, &execute(false)).await.unwrap().is_none());

    let requests = server.requests().await;
    assert!(
        requests[0].starts_with(&format!("post /webhooks/1/{WEBHOOK_TOKEN}?wait=true ")),
        "{}",
        requests[0]
    );
    assert!(
        requests[1].starts_with(&format!("post /webhooks/1/{WEBHOOK_TOKEN}?wait=false ")),
        "{}",
        requests[1]
    );
    for head in &requests {
        assert!(!head.contains("authorization"), "{head}");
    }
}

#[tokio::test]
async fn followup_with_a_file_is_multipart() {
    let server = Server::start(vec![reply("200 OK", message_json())]).await;
    // Followups are sent as a Webhook with the application ID and the interaction token
    let token = InteractionToken::new(INTERACTION_TOKEN);
    let followup = ExecuteWebhook::new(
        ApplicationId::new(7).cast(),
        WebhookToken::from(&token),
        model::ExecuteWebhook::default(),
    )
    .files(vec![File::new("a.txt", b"hello".to_vec())])
    .wait(true);
    send(&rest(&server.base), &followup).await.unwrap();

    let (head, body) = server.requests_with_bodies().await.remove(0);
    assert!(
        head.starts_with(&format!("post /webhooks/7/{INTERACTION_TOKEN}?wait=true ")),
        "{head}"
    );
    assert!(
        head.contains("content-type: multipart/form-data; boundary="),
        "{head}"
    );
    let body = String::from_utf8(body).unwrap();
    assert!(body.contains("name=\"payload_json\""), "{body}");
    assert!(
        body.contains("name=\"files[0]\"; filename=\"a.txt\"\r\n"),
        "{body}"
    );
    assert!(body.contains("\r\nhello\r\n"), "{body}");
}

#[tokio::test]
async fn webhook_tokens_never_appear_in_errors_or_debug() {
    let server = Server::start(vec![reply(
        "404 Not Found",
        r#"{"code":10015,"message":"Unknown Webhook"}"#,
    )])
    .await;
    let request = GetWebhookByToken::new(WebhookId::new(1), WebhookToken::new(WEBHOOK_TOKEN));
    let err = send(&rest(&server.base), &request).await.unwrap_err();
    server.requests().await;

    let callback = CreateInteractionResponse::new(
        InteractionId::new(5),
        InteractionToken::new(INTERACTION_TOKEN),
        InteractionResponse::Pong,
    );
    let text = format!(
        "{err} | {err:?} | {request:?} | {:?} | {callback:?} | {:?} | {:?}",
        request.route(),
        callback.route(),
        execute(true),
    );
    assert!(
        text.contains("/webhooks/{webhook_id}/{webhook_token}"),
        "{text}"
    );
    for secret in [WEBHOOK_TOKEN, INTERACTION_TOKEN] {
        assert!(!text.contains(secret), "{secret} leaked: {text}");
    }
}

#[tokio::test]
async fn reads_a_non_json_reply_from_the_slack_compatible_webhook() {
    // The OpenAPI spec says it is a JSON string, but it reportedly may come back as non-JSON (unconfirmed)
    let server = Server::start(vec![
        reply("200 OK", "ok").header("content-type", "text/plain; charset=utf-8"),
        reply("200 OK", r#""ok""#).header("content-type", "application/json"),
    ])
    .await;
    let rest = rest(&server.base);
    let body = SlackWebhook {
        text: Some("hi".into()),
        ..Default::default()
    };
    let request = ExecuteSlackCompatibleWebhook::new(
        WebhookId::new(1),
        WebhookToken::new(WEBHOOK_TOKEN),
        body,
    );

    let text = send(&rest, &request).await.unwrap();
    assert_eq!(text.bytes, b"ok");
    assert_eq!(
        text.content_type.as_deref(),
        Some("text/plain; charset=utf-8")
    );
    let json = send(&rest, &request).await.unwrap();
    assert_eq!(json.bytes, br#""ok""#);

    let (head, sent) = server.requests_with_bodies().await.remove(0);
    assert!(
        head.starts_with(&format!("post /webhooks/1/{WEBHOOK_TOKEN}/slack http/1.1")),
        "{head}"
    );
    assert!(!head.contains("authorization:"), "{head}");
    assert_eq!(sent, br#"{"text":"hi"}"#);
}

/// Editing command permissions sends a user access token as Bearer, not the bot token,
/// as the official docs say.
#[tokio::test]
async fn sets_command_permissions_with_the_bearer_token() {
    let server = Server::start(vec![reply(
        "200 OK",
        r#"{"id":"3","application_id":"1","guild_id":"2","permissions":[]}"#,
    )])
    .await;
    let request = SetGuildApplicationCommandPermissions::new(
        ApplicationId::new(1),
        model::GuildId::new(2),
        model::CommandId::new(3),
        model::EditCommandPermissions {
            permissions: Vec::new(),
        },
        "secret-user-token",
    );
    send(&rest(&server.base), &request).await.unwrap();

    let requests = server.requests().await;
    let head = &requests[0];
    assert!(
        head.starts_with("put /applications/1/guilds/2/commands/3/permissions http/1.1"),
        "{head}"
    );
    assert!(
        head.contains("authorization: bearer secret-user-token"),
        "{head}"
    );
    assert!(!head.contains(BOT_TOKEN), "{head}");
    assert!(!format!("{request:?}").contains("secret-user-token"));
}
