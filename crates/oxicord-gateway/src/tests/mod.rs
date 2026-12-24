//! Connects to a fake Gateway server started locally to check the connection flow.
//!
//! The fake server lives in [`crate::testing`] (also used by the oxicord crate's tests); helpers shared by the tests
//! are collected here, and the tests are placed in a file per feature.

#[cfg(any(feature = "zlib-stream", feature = "zstd-stream"))]
mod compression;
mod connection;
#[cfg(feature = "etf")]
mod etf;
mod reconnect;
mod shards;

use std::time::Duration;

use futures_util::SinkExt;
use serde_json::{Value, json};
use tokio::net::TcpSocket;
use tokio::task::JoinHandle;
use tokio::time::{Instant, timeout};
use tokio_tungstenite::tungstenite::Message as WsMessage;

use crate::config::Timings;
use crate::payload::opcode::{
    DISPATCH, HEARTBEAT, IDENTIFY, INVALID_SESSION, RECONNECT, VOICE_STATE_UPDATE,
};
use crate::testing::{FakeGateway, FakeGatewayConn, LONG_INTERVAL_MS, WAIT};
use crate::*;

/// Checks that nothing extra arrives during this time ([`FakeGatewayConn::expect_quiet`]).
const QUIET: Duration = Duration::from_millis(100);
const TOKEN: &str = "test-token";

impl FakeGateway {
    fn config(&self) -> GatewayConfig {
        let mut config =
            GatewayConfig::new(TOKEN, Intents::GUILDS | Intents::GUILD_MESSAGES).url(&self.url);
        config.timings = Timings {
            connect_timeout: Duration::from_secs(2),
            send_timeout: Duration::from_secs(2),
            hello_timeout: Duration::from_secs(2),
            identify_interval: Duration::from_millis(50),
            invalid_session_delay: (Duration::from_millis(10), Duration::from_millis(20)),
            backoff_unit: Duration::from_millis(10),
            backoff_max: Duration::from_millis(50),
            stable_after: Duration::from_secs(1),
        };
        config
    }
}

async fn next(events: &mut GatewayEvents) -> GatewayEvent {
    timeout(WAIT, events.recv())
        .await
        .expect("no event")
        .expect("events closed")
}

/// Checks that the next event is Disconnected and returns its contents.
async fn next_disconnected(events: &mut GatewayEvents) -> GatewayDisconnected {
    match next(events).await {
        GatewayEvent::Disconnected(d) => d,
        other => panic!("expected Disconnected, got {other:?}"),
    }
}

/// Waits for the task to end.
async fn join(task: JoinHandle<Result<(), Error>>) -> Result<(), Error> {
    timeout(WAIT, task)
        .await
        .expect("gateway task did not finish")
        .expect("gateway task panicked")
}

/// Requests shutdown and waits for the task to end normally.
async fn stop(handle: &GatewayHandle, task: JoinHandle<Result<(), Error>>) {
    handle.shutdown();
    join(task).await.unwrap();
}

/// Returns a guild ID whose shard-determining part (`>> 22`) is `n`.
fn guild(n: u64) -> oxicord_model::GuildId {
    oxicord_model::GuildId::new(n << 22)
}

async fn next_shard(events: &mut ShardEvents) -> ShardEvent {
    timeout(WAIT, events.recv())
        .await
        .expect("no event")
        .expect("events closed")
}

/// Accepts the connections of `n` shards, sends Hello, and waits for Identify.
/// Returns them in shard-number order, together with the Identify.
async fn accept_shards(server: &FakeGateway, n: usize) -> Vec<(FakeGatewayConn, Value)> {
    let mut conns = Vec::new();
    for _ in 0..n {
        let (conn, _) = server.accept().await;
        conns.push(conn);
    }
    let mut shards = Vec::new();
    for mut conn in conns {
        let identify = conn.expect_identify().await;
        shards.push((conn, identify));
    }
    shards.sort_by_key(|(_, identify)| identify["d"]["shard"][0].as_u64());
    shards
}

/// Requests shutdown of all shards and waits for the task to end normally.
async fn stop_group(handle: &ShardGroupHandle, task: JoinHandle<Result<(), Error>>) {
    handle.shutdown();
    join(task).await.unwrap();
}
