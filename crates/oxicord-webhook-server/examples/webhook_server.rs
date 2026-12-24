//! HTTP の受け口を立て、スラッシュコマンドに短いメッセージで答え、Webhook Events をログに出す。
//!
//!     DISCORD_PUBLIC_KEY=... WEBHOOK_SERVER_ADDR=127.0.0.1:8080 \
//!         cargo run -p oxicord-webhook-server --example webhook_server
//!
//! Discord は公開された HTTPS の URL にしか送らないので、前にトンネルを置く
//! (例: `cloudflared tunnel --url http://127.0.0.1:8080`)。開発者ポータルで
//! Interactions Endpoint URL に `https://<トンネルの URL>/interactions`、
//! Webhook Events の Endpoint URL に `https://<トンネルの URL>/events` を入れる。
//! 保存するときに Discord が PING を送ってくるので、このサーバーが動いている必要がある。
//!
//! Ctrl-C で止める。
//!
//! 環境変数:
//! - `DISCORD_PUBLIC_KEY` (必須): アプリの公開鍵 (開発者ポータルの General Information の Public Key)。
//! - `WEBHOOK_SERVER_ADDR` (任意。既定は `127.0.0.1:8080`): 待ち受けるアドレス。
//! - `RUST_LOG` (任意。既定は `info,oxicord_webhook_server=debug`): ログの細かさ。

use oxicord_model::{InteractionData, InteractionMessage, InteractionResponse, MessageFlags};
use oxicord_webhook_server::{Incoming, Verifier, WebhookServer, WebhookServerConfig};

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

/// 必須の環境変数を読む。
fn env(name: &str) -> Result<String> {
    std::env::var(name).map_err(|_| format!("set {name}").into())
}

/// `RUST_LOG` を読む。なければ `default`。値がおかしければ、その名前を出して止める。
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
