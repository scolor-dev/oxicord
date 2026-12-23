//! Discord のメイン Gateway (WebSocket)。
//!
//! # 責務
//! - 接続・Identify・heartbeat・Resume・再接続。close code ごとの判断も含む。
//! - 受け取った Dispatch を型付きのイベントにして流す。
//! - Gateway に送るコマンド (Voice State Update, Presence Update など) を受け付ける。
//!
//! 外からは「コマンドを送るハンドル」と「イベントを受け取る口」だけが見える。
//! 再接続は中で済ませ、外には接続状態の変化だけをイベントとして知らせる。
//!
//! # 責務でないもの
//! - HTTP (discord-rest の役目)。接続先の URL は `GET /gateway/bot` で取り、
//!   [`GatewayConfig::url`] で渡す (渡さなければ既定の URL を使う)。
//! - VC の接続 (discord-voice の役目)。VC 参加に必要なイベントを流すところまで。
//! - イベントを受けて何をするかの判断 (app の役目)。
//! - キャッシュ。
//! - シャーディング (1 つの接続だけを扱う)。
//!
//! # 使い方
//! ```no_run
//! # async fn f() -> Result<(), Box<dyn std::error::Error>> {
//! use discord_gateway::{Event, Gateway, GatewayConfig, Intents};
//!
//! let config = GatewayConfig::new("token", Intents::GUILDS | Intents::GUILD_MESSAGES);
//! let Gateway { handle, mut events, task } = Gateway::spawn(config);
//!
//! while let Some(event) = events.recv().await {
//!     match event {
//!         Event::Ready(ready) => println!("logged in as {}", ready.user.username),
//!         Event::Dispatch(d) if d.name == "MESSAGE_CREATE" => println!("{}", d.raw()),
//!         _ => {}
//!     }
//! }
//! # handle.shutdown();
//! task.await??;
//! # Ok(()) }
//! ```
//!
//! # 動き
//! - Gateway は裏で動く 1 つの tokio タスクで、外とはチャネルだけでつながる。
//! - イベントのチャネルは容量無制限 (受け取る側が詰まってもハートビートを止めないため)。
//! - コマンドは Ready / Resumed の後に送る。Discord の送信制限は 60 秒に 120 回で、
//!   ハートビートと Identify / Resume の分を残すため、コマンドは 60 秒に 115 回まで。
//! - 再接続の待ち時間は 0, 1, 2, 4 … 60 秒 (30 秒以上続いた接続のあとは 0 に戻る)。
//!   Identify は 5 秒に 1 回まで。
//! - 接続は 30 秒、1 回の送信は 10 秒で見切って繋ぎ直す。
//! - トークンや送信内容はログにもエラーにも出さない。
//! - 通信の圧縮 (transport compression) は [`GatewayConfig::compression`] で選ぶ。
//!   既定は圧縮しない。`zlib-stream` と `zstd-stream` に対応し、どちらも 1 つの接続で
//!   1 つの展開の状態を使い続け、繋ぎ直すたびに作り直す。展開に失敗したら繋ぎ直す。
//!   ペイロードの圧縮 (Identify の `compress: true`) は使わない。
//!
//! # feature
//! - `zlib-stream` (既定で有効): [`Compression::ZlibStream`] を使えるようにする (flate2)。
//! - `zstd-stream` (既定で有効): [`Compression::ZstdStream`] を使えるようにする (zstd)。
//!
//! 圧縮を使わないなら `default-features = false` で外せる。

mod channel;
mod close_code;
mod command;
mod compression;
mod config;
mod connection;
mod error;
mod event;
mod heartbeat;
mod payload;
mod ratelimit;
mod session;

#[cfg(test)]
mod tests;

use tokio::sync::{mpsc, watch};
use tokio::task::JoinHandle;

pub use channel::Events;
pub use command::{Command, GatewayHandle, HandleError, UpdateVoiceState};
pub use compression::Compression;
pub use config::{DEFAULT_URL, GatewayConfig};
// コマンドの中身・プレゼンス・Intents の型は discord-model にある (受信や REST でも使い、
// 公式ドキュメントとの突き合わせもそこでする)。コマンドと一緒に使うので、ここからも使えるようにしておく
pub use discord_model::{
    Activity, ActivityKind, Intents, RequestChannelInfo, RequestGuildMembers,
    RequestSoundboardSounds, Status, UpdatePresence,
};
pub use error::Error;
pub use event::{Disconnected, Dispatch, Event};

/// コマンドのキューの長さ。いっぱいなら [`GatewayHandle::send`] が空くまで待つ。
const COMMAND_QUEUE: usize = 64;

/// 起動した Gateway。
pub struct Gateway {
    /// コマンド送信用のハンドル。Clone して配れる。
    /// すべてのハンドルが drop されると Gateway は終了する。
    pub handle: GatewayHandle,
    /// 受信イベント。
    pub events: Events,
    /// Gateway タスク本体。回復できない切断 (トークン不正など) で終わると
    /// [`Error`] (close code と理由) を返す。正常に止めたときは `Ok(())`。
    pub task: JoinHandle<Result<(), Error>>,
}

impl Gateway {
    /// Gateway タスクを起動する。接続は裏で始まり、Ready は `events` に届く。
    #[must_use]
    pub fn spawn(config: GatewayConfig) -> Self {
        let (event_tx, events) = channel::channel();
        let (command_tx, command_rx) = mpsc::channel(COMMAND_QUEUE);
        let (shutdown_tx, shutdown_rx) = watch::channel(false);
        let (latency_tx, latency_rx) = watch::channel(None);
        let runner = connection::Runner::new(config, event_tx, command_rx, shutdown_rx, latency_tx);
        let task = tokio::spawn(runner.run());
        Self {
            handle: GatewayHandle::new(command_tx, shutdown_tx, latency_rx),
            events,
            task,
        }
    }
}
