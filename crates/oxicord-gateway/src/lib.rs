//! Discord のメイン Gateway (WebSocket)。
//!
//! # 責務
//! - 接続・Identify・ハートビート・Resume・再接続。close code ごとの判断も含む。
//! - 受け取った Dispatch を型付きのイベントにして流す。
//! - Gateway に送るコマンド (Voice State Update, Presence Update など) を受け付ける。
//! - シャーディング: 複数の接続 (シャード) をまとめて動かす ([`ShardGroup`])。
//!   Identify の間隔の調整 (`max_concurrency`)、イベントのまとめ、サーバーの ID から
//!   コマンドを送るシャードを選ぶこと。
//!
//! 外からは「コマンドを送るハンドル」と「イベントの受け口」だけが見える。
//! 再接続は中で済ませ、外には接続状態の変化だけをイベントとして知らせる。
//!
//! # 責務でないもの
//! - HTTP (oxicord-rest の役目)。接続先の URL・推奨のシャード数・`max_concurrency` は
//!   `GET /gateway/bot` で取り、[`GatewayConfig::url`] と [`Sharding`] で渡す
//!   (URL を渡さなければ既定の URL を使う)。
//! - VC の接続 (oxicord-voice の役目)。VC 参加に必要なイベントを流すところまで。
//! - イベントを受けて何をするかの判断 (app の役目)。
//! - キャッシュ。
//! - プロセスをまたいだシャードの調整 (Identify の間隔の共有など)。1 つのプロセスの中で
//!   一部のシャードだけを動かすこと ([`Sharding::ids`]) まではできる。
//!
//! # 使い方
//! ```no_run
//! # async fn f() -> Result<(), Box<dyn std::error::Error>> {
//! use oxicord_gateway::{Gateway, GatewayConfig, GatewayEvent, Intents};
//!
//! let config = GatewayConfig::new("token", Intents::GUILDS | Intents::GUILD_MESSAGES);
//! let Gateway { handle, mut events, task } = Gateway::spawn(config);
//!
//! while let Some(event) = events.recv().await {
//!     match event {
//!         GatewayEvent::Ready(ready) => println!("logged in as {}", ready.user.username),
//!         GatewayEvent::Dispatch(d) if d.name == "MESSAGE_CREATE" => println!("{}", d.raw()),
//!         _ => {}
//!     }
//! }
//! # handle.shutdown();
//! task.await??;
//! # Ok(()) }
//! ```
//!
//! シャードを使うとき:
//! ```no_run
//! # async fn f() -> Result<(), Box<dyn std::error::Error>> {
//! use oxicord_gateway::{GatewayConfig, GatewayEvent, Intents, ShardGroup, Sharding};
//!
//! let config = GatewayConfig::new("token", Intents::GUILDS | Intents::GUILD_VOICE_STATES);
//! // シャードの数と max_concurrency は GET /gateway/bot で分かる
//! let ShardGroup { handle, mut events, task } =
//!     ShardGroup::spawn(config, Sharding::new(2).max_concurrency(1))?;
//!
//! while let Some(e) = events.recv().await {
//!     if let GatewayEvent::Ready(ready) = e.event {
//!         println!("shard {} ready as {}", e.shard, ready.user.username);
//!     }
//! }
//! // サーバーに向けたコマンドは、そのサーバーのシャードに送られる
//! # let update: oxicord_gateway::UpdateVoiceState = todo!();
//! handle.update_voice_state(update).await?;
//! # handle.shutdown();
//! task.await??;
//! # Ok(()) }
//! ```
//!
//! # 動き
//! - Gateway は裏で動く 1 つの tokio タスクで、外とはチャネルだけでやり取りする。
//! - イベントのチャネルは容量無制限 (受け取る側が詰まってもハートビートを止めないため)。
//! - コマンドは Ready / Resumed の後に送る。Discord の送信制限は 60 秒に 120 回で、
//!   ハートビートと Identify / Resume の分を残すため、コマンドは 60 秒に 115 回まで。
//! - 再接続の待ち時間は 0, 1, 2, 4 … 60 秒 (30 秒以上続いた接続のあとは 0 に戻る)。
//! - Identify は、`shard_id % max_concurrency` (rate limit key) が同じ接続どうしで
//!   5 秒に 1 回まで ([`IdentifyLimiter`])。1 つの接続なら 5 秒に 1 回。待つのは Hello の
//!   あとで、待つ間もハートビートは送る。Resume は待たない。
//! - 接続は 30 秒、1 回の送信は 10 秒で見切って繋ぎ直す。
//! - トークンや送信内容はログにもエラーにも出さない。
//! - 通信の圧縮 (transport compression) は [`GatewayConfig::compression`] で選ぶ。
//!   既定は圧縮しない。`zlib-stream` と `zstd-stream` に対応し、どちらも 1 つの接続で
//!   1 つの展開の状態を使い続け、繋ぎ直すたびに作り直す。展開に失敗したら繋ぎ直す。
//! - ペイロードの形 (`encoding`) は [`GatewayConfig::encoding`] で選ぶ。既定は JSON。
//!   ETF ([`Encoding::Etf`]) を選ぶと binary で受け取り、中で JSON に直してから読む
//!   (2^53 - 1 より大きい整数、つまり snowflake の ID などは文字列にする。JSON で
//!   受け取ったときと同じ形)。送るものも ETF にする (map のキーは binary)。通信の圧縮とも
//!   シャードとも一緒に使える。ETF を読めないペイロードは、読めない JSON と同じく捨てる。
//! - ペイロードの圧縮 (Identify の `compress: true`) には対応しない (使わないと決めている)。
//!   Identify にはいつも付けない。transport compression と同時には使えず、ETF とも
//!   一緒に使えず、圧縮されるのも一部のペイロードだけなので、通信を減らしたいなら
//!   transport compression を使う。
//! - シャードは 1 つずつがふつうの接続で、繋ぎ直しも圧縮の状態もシャードごと。
//!   1 つのシャードが切れても、ほかのシャードには関係しない。どれかのシャードが
//!   回復できない切断 (トークン不正など) で止まったときだけ、ほかのシャードも止める。
//! - シャードのイベントは 1 つの受け口にまとめ、届いたシャードの番号を付ける
//!   ([`ShardEvent`])。サーバーのないイベント (DM など) はシャード 0 に届く。
//! - シャードの数が 1 のときは、Identify に `shard` を付けない (`[0, 1]` と同じ)。
//!
//! # feature
//! - `zlib-stream` (既定で有効): [`Compression::ZlibStream`] を使えるようにする (flate2)。
//! - `zstd-stream` (既定で有効): [`Compression::ZstdStream`] を使えるようにする (zstd)。
//! - `etf` (既定で有効): [`Encoding::Etf`] を使えるようにする。ETF の読み書きはこの crate で
//!   書いていて、依存は増えない (Discord が使う項だけを扱う小さなもの)。
//! - `testing`: テスト用の偽の Gateway (`testing` モジュール)。oxicord crate のテストで使う。
//!
//! 使わないものは `default-features = false` で外せる。

