//! 本物のトークンで REST を叩いて確かめる。
//!
//!     DISCORD_TOKEN=... cargo run -p discord-rest --example whoami
//!
//! 環境変数:
//! - `DISCORD_TOKEN` (必須): bot のトークン。
//! - `RUST_LOG` (任意。既定は `info`): ログの細かさ。

use discord_rest::Rest;
use discord_rest::endpoints::{GetBotGateway, GetMyUser};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env().unwrap_or_else(|_| "info".into()),
        )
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
