//! 本物のトークンで REST を叩いて確かめる。
//!
//!     DISCORD_TOKEN=... cargo run -p discord-rest --example whoami

use discord_rest::Rest;
use discord_rest::endpoints::{GetCurrentUser, GetGatewayBot};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let token = std::env::var("DISCORD_TOKEN")?;
    let rest = Rest::new(&token)?;

    let me = rest.send(&GetCurrentUser).await?;
    println!("bot: {} ({}) id={}", me.display_name(), me.username, me.id);

    let gw = rest.send(&GetGatewayBot).await?;
    let limit = gw.session_start_limit;
    println!(
        "gateway: {} shards={} identify remaining={}/{} (max_concurrency={})",
        gw.url, gw.shards, limit.remaining, limit.total, limit.max_concurrency
    );
    Ok(())
}
