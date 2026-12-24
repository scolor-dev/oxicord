//! Runs the HTTP endpoints, answers slash commands with a short message and logs Webhook Events.
//!
//!     DISCORD_PUBLIC_KEY=... WEBHOOK_SERVER_ADDR=127.0.0.1:8080 \
//!         cargo run -p oxicord-webhook-server --example webhook_server
//!
//! Discord only sends to public HTTPS URLs, so put a tunnel in front
//! (e.g. `cloudflared tunnel --url http://127.0.0.1:8080`). In the Developer Portal, set the
//! Interactions Endpoint URL to `https://<tunnel URL>/interactions` and the Webhook Events
//! Endpoint URL to `https://<tunnel URL>/events`.
//! Discord sends a PING when saving, so this server needs to be running.
//!
//! Stop it with Ctrl-C.
//!
//! Environment variables:
//! - `DISCORD_PUBLIC_KEY` (required): the app's public key (the Public Key under General
//!   Information in the Developer Portal).
//! - `WEBHOOK_SERVER_ADDR` (optional; `127.0.0.1:8080` by default): the address to listen on.
//! - `RUST_LOG` (optional; `info,oxicord_webhook_server=debug` by default): log verbosity.

use oxicord_model::{InteractionData, InteractionMessage, InteractionResponse, MessageFlags};
use oxicord_webhook_server::{Incoming, Verifier, WebhookServer, WebhookServerConfig};

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

/// Reads a required environment variable.
fn env(name: &str) -> Result<String> {
    std::env::var(name).map_err(|_| format!("set {name}").into())
}

/// Reads `RUST_LOG`. `default` if unset. If the value is invalid, stops with an error naming it.
fn log_filter(default: &str) -> Result<tracing_subscriber::EnvFilter> {
    match std::env::var("RUST_LOG").as_deref() {
        Err(_) | Ok("") => Ok(default.into()),
        Ok(value) => tracing_subscriber::EnvFilter::try_new(value)
            .map_err(|e| format!("invalid RUST_LOG: {e}").into()),
    }
}

#[tokio::main]
async fn main() -> Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(log_filter("info,oxicord_webhook_server=debug")?)
        .init();

    let public_key = env("DISCORD_PUBLIC_KEY")?;
    let addr = match std::env::var("WEBHOOK_SERVER_ADDR").as_deref() {
        Err(_) | Ok("") => "127.0.0.1:8080".to_owned(),
        Ok(addr) => addr.to_owned(),
    };
    let verifier =
        Verifier::new(&public_key).map_err(|e| format!("invalid DISCORD_PUBLIC_KEY: {e}"))?;
    let WebhookServer {
        handle,
        mut events,
        task,
    } = WebhookServer::bind(addr.as_str(), WebhookServerConfig::new(verifier))
        .await
        .map_err(|e| format!("failed to listen on WEBHOOK_SERVER_ADDR ({addr}): {e}"))?;
    println!("listening on http://{}", handle.local_addr());

    let serve = async {
        while let Some(incoming) = events.recv().await {
            match incoming {
                Incoming::Interaction(pending) => {
                    let name = match &pending.interaction.data {
                        Some(InteractionData::Command(command)) => command.name.clone(),
                        _ => "(not a command)".into(),
                    };
                    let user = pending
                        .interaction
                        .author()
                        .map_or_else(|| "someone".into(), |u| u.display_name().to_owned());
                    println!("interaction: /{name} by {user}");
                    let reply = InteractionMessage {
                        content: Some(format!("received /{name} over HTTP")),
                        flags: Some(MessageFlags::EPHEMERAL),
                        ..Default::default()
                    };
                    if let Err(late) =
                        pending.respond(InteractionResponse::ChannelMessageWithSource(reply))
                    {
                        println!("too late: {late}");
                    }
                }
                Incoming::Event(event) => match event.decode() {
                    Ok(decoded) => println!("webhook event: {decoded:?}"),
                    Err(e) => println!(
                        "webhook event {} (unreadable: {e})",
                        event.event.kind.as_str()
                    ),
                },
                other => println!("{other:?}"),
            }
        }
    };
    tokio::select! {
        () = serve => {}
        result = tokio::signal::ctrl_c() => result?,
    }

    handle.shutdown();
    task.await?;
    println!("stopped");
    Ok(())
}
