//! 本物のトークンで bot を起動して確かめる (REST と Gateway の両方)。
//!
//!     DISCORD_TOKEN=... cargo run -p discord --example connect
//!
//! 起動の段取り (トークンと Identify の残り回数の確認 → Gateway の起動) を通し、
//! Ready と最初のいくつかのイベント (型にしたもの)、REST での自分の情報、ハートビートの往復時間を
//! 表示してから閉じる。

use std::time::Duration;

use discord::endpoints::GetMyUser;
use discord::{DispatchEvent, Event, Intents};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let token = std::env::var("DISCORD_TOKEN")?;
    let intents = Intents::GUILDS | Intents::GUILD_VOICE_STATES | Intents::GUILD_MESSAGES;
    let discord::Bot {
        discord,
        mut events,
        task,
    } = discord::builder(token).intents(intents).start().await?;

    let me = discord.rest().send(&GetMyUser).await?;
    println!("rest: {} (id {})", me.display_name(), me.id);

    let watch = async {
        while let Some(event) = events.recv().await {
            match event {
                Event::Ready(ready) => println!(
                    "ready: {} (app {}) guilds={}",
                    ready.user.display_name(),
                    ready.application.id,
                    ready.guilds.len()
                ),
                Event::Dispatch(DispatchEvent::GuildCreate(guild)) => match guild {
                    discord::model::GuildCreate::Available(g) => println!(
                        "guild: {} (channels={}, members={})",
                        g.name,
                        g.channels.len(),
                        g.members.len()
                    ),
                    discord::model::GuildCreate::Unavailable(g) => {
                        println!("guild: {} (unavailable)", g.id);
                    }
                },
                Event::Dispatch(event) => println!("event: {}", event.name().as_str()),
                Event::Undecodable(u) => {
                    println!("undecodable: {} ({})", u.dispatch.name, u.error);
                }
                other => println!("{other:?}"),
            }
        }
    };
    // 最初のハートビートが返るまで (最長でハートビート間隔の 1 回分) 待つ
    let gateway = discord.gateway().clone();
    let _ = tokio::time::timeout(Duration::from_secs(50), async {
        tokio::select! {
            () = watch => {}
            () = async {
                while gateway.latency().is_none() {
                    tokio::time::sleep(Duration::from_millis(200)).await;
                }
            } => {}
        }
    })
    .await;
    println!("latency: {:?}", gateway.latency());

    discord.shutdown();
    task.await??;
    println!("closed");
    Ok(())
}
