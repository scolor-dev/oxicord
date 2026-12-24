//! Joins a voice channel with a real token and sends other people's voices straight back (echo).
//! Checks both receiving (decryption, whose voice it is) and sending (encryption, sending every 20
//! ms).
//!
//!     DISCORD_TOKEN=... GUILD_ID=... VOICE_CHANNEL_ID=... cargo run -p oxicord --example
//!     voice_echo
//!
//! After `ECHO_SECS` or on Ctrl-C it leaves the voice channel and exits. With shards, it joins the
//! voice channel through the shard of `GUILD_ID`.
//! Prints the number of frames received per person, and the E2EE (DAVE) version and privacy code.
//!
//! Environment variables:
//! - `DISCORD_TOKEN` (required): the bot token.
//! - `GUILD_ID` (required): the ID of the guild of the voice channel to join.
//! - `VOICE_CHANNEL_ID` (required): the ID of the voice channel to join.
//! - `ECHO_SECS` (optional; 60 by default): how many seconds to keep echoing.
//! - `SHARDS` (optional; a single connection by default): the number of shards (`2`, etc.) or
//!   `recommended` (the number Discord recommends).
//! - `RUST_LOG` (optional; `info` by default): log verbosity (`oxicord_voice=debug`, etc. for more
//!   detail).

use std::collections::{BTreeMap, BTreeSet};
use std::time::Duration;

use oxicord::model::{ChannelId, GuildId, UserId};
use oxicord::{Intents, Shards, VoiceEvent};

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

/// Reads `ECHO_SECS`. 60 seconds if unset.
fn echo_secs_from_env() -> Result<u64> {
    Ok(match std::env::var("ECHO_SECS").as_deref() {
        Err(_) | Ok("") => 60,
        Ok(n) => n.parse().map_err(|_| format!("invalid ECHO_SECS: {n}"))?,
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
    // Wait for Ready on every shard (shard identifies are spaced out, so the shard of the guild
    // to join may not be connected yet)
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
    // Gateway events are not used after this, but keep reading them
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
