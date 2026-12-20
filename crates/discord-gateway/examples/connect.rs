//! 本物のトークンで Gateway に繋いで確かめる。
//!
//!     DISCORD_TOKEN=... cargo run -p discord-gateway --example connect
//!
//! Ready と、最初のいくつかのイベントを表示し、ハートビートの往復時間を測ってから閉じる。

use std::time::Duration;

use discord_gateway::{Event, Gateway, GatewayConfig, Intents};
use discord_rest::Rest;
use discord_rest::endpoints::GetGatewayBot;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let token = std::env::var("DISCORD_TOKEN")?;
    // 接続先は REST で聞く (Gateway は REST に依存しないので、ここで繋ぐ)
    let url = Rest::new(&token)?.send(&GetGatewayBot).await?.url;

    let intents = Intents::GUILDS | Intents::GUILD_VOICE_STATES | Intents::GUILD_MESSAGES;
    let Gateway {
        handle,
        mut events,
        task,
    } = Gateway::spawn(GatewayConfig::new(&token, intents).url(url));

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
                    println!("event: {} (seq {}, {} bytes)", d.name, d.seq, d.raw().len())
                }
                other => println!("{other:?}"),
            }
        }
    };
    // 最初のハートビートが返るまで (最長でハートビート間隔の 1 回分) 待つ
    let _ = tokio::time::timeout(Duration::from_secs(50), async {
        tokio::select! {
            _ = watch => {}
            _ = async {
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
