//! 本物のトークンで VC に入り、ほかの人の声をそのまま送り返す (オウム返し)。
//! 受信 (復号・誰の声か) と送信 (暗号化・20 ms ごとの送信) の両方を確かめる。
//!
//!     DISCORD_TOKEN=... GUILD_ID=... VOICE_CHANNEL_ID=... cargo run -p discord --example voice_echo
//!
//! `ECHO_SECS` (既定 60 秒) たつか Ctrl-C で VC から抜けて終わる。
//! `SHARDS` (数か `recommended`。既定は 1 つの接続) でシャードを使うと、`GUILD_ID` の
//! シャードを通って VC に入る。
//! 受け取った人ごとのフレームの数、E2EE (DAVE) のバージョンとプライバシーコードを表示する。
//! ログは `RUST_LOG` で細かさを変えられる (既定は info)。

use std::collections::BTreeMap;
use std::time::Duration;

use discord::model::{ChannelId, GuildId, UserId};
use discord::{Intents, Shards, VoiceEvent};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // ログ (既定は info。`RUST_LOG=discord_voice=debug` などで細かくできる)
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env().unwrap_or_else(|_| "info".into()),
        )
        .init();
    let token = std::env::var("DISCORD_TOKEN")?;
    let guild_id: GuildId = std::env::var("GUILD_ID")?.parse()?;
    let channel_id: ChannelId = std::env::var("VOICE_CHANNEL_ID")?.parse()?;
    let secs: u64 = std::env::var("ECHO_SECS")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(60);
    let shards = match std::env::var("SHARDS").as_deref() {
        Err(_) | Ok("") => Shards::Single,
        Ok("recommended") => Shards::Recommended,
        Ok(n) => Shards::Fixed(n.parse().map_err(|_| format!("invalid SHARDS: {n}"))?),
    };

    let discord::Bot {
        discord,
        mut events,
        task,
    } = discord::builder(token)
        .intents(Intents::GUILDS | Intents::GUILD_VOICE_STATES)
        .shards(shards)
        .start()
        .await?;
    // すべてのシャードの Ready を待つ (シャードの Identify は間隔が空くので、
    // 入るサーバーのシャードがまだ繋がっていないことがある)
    let mut ready = std::collections::BTreeSet::new();
    while ready.len() < discord.shards().total() as usize {
        match events.recv_with_shard().await {
            Some(e) if matches!(e.event, discord::Event::Ready(_)) => {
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
                VoiceEvent::DaveProtocolChanged {
                    version,
                    privacy_code,
                } => println!("dave: version={version} privacy_code={privacy_code:?}"),
                VoiceEvent::ClientsConnect { user_ids } => println!("joined: {user_ids:?}"),
                VoiceEvent::ClientDisconnect { user_id } => println!("left: {user_id}"),
                VoiceEvent::Speaking { user_id, ssrc, .. } => {
                    println!("speaking: {user_id} (ssrc {ssrc})");
                }
                other => println!("{other:?}"),
            }
        }
    };
    tokio::select! {
        () = echo => println!("voice connection ended"),
        () = tokio::time::sleep(Duration::from_secs(secs)) => println!("time is up"),
        _ = tokio::signal::ctrl_c() => println!("interrupted"),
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
