//! 本物のトークンで Gateway だけに繋いで確かめる。
//!
//!     DISCORD_TOKEN=... cargo run -p oxicord-gateway --example gateway
//!
//! 既定の接続先 (`DEFAULT_URL`) に繋ぎ、Ready と最初のいくつかのイベントを表示し、
//! ハートビートの往復時間を測ってから閉じる。
//! REST で接続先を聞いてから起動する本来の段取りは、oxicord crate の example で確かめる。
//!
//! 環境変数:
//! - `DISCORD_TOKEN` (必須): bot のトークン。
//! - `GATEWAY_COMPRESS` (任意。既定は圧縮しない): 通信の圧縮。`zlib-stream` か `zstd-stream`。
//! - `GATEWAY_ENCODING` (任意。既定は `json`): ペイロードの形。`json` か `etf`。
//! - `RUST_LOG` (任意。既定は `info`): ログの細かさ。
//!
//! 圧縮と ETF は一緒に使える。
//!
//!     DISCORD_TOKEN=... GATEWAY_ENCODING=etf GATEWAY_COMPRESS=zstd-stream \
//!         cargo run -p oxicord-gateway --example gateway

use std::time::Duration;

use oxicord_gateway::{Compression, Encoding, Gateway, GatewayConfig, GatewayEvent, Intents};

/// `GATEWAY_COMPRESS` を読む。なければ圧縮しない。
fn compression_from_env() -> Result<Compression, Box<dyn std::error::Error>> {
    Ok(match std::env::var("GATEWAY_COMPRESS").as_deref() {
        Err(_) | Ok("") => Compression::None,
        Ok("zlib-stream") => Compression::ZlibStream,
        Ok("zstd-stream") => Compression::ZstdStream,
        Ok(other) => return Err(format!("unknown GATEWAY_COMPRESS: {other}").into()),
    })
}

/// `GATEWAY_ENCODING` を読む。なければ JSON。
fn encoding_from_env() -> Result<Encoding, Box<dyn std::error::Error>> {
    Ok(match std::env::var("GATEWAY_ENCODING").as_deref() {
        Err(_) | Ok("" | "json") => Encoding::Json,
        Ok("etf") => Encoding::Etf,
        Ok(other) => return Err(format!("unknown GATEWAY_ENCODING: {other}").into()),
    })
}

/// `RUST_LOG` を読む。なければ `default`。値がおかしければ、その名前を出して止める。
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
                    // ETF でも JSON に直してあり、型にできる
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
    // 最初のハートビートが返るまで (最長でハートビート間隔の 1 回分) 待つ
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