#![warn(missing_docs)]

mod channel;
mod close_code;
mod codec;
mod command;
mod compression;
mod config;
mod connection;
mod error;
#[cfg(feature = "etf")]
mod etf;
mod event;
mod group;
mod heartbeat;
mod payload;
mod ratelimit;
mod session;
mod shard;
#[cfg(any(test, feature = "testing"))]
#[doc(hidden)]
pub mod testing;
#[cfg(test)]
mod tests;

use tokio::sync::{mpsc, watch};
use tokio::task::JoinHandle;
use tracing::Instrument;

use crate::channel::EventSender;

pub use channel::{GatewayEvents, ShardEvent, ShardEvents};
pub use codec::Encoding;
pub use command::{Command, GatewayHandle, GatewayHandleError, UpdateVoiceState};
pub use compression::Compression;
pub use config::{DEFAULT_URL, GatewayConfig};
pub use error::Error;
pub use event::{Dispatch, GatewayDisconnected, GatewayEvent};
pub use group::{ShardGroup, ShardGroupHandle, Sharding};

// コマンドの中身・プレゼンス・Intents の型は oxicord-model にある (受信や REST でも使い、
// 公式ドキュメントとの突き合わせもそこでする)。コマンドと一緒に使うので、ここからも使えるようにしておく
pub use oxicord_model::{
    Activity, ActivityKind, Intents, RequestChannelInfo, RequestGuildMembers,
    RequestSoundboardSounds, Status, UpdatePresence,
};

pub use shard::{IdentifyLimiter, ShardError, ShardId, shard_for};

/// コマンドのキューの長さ。いっぱいなら [`GatewayHandle::send`] が空くまで待つ。
const COMMAND_QUEUE: usize = 64;

/// 起動した Gateway。
pub struct Gateway {
    /// コマンド送信用のハンドル。Clone して配れる。
    /// すべてのハンドルが drop されると Gateway は終了する。
    pub handle: GatewayHandle,
    /// 受信イベント。
    pub events: GatewayEvents,
    /// Gateway タスク本体。回復できない切断 (トークン不正など) で終わると
    /// [`Error`] (close code と理由) を返す。正常に止めたときは `Ok(())`。
    pub task: JoinHandle<Result<(), Error>>,
}

impl Gateway {
    /// Gateway タスクを起動する。接続は裏で始まり、Ready は `events` に届く。
    #[must_use]
    pub fn spawn(config: GatewayConfig) -> Self {
        let (event_tx, events) = channel::channel();
        let (handle, run) = runner(config, EventSender::Single(event_tx));
        Self {
            handle,
            events: GatewayEvents(events),
            task: tokio::spawn(run),
        }
    }
}

/// 1 つの接続を組み立てる。返す Future を spawn すると動き出す。
fn runner(
    config: GatewayConfig,
    events: EventSender,
) -> (
    GatewayHandle,
    impl Future<Output = Result<(), Error>> + Send + 'static,
) {
    let (command_tx, command_rx) = mpsc::channel(COMMAND_QUEUE);
    let (shutdown_tx, shutdown_rx) = watch::channel(false);
    let (latency_tx, latency_rx) = watch::channel(None);
    // シャードのときは、ログにシャードの番号を付ける
    let span = match config.shard {
        Some(shard) => tracing::info_span!("shard", id = shard.id()),
        None => tracing::Span::none(),
    };
    let runner = connection::Runner::new(config, events, command_rx, shutdown_rx, latency_tx);
    (
        GatewayHandle::new(command_tx, shutdown_tx, latency_rx),
        runner.run().instrument(span),
    )
}
