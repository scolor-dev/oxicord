//! 本物のトークンで bot を起動して確かめる (REST と Gateway の両方)。
//!
//!     DISCORD_TOKEN=... cargo run -p discord --example connect
//!
//! 起動の段取り (トークンと Identify の残り回数の確認 → Gateway の起動) を通し、
//! Ready と最初のいくつかのイベント (型にしたもの)、REST での自分の情報、ハートビートの往復時間を
//! 表示してから閉じる。
//!
//! `SHARDS` でシャードの数を選べる。数 (`2` など) か `recommended` (Discord の推奨の数)。
//! 既定は 1 つの接続。イベントには届いたシャードの番号を付けて表示し、すべてのシャードの
//! ハートビートが返るまで待つ。
//!
//!     DISCORD_TOKEN=... SHARDS=2 cargo run -p discord --example connect
//!
//! `GATEWAY_ENCODING` (`json` か `etf`) でペイロードの形を、`GATEWAY_COMPRESS`
//! (`zlib-stream` か `zstd-stream`) で通信の圧縮を選べる。既定は JSON で圧縮しない。
//!
//!     DISCORD_TOKEN=... GATEWAY_ENCODING=etf GATEWAY_COMPRESS=zlib-stream SHARDS=2 \
//!         cargo run -p discord --example connect
//!
//! ログは `RUST_LOG` で細かさを変えられる (既定は info。シャードの番号もログに出る)。

use std::time::Duration;

use discord::endpoints::GetMyUser;
use discord::{Compression, DispatchEvent, Encoding, Event, Intents, Shards};

/// `SHARDS` を読む。なければ 1 つの接続。
fn shards_from_env() -> Result<Shards, Box<dyn std::error::Error>> {
    Ok(match std::env::var("SHARDS").as_deref() {
        Err(_) | Ok("") => Shards::Single,
        Ok("recommended") => Shards::Recommended,
        Ok(n) => Shards::Fixed(n.parse().map_err(|_| format!("invalid SHARDS: {n}"))?),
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

/// `GATEWAY_COMPRESS` を読む。なければ圧縮しない。
fn compression_from_env() -> Result<Compression, Box<dyn std::error::Error>> {
    Ok(match std::env::var("GATEWAY_COMPRESS").as_deref() {
        Err(_) | Ok("") => Compression::None,
        Ok("zlib-stream") => Compression::ZlibStream,
        Ok("zstd-stream") => Compression::ZstdStream,
        Ok(other) => return Err(format!("unknown GATEWAY_COMPRESS: {other}").into()),
    })
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env().unwrap_or_else(|_| "info".into()),
        )
        .init();
    let token = std::env::var("DISCORD_TOKEN")?;
    let shards = shards_from_env()?;
    let encoding = encoding_from_env()?;
    let compression = compression_from_env()?;
    println!("shards: {shards:?}, encoding: {encoding:?}, compression: {compression:?}");
    let intents = Intents::GUILDS | Intents::GUILD_VOICE_STATES | Intents::GUILD_MESSAGES;
    let discord::Bot {
        discord,
        mut events,
        task,
    } = discord::builder(token)
        .intents(intents)
        .shards(shards)
        .encoding(encoding)
        .compression(compression)
        .start()
        .await?;
    println!("running {} shard(s)", discord.shards().total());

    let me = discord.rest().send(&GetMyUser).await?;
    println!("rest: {} (id {})", me.display_name(), me.id);

    // Ready が届いたシャードの数
    let ready_shards = std::cell::Cell::new(0u32);
    let watch = async {
        while let Some(discord::ShardEvent { shard, event }) = events.recv_with_shard().await {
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
                    discord::model::GuildCreate::Available(g) => println!(
                        "[shard {shard}] guild: {} (channels={}, members={}; routed to shard {})",
                        g.name,
                        g.channels.len(),
                        g.members.len(),
                        discord.shards().shard_for(g.id),
                    ),
                    discord::model::GuildCreate::Unavailable(g) => {
                        println!("[shard {shard}] guild: {} (unavailable)", g.id);
                    }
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
    // すべてのシャードの Ready と、最初のハートビートの往復を待つ。シャードの Identify は
    // max_concurrency に合わせて間隔が空く (1 なら 5 秒ずつ) ので、そのぶん長めに待つ。
    // 待っている間もハートビートは送るので、往復時間だけでは Ready を待ったことにならない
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
    // Ready のすぐあとに届く GUILD_CREATE も見えるよう、少しだけ読み続ける
    let _ = tokio::time::timeout(Duration::from_secs(2), async {
        while let Some(discord::ShardEvent { shard, event }) = events.recv_with_shard().await {
            if let Event::Dispatch(DispatchEvent::GuildCreate(
                discord::model::GuildCreate::Available(g),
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
