//! Tries the REST API with a real token.
//!
//!     DISCORD_TOKEN=... cargo run -p oxicord-rest --example whoami
//!
//! Environment variables:
//! - `DISCORD_TOKEN` (required): the bot token.
//! - `RUST_LOG` (optional, default `info`): the log verbosity.

use oxicord_rest::Rest;
use oxicord_rest::endpoints::{GetBotGateway, GetMyUser};

/// Reads `RUST_LOG`, or `default` if unset. If the value is invalid, stops and names the variable.
fn log_filter(default: &str) -> Result<tracing_subscriber::EnvFilter, Box<dyn std::error::Error>> {
    match std::env::var("RUST_LOG").as_deref() {
        Err(_) | Ok("") => Ok(default.into()),
        Ok(value) => tracing_subscriber::EnvFilter::try_new(value)
            .map_err(|e| format!("invalid RUST_LOG: {e}").into()),
    }
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    tracing_subscriber::fmt()
        .with_env_filter(log_filter("info")?)
        .init();

    let token = std::env::var("DISCORD_TOKEN").map_err(|_| "set DISCORD_TOKEN")?;
    let rest = Rest::new(&token)?;

    let me = rest.send(&GetMyUser).await?;
    println!("bot: {} ({}) id={}", me.display_name(), me.username, me.id);

    let gw = rest.send(&GetBotGateway).await?;
    let limit = gw.session_start_limit;
    println!(
        "gateway: {} shards={} identify remaining={}/{} (max_concurrency={})",
        gw.url, gw.shards, limit.remaining, limit.total, limit.max_concurrency
    );
    Ok(())
}
