//! Starts the bot with a real token to check it (both REST and the Gateway).
//!
//!     DISCORD_TOKEN=... cargo run -p oxicord --example connect
//!
//! Goes through the startup steps (checking the token and remaining identifies → starting the
//! Gateway), prints Ready, the first few events (typed), our own info over REST and the heartbeat
//! round-trip time, then closes. With shards, events are printed with the number of the shard they
//! arrived on, and it waits until heartbeats return on every shard.
//!
//!     DISCORD_TOKEN=... GATEWAY_ENCODING=etf GATEWAY_COMPRESS=zlib-stream SHARDS=2 \
//!         cargo run -p oxicord --example connect
//!
//! Environment variables:
//! - `DISCORD_TOKEN` (required): the bot token.
//! - `SHARDS` (optional; a single connection by default): the number of shards (`2`, etc.) or
//!   `recommended` (the number Discord recommends).
//! - `GATEWAY_ENCODING` (optional; `json` by default): the payload format. `json` or `etf`.
//! - `GATEWAY_COMPRESS` (optional; no compression by default): transport compression.
//!   `zlib-stream` or `zstd-stream`.
//! - `RUST_LOG` (optional; `info` by default): log verbosity. Shard numbers also appear in logs.

use std::cell::Cell;
use std::time::Duration;

use oxicord::endpoints::GetMyUser;
use oxicord::{Compression, DispatchEvent, Encoding, Event, Intents, Shards};

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

/// Reads a required environment variable.
fn env(name: &str) -> Result<String> {
    std::env::var(name).map_err(|_| format!("set {name}").into())
}

/// Reads `SHARDS`. A single connection if unset.
fn shards_from_env() -> Result<Shards> {
    Ok(match std::env::var("SHARDS").as_deref() {
        Err(_) | Ok("") => Shards::Single,
        Ok("recommended") => Shards::Recommended,
        Ok(n) => Shards::Fixed(n.parse().map_err(|_| format!("invalid SHARDS: {n}"))?),
    })
}

/// Reads `GATEWAY_ENCODING`. JSON if unset.
fn encoding_from_env() -> Result<Encoding> {
    Ok(match std::env::var("GATEWAY_ENCODING").as_deref() {
        Err(_) | Ok("" | "json") => Encoding::Json,
        Ok("etf") => Encoding::Etf,
        Ok(other) => return Err(format!("invalid GATEWAY_ENCODING: {other}").into()),
    })
}

/// Reads `GATEWAY_COMPRESS`. No compression if unset.
fn compression_from_env() -> Result<Compression> {
    Ok(match std::env::var("GATEWAY_COMPRESS").as_deref() {
        Err(_) | Ok("") => Compression::None,
        Ok("zlib-stream") => Compression::ZlibStream,
        Ok("zstd-stream") => Compression::ZstdStream,
        Ok(other) => return Err(format!("invalid GATEWAY_COMPRESS: {other}").into()),
    })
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
        .with_env_filter(log_filter("info")?)
        .init();
    let token = env("DISCORD_TOKEN")?;
    let shards = shards_from_env()?;
    let encoding = encoding_from_env()?;
    let compression = compression_from_env()?;
    println!("shards: {shards:?}, encoding: {encoding:?}, compression: {compression:?}");
    let intents = Intents::GUILDS | Intents::GUILD_VOICE_STATES | Intents::GUILD_MESSAGES;
    let oxicord::Bot {
        discord,
        mut events,
        task,
    } = oxicord::builder(token)
        .intents(intents)
        .shards(shards)
        .encoding(encoding)
        .compression(compression)
        .start()
        .await?;
    println!("running {} shard(s)", discord.shards().total());

    let me = discord.rest().send(&GetMyUser).await?;
    println!("rest: {} (id {})", me.display_name(), me.id);

    // The number of shards that have received Ready
    let ready_shards = Cell::new(0u32);
    let watch = async {
        while let Some(oxicord::ShardEvent { shard, event }) = events.recv_with_shard().await {
            match event {
                Event::Ready(ready) => {
                    ready_shards.set(ready_shards.get() + 1);
                    println!(
                        "[shard {shard}] ready: {} (app {}) guilds={}",
                        ready.user.display_name(),
                        ready.application.id,
                        ready.guilds.len()
                    );
                }
                Event::Dispatch(DispatchEvent::GuildCreate(guild)) => match guild {
                    oxicord::model::GuildCreate::Available(g) => println!(
                        "[shard {shard}] guild: {} (channels={}, members={}; routed to shard {})",
                        g.name,
                        g.channels.len(),
                        g.members.len(),
                        discord.shards().shard_for(g.id),
                    ),
                    oxicord::model::GuildCreate::Unavailable(g) => {
                        println!("[shard {shard}] guild: {} (unavailable)", g.id);
                    }
                    other => println!("[shard {shard}] guild: {other:?}"),
                },
                Event::Dispatch(event) => {
                    println!("[shard {shard}] event: {}", event.name().as_str());
                }
                Event::Undecodable(u) => {
                    println!(
                        "[shard {shard}] undecodable: {} ({})",
                        u.dispatch.name, u.error
                    );
                }
                other => println!("[shard {shard}] {other:?}"),
            }
        }
    };
    // Wait for Ready on every shard and the first heartbeat round trip. Shard identifies are
    // spaced out to match max_concurrency (5 seconds each if 1), so wait that much longer.
    // Heartbeats are sent while waiting too, so the round-trip time alone does not mean Ready
    // has arrived
    let shards = discord.shards().clone();
    let wait = Duration::from_secs(50 + 5 * u64::from(shards.total()));
    let _ = tokio::time::timeout(wait, async {
        tokio::select! {
            () = watch => {}
            () = async {
                while ready_shards.get() < shards.total()
                    || shards.iter().any(|(_, s)| s.latency().is_none())
                {
                    tokio::time::sleep(Duration::from_millis(200)).await;
                }
            } => {}
        }
    })
    .await;
    // Keep reading a little longer so the GUILD_CREATE that arrives right after Ready is shown too
    let _ = tokio::time::timeout(Duration::from_secs(2), async {
        while let Some(oxicord::ShardEvent { shard, event }) = events.recv_with_shard().await {
            if let Event::Dispatch(DispatchEvent::GuildCreate(
                oxicord::model::GuildCreate::Available(g),
            )) = event
            {
                println!(
                    "[shard {shard}] guild: {} (routed to shard {})",
                    g.name,
                    discord.shards().shard_for(g.id)
                );
            }
        }
    })
    .await;
    for (id, shard) in shards.iter() {
        println!("shard {id} latency: {:?}", shard.latency());
    }

    discord.shutdown();
    task.await??;
    println!("closed");
    Ok(())
}
