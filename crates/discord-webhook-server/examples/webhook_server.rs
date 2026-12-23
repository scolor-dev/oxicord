//! HTTP の受け口を立て、スラッシュコマンドに短いメッセージで答え、Webhook Events をログに出す。
//!
//!     DISCORD_PUBLIC_KEY=... WEBHOOK_SERVER_ADDR=127.0.0.1:8080 \
//!         cargo run -p discord-webhook-server --example webhook_server
//!
//! Discord は公開された HTTPS の URL にしか送らないので、前にトンネルを置く
//! (例: `cloudflared tunnel --url http://127.0.0.1:8080`)。開発者ポータルで
//! Interactions Endpoint URL に `https://<トンネルの URL>/interactions`、
//! Webhook Events の Endpoint URL に `https://<トンネルの URL>/events` を入れる。
//! 保存するときに Discord が PING を送ってくるので、このサーバーが動いている必要がある。
//!
//! Ctrl-C で止める。

use discord_model::{InteractionData, InteractionMessage, InteractionResponse, MessageFlags};
use discord_webhook_server::{Incoming, ServerConfig, Verifier, WebhookServer};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "info,discord_webhook_server=debug".into()),
        )
        .init();

    let public_key = std::env::var("DISCORD_PUBLIC_KEY")?;
    let addr = std::env::var("WEBHOOK_SERVER_ADDR").unwrap_or_else(|_| "127.0.0.1:8080".into());
    let verifier = Verifier::new(&public_key)?;
    let WebhookServer {
        handle,
        mut events,
        task,
    } = WebhookServer::bind(addr, ServerConfig::new(verifier)).await?;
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
                        content: Some(format!("/{name} を HTTP で受け取りました")),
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
