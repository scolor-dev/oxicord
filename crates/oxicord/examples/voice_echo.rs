//! 本物のトークンで VC に入り、ほかの人の声をそのまま送り返す (オウム返し)。
//! 受信 (復号・誰の声か) と送信 (暗号化・20 ms ごとの送信) の両方を確かめる。
//!
//!     DISCORD_TOKEN=... GUILD_ID=... VOICE_CHANNEL_ID=... cargo run -p oxicord --example voice_echo
//!
//! `ECHO_SECS` たつか Ctrl-C で VC から抜けて終わる。シャードを使うと、`GUILD_ID` の
//! シャードを通って VC に入る。
//! 受け取った人ごとのフレームの数、E2EE (DAVE) のバージョンとプライバシーコードを表示する。
//!
//! 環境変数:
//! - `DISCORD_TOKEN` (必須): bot のトークン。
//! - `GUILD_ID` (必須): 入る VC のサーバーの ID。
//! - `VOICE_CHANNEL_ID` (必須): 入る VC の ID。
//! - `ECHO_SECS` (任意。既定は 60): オウム返しを続ける秒数。
//! - `SHARDS` (任意。既定は 1 つの接続): シャードの数 (`2` など) か `recommended` (Discord の推奨の数)。
//! - `RUST_LOG` (任意。既定は `info`): ログの細かさ (`oxicord_voice=debug` などで細かくできる)。

use std::collections::{BTreeMap, BTreeSet};
use std::time::Duration;

use oxicord::model::{ChannelId, GuildId, UserId};
use oxicord::{Intents, Shards, VoiceEvent};

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

/// 必須の環境変数を読む。
fn env(name: &str) -> Result<String> {
    std::env::var(name).map_err(|_| format!("set {name}").into())
}

/// `SHARDS` を読む。なければ 1 つの接続。
fn shards_from_env() -> Result<Shards> {
    Ok(match std::env::var("SHARDS").as_deref() {
        Err(_) | Ok("") => Shards::Single,
        Ok("recommended") => Shards::Recommended,
        Ok(n) => Shards::Fixed(n.parse().map_err(|_| format!("invalid SHARDS: {n}"))?),
    })
}

/// `ECHO_SECS` を読む。なければ 60 秒。
fn echo_secs_from_env() -> Result<u64> {
    Ok(match std::env::var("ECHO_SECS").as_deref() {
        Err(_) | Ok("") => 60,
        Ok(n) => n.parse().map_err(|_| format!("invalid ECHO_SECS: {n}"))?,
    })
}

/// `RUST_LOG` を読む。なければ `default`。値がおかしければ、その名前を出して止める。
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
    let guild_id = env("GUILD_ID")?;
    let guild_id: GuildId = guild_id
        .parse()
        .map_err(|_| format!("invalid GUILD_ID: {guild_id}"))?;
    let channel_id = env("VOICE_CHANNEL_ID")?;
    let channel_id: ChannelId = channel_id
        .parse()
        .map_err(|_| format!("invalid VOICE_CHANNEL_ID: {channel_id}"))?;
    let secs = echo_secs_from_env()?;
    let shards = shards_from_env()?;

    let oxicord::Bot {
        discord,
        mut events,
        task,
    } = oxicord::builder(token)
        .intents(Intents::GUILDS | Intents::GUILD_VOICE_STATES)
        .shards(shards)
        .start()
        .await?;
    // すべてのシャードの Ready を待つ (シャードの Identify は間隔が空くので、
    // 入るサーバーのシャードがまだ繋がっていないことがある)
    let mut ready = BTreeSet::new();
    while ready.len() < discord.shards().total() as usize {
        match events.recv_with_shard().await {
            Some(e) if matches!(e.event, oxicord::Event::Ready(_)) => {
                println!("shard {} ready", e.shard);
                ready.insert(e.shard);
            }
            Some(_) => {}
            None => return Err("gateway stopped before ready".into()),
        }
    }
    // Gateway のイベントはこのあと使わないが、読んでおく
    tokio::spawn(async move { while events.recv().await.is_some() {} });

    println!(
        "joining {channel_id} in {guild_id} through shard {} of {} ...",
        discord.shards().shard_for(guild_id),
        discord.shards().total()
    );
    let mut voice = discord.join(guild_id, channel_id).await?;
    println!("joined; echoing for {secs} s (Ctrl-C to stop)");

    let mut frames: BTreeMap<Option<UserId>, u64> = BTreeMap::new();
    let mut sent = 0u64;
    let echo = async {
        while let Some(event) = voice.events.recv().await {
            match event {
                VoiceEvent::Audio(audio) => {
                    *frames.entry(audio.user_id).or_default() += 1;
                    if voice.handle.send_opus(audio.opus).await.is_ok() {
                        sent += 1;
                    }
                }
                VoiceEvent::Ready(r) => println!(
                    "voice ready: ssrc={} mode={} dave={}",
                    r.ssrc,
                    r.mode.as_str(),
                    r.dave_protocol_version
                ),
                VoiceEvent::DaveProtocolChanged(d) => println!(
                    "dave: version={} privacy_code={:?}",
                    d.version, d.privacy_code
                ),
                VoiceEvent::ClientsConnect(c) => println!("joined: {:?}", c.user_ids),
                VoiceEvent::ClientDisconnect(c) => println!("left: {}", c.user_id),
                VoiceEvent::Speaking(s) => {
                    println!("speaking: {} (ssrc {})", s.user_id, s.ssrc);
                }
                other => println!("{other:?}"),
            }
        }
    };
    tokio::select! {
        () = echo => println!("voice connection ended"),
        () = tokio::time::sleep(Duration::from_secs(secs)) => println!("time is up"),
        result = tokio::signal::ctrl_c() => {
            result?;
            println!("interrupted");
        }
    }

    for (user, n) in &frames {
        match user {
            Some(u) => println!("received from {u}: {n} frames"),
            None => println!("received from unknown ssrc: {n} frames"),
        }
    }
    println!("echoed: {sent} frames");

    discord.leave(guild_id).await?;
    match tokio::time::timeout(Duration::from_secs(5), voice.task).await {
        Ok(Ok(Ok(()))) => println!("voice closed"),
        Ok(Ok(Err(e))) => println!("voice ended: {e}"),
        other => println!("voice task: {other:?}"),
    }
    discord.shutdown();
    task.await??;
    println!("closed");
    Ok(())
}
