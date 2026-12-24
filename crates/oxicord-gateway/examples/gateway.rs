//! Connects only to the Gateway with a real token to check it.
//!
//!     DISCORD_TOKEN=... cargo run -p oxicord-gateway --example gateway
//!
//! Connects to the default URL (`DEFAULT_URL`), prints Ready and the first few events,
//! measures the heartbeat round-trip time, and then closes.
//! The proper sequence of asking REST for the URL before starting is checked by the oxicord crate's example.
//!
//! Environment variables:
//! - `DISCORD_TOKEN` (required): the bot token.
//! - `GATEWAY_COMPRESS` (optional; no compression by default): transport compression, `zlib-stream` or `zstd-stream`.
//! - `GATEWAY_ENCODING` (optional; `json` by default): the payload format, `json` or `etf`.
//! - `RUST_LOG` (optional; `info` by default): the log verbosity.
//!
//! Compression and ETF can be used together.
//!
//!     DISCORD_TOKEN=... GATEWAY_ENCODING=etf GATEWAY_COMPRESS=zstd-stream \
//!         cargo run -p oxicord-gateway --example gateway

use std::time::Duration;

use oxicord_gateway::{Compression, Encoding, Gateway, GatewayConfig, GatewayEvent, Intents};

/// Reads `GATEWAY_COMPRESS`. If unset, no compression.
fn compression_from_env() -> Result<Compression, Box<dyn std::error::Error>> {
    Ok(match std::env::var("GATEWAY_COMPRESS").as_deref() {
        Err(_) | Ok("") => Compression::None,
        Ok("zlib-stream") => Compression::ZlibStream,
        Ok("zstd-stream") => Compression::ZstdStream,
        Ok(other) => return Err(format!("unknown GATEWAY_COMPRESS: {other}").into()),
    })
}

/// Reads `GATEWAY_ENCODING`. If unset, JSON.
fn encoding_from_env() -> Result<Encoding, Box<dyn std::error::Error>> {
    Ok(match std::env::var("GATEWAY_ENCODING").as_deref() {
        Err(_) | Ok("" | "json") => Encoding::Json,
        Ok("etf") => Encoding::Etf,
        Ok(other) => return Err(format!("unknown GATEWAY_ENCODING: {other}").into()),
    })
}

/// Reads `RUST_LOG`. If unset, uses `default`. If the value is invalid, stops with its name.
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
    let compression = compression_from_env()?;
    let encoding = encoding_from_env()?;
    println!("compression: {compression:?}, encoding: {encoding:?}");

    let intents = Intents::GUILDS | Intents::GUILD_VOICE_STATES | Intents::GUILD_MESSAGES;
    let Gateway {
        handle,
        mut events,
        task,
    } = Gateway::spawn(
        GatewayConfig::new(token, intents)
            .compression(compression)
            .encoding(encoding),
    );

    let watch = async {
        while let Some(event) = events.recv().await {
            match event {
                GatewayEvent::Ready(ready) => println!(
                    "ready: {} (app {}) guilds={}",
                    ready.user.display_name(),
                    ready.application.id,
                    ready.guilds.len()
                ),
                GatewayEvent::Dispatch(d) => {
                    // Even ETF is converted to JSON, so it can be turned into a type
                    let typed = match d.event() {
                        Ok(_) => "typed",
                        Err(_) => "undecodable",
                    };
                    println!(
                        "event: {} (seq {}, {} bytes as json, {typed})",
                        d.name,
                        d.seq,
                        d.raw().len()
                    );
                }
                other => println!("{other:?}"),
            }
        }
    };
    // Wait until the first heartbeat returns (at most one heartbeat interval)
    let _ = tokio::time::timeout(Duration::from_secs(50), async {
        tokio::select! {
            () = watch => {}
            () = async {
                while handle.latency().is_none() {
                    tokio::time::sleep(Duration::from_millis(200)).await;
                }
            } => {}
        }
    })
    .await;
    println!("latency: {:?}", handle.latency());

    handle.shutdown();
    task.await??;
    println!("closed");
    Ok(())
}
