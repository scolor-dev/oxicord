//! 本物のトークンで Gateway だけに繋いで確かめる。
//!
//!     DISCORD_TOKEN=... cargo run -p discord-gateway --example gateway
//!
//! `GATEWAY_COMPRESS` に `zlib-stream` か `zstd-stream` を入れると、通信を圧縮して受け取る
//! (既定は圧縮しない)。`GATEWAY_ENCODING` に `etf` を入れると、ETF でやり取りする
//! (既定は `json`)。両方を一緒に使える。
//!
//!     DISCORD_TOKEN=... GATEWAY_ENCODING=etf GATEWAY_COMPRESS=zstd-stream \
//!         cargo run -p discord-gateway --example gateway
//!
//! 既定の接続先 (`DEFAULT_URL`) に繋ぎ、Ready と最初のいくつかのイベントを表示し、
//! ハートビートの往復時間を測ってから閉じる。
//! REST で接続先を聞いてから起動する本来の段取りは、discord crate の example で確かめる。

use std::time::Duration;

use discord_gateway::{Compression, Encoding, Event, Gateway, GatewayConfig, Intents};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let token = std::env::var("DISCORD_TOKEN")?;
    let compression = match std::env::var("GATEWAY_COMPRESS").as_deref() {
        Ok("zlib-stream") => Compression::ZlibStream,
        Ok("zstd-stream") => Compression::ZstdStream,
        Ok(other) if !other.is_empty() => {
            return Err(format!("unknown GATEWAY_COMPRESS: {other}").into());
        }
        _ => Compression::None,
    };
    let encoding = match std::env::var("GATEWAY_ENCODING").as_deref() {
        Ok("etf") => Encoding::Etf,
        Err(_) | Ok("" | "json") => Encoding::Json,
        Ok(other) => return Err(format!("unknown GATEWAY_ENCODING: {other}").into()),
    };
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
                Event::Ready(ready) => println!(
                    "ready: {} (app {}) guilds={}",
                    ready.user.display_name(),
                    ready.application.id,
                    ready.guilds.len()
                ),
                Event::Dispatch(d) => {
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
