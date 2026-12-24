//! 手元に立てた偽の Gateway サーバーに繋いで、接続の流れを確かめる。
//!
//! 偽のサーバーは [`crate::testing`] にあり (oxicord crate のテストでも使う)、テストで共通に使う
//! 補助はここにまとめ、テストは機能ごとのファイルに置く。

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

/// この間、余計なものが届かないことを確かめる ([`FakeGatewayConn::expect_quiet`])。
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

/// 次のイベントが Disconnected であることを確かめて、中身を返す。
async fn next_disconnected(events: &mut GatewayEvents) -> GatewayDisconnected {
    match next(events).await {
        GatewayEvent::Disconnected(d) => d,
        other => panic!("expected Disconnected, got {other:?}"),
    }
}

/// タスクが終わるのを待つ。
async fn join(task: JoinHandle<Result<(), Error>>) -> Result<(), Error> {
    timeout(WAIT, task)
        .await
        .expect("gateway task did not finish")
        .expect("gateway task panicked")
}

/// 終了を指示して、タスクが正常に終わるのを待つ。
async fn stop(handle: &GatewayHandle, task: JoinHandle<Result<(), Error>>) {
    handle.shutdown();
    join(task).await.unwrap();
}

/// サーバーの ID のうち、シャードを決める部分 (`>> 22`) が `n` になるもの。
fn guild(n: u64) -> oxicord_model::GuildId {
    oxicord_model::GuildId::new(n << 22)
}

async fn next_shard(events: &mut ShardEvents) -> ShardEvent {
    timeout(WAIT, events.recv())
        .await
        .expect("no event")
        .expect("events closed")
}

/// `n` 個のシャードの接続を受け付け、Hello を送って Identify を待つ。
/// シャードの番号の順に並べて、Identify と一緒に返す。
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

/// すべてのシャードに終了を指示して、タスクが正常に終わるのを待つ。
async fn stop_group(handle: &ShardGroupHandle, task: JoinHandle<Result<(), Error>>) {
    handle.shutdown();
    join(task).await.unwrap();
}
