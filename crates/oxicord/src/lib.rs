//! app が Discord bot を扱うための窓口。
//!
//! app は Discord に関することをこの crate 越しにだけ扱い、下位の crate
//! (oxicord-gateway / oxicord-rest / oxicord-voice) を直接は触らない。
//!
//! # 責務
//! - bot を起動する: トークンと intents を受け取り、下位 crate を組み立てて繋ぐ。
//! - app に見せる口を用意する: イベントの受信、REST の操作、VC への参加。
//!   イベントは、受け取ったときに oxicord-model の型 ([`DispatchEvent`]) にしてから渡す。
//! - 複数の下位 crate をまたがないとできない段取りをまとめる。
//!   例: VC 参加 = Gateway に Voice State Update を送る →
//!   `VOICE_STATE_UPDATE` と `VOICE_SERVER_UPDATE` がそろうのを待つ →
//!   oxicord-voice に渡して接続する。
//! - シャードの数を決める: [`Shards`] の指定と `GET /gateway/bot` の推奨の数・
//!   `max_concurrency` から決めて、oxicord-gateway のシャードをまとめて起動する。
//!   サーバーに向けたコマンド (VC の参加・退出など) は、そのサーバーのシャードに送る。
//!
//! # 責務でないもの
//! - プロトコルそのもの。接続・ハートビート・レート制限・暗号化などは下位 crate の役目。
//! - bot として何をするかの判断。どのコマンドにどう応えるか、
//!   誰の発言に反応するかなどは app の役目。
//! - 状態やキャッシュの保持。必要なものは app が持つ。
//! - 下位 crate の型の言い換え。oxicord-model の型はそのまま見せる。
//!
//! # ここに何かを足すときの基準
//! 次のどちらかに当てはまるものだけを足す。
//! 1. app が bot を扱うために必要で、下位 crate を app から隠すためのもの。
//! 2. 複数の下位 crate をまたぐ段取り。
//!
//! どちらでもないものは、下位 crate か app に置く。
//!
//! # VC
//! [`Discord::join`] で VC に入る。Gateway に Voice State Update を送り、自分の
//! `VOICE_STATE_UPDATE` と `VOICE_SERVER_UPDATE` がそろうのを待ってから、oxicord-voice で
//! 接続する。返ってくる [`Voice`] で音声 (Opus) を送り受けする。接続したあとに音声サーバーが
//! 変わったら (`VOICE_SERVER_UPDATE` がまた届いたら)、接続に伝えて繋ぎ直させる。
//! [`Discord::leave`] で抜ける。
//!
//! イベントは裏のタスクが受け取ってから [`Events`] に流すので、イベントの処理の中で
//! `join` を待っても止まらない。
//!
//! # シャード
//! 既定は 1 つの接続 ([`Shards::Single`])。[`Builder::shards`] で
//! [`Shards::Fixed`] (数を決める) か [`Shards::Recommended`] (Discord の推奨の数) を選ぶ。
//! Identify は `max_concurrency` に合わせて間隔を空けるので、起動は少しずつ進む
//! (`max_concurrency` が 1 なら、シャード 1 つにつき 5 秒)。
//!
//! - イベントはすべてのシャードから 1 つの [`Events`] に届く。どのシャードからかは
//!   [`Events::recv_with_shard`] で分かる。`Ready` / `Resumed` / `Disconnected` はシャードごと。
//! - [`Discord::join`] / [`Discord::leave`] は、そのサーバーのシャードに送る。ほかのコマンドは
//!   [`Discord::shards`] (送り先を選ぶ) か [`Discord::gateway_for`] で送る。
//! - [`Discord::gateway`] はシャード 0 (DM などサーバーのないイベントが届くシャード)。
//!
//! # Gateway の通信
//! [`Builder::compression`] で通信の圧縮 (zlib-stream / zstd-stream) を、[`Builder::encoding`] で
//! ペイロードの形 (JSON / ETF) を選べる。どれを選んでも、届くイベントは同じ。
//! ペイロードの圧縮 (Identify の `compress`) には対応しない。
//!
//! # 使い方
//! ```no_run
//! # async fn f() -> Result<(), Box<dyn std::error::Error>> {
//! use oxicord::{DispatchEvent, Event, Intents, endpoints::GetMyUser};
//!
//! let oxicord::Bot { discord, mut events, task } = oxicord::builder("token")
//!     .intents(Intents::GUILDS | Intents::GUILD_MESSAGES | Intents::MESSAGE_CONTENT)
//!     .start()
//!     .await?;
//!
//! while let Some(event) = events.recv().await {
//!     match event {
//!         Event::Ready(ready) => {
//!             let me = discord.rest().send(&GetMyUser).await?;
//!             println!("{} / {}", ready.user.username, me.id);
//!         }
//!         Event::Dispatch(DispatchEvent::MessageCreate(message)) => {
//!             println!("{}: {}", message.author.username, message.content);
//!             discord.shutdown();
//!         }
//!         _ => {}
//!     }
//! }
//! task.await??;
//! # Ok(()) }
//! ```
//!
//! シャードを 2 つにするときは、起動のときに数を指定するだけ:
//! ```no_run
//! # async fn f() -> Result<(), Box<dyn std::error::Error>> {
//! use oxicord::{Event, Shards};
//!
//! let oxicord::Bot { discord, mut events, task } = oxicord::builder("token")
//!     .shards(Shards::Fixed(2))
//!     .start()
//!     .await?;
//! while let Some(e) = events.recv_with_shard().await {
//!     if let Event::Ready(_) = e.event {
//!         println!("shard {} is ready", e.shard);
//!     }
//! }
//! # discord.shutdown();
//! task.await??;
//! # Ok(()) }
//! ```

#![warn(missing_docs)]

// Compiles the examples in the README as doctests.
#[cfg(doctest)]
#[doc = include_str!("../../../README.md")]
struct ReadmeDoctests;

use std::fmt;
use std::sync::Arc;
use std::sync::atomic::AtomicUsize;
use std::time::Duration;

use oxicord_gateway::{GatewayConfig, ShardGroup, Sharding};
use oxicord_model::{ChannelId, GuildId, Token};
use oxicord_rest::endpoints::GetBotGateway;
use tokio::sync::mpsc;
use tokio::task::JoinHandle;

mod event;
mod voice;

pub use event::{Event, Events, ShardEvent, Undecodable};
pub use oxicord_gateway::{
    Activity, ActivityKind, Command, Compression, Dispatch, Encoding, Error as GatewayError,
    GatewayDisconnected, GatewayHandle, GatewayHandleError, Intents, RequestChannelInfo,
    RequestGuildMembers, RequestSoundboardSounds, ShardError, ShardGroupHandle, Status,
    UpdatePresence, UpdateVoiceState, shard_for,
};
pub use oxicord_model as model;

// イベントの型は model にあるが、match でいつも書くので、ここからも使えるようにしておく
pub use oxicord_model::{DispatchEvent, DispatchEventName};

pub use voice::JoinError;
// VC の接続は oxicord-voice の型をそのまま見せる
pub use oxicord_voice::{
    Error as VoiceError, Voice, VoiceAudio, VoiceClientDisconnect, VoiceClientsConnect,
    VoiceDaveProtocolChanged, VoiceDisconnected, VoiceEvent, VoiceEvents, VoiceHandle,
    VoiceHandleError, VoiceSessionReady, VoiceSpeaking,
};
// エンドポイントは oxicord-rest にだけ置く (Discord への操作は必ずそこを通す)。
// そのため Route / Body / Auth は出さない。Request は、エンドポイントを受け取る
// 関数の型の境界に書けるように出している
pub use oxicord_rest::{
    BuildError as RestBuildError, Error as RestError, Request, Rest, StatusCode, endpoints,
};

/// Identify の残りが「シャード 1 つにつきこの回数」を下回ったら警告する。
///
/// 繋ぎ直しのたびに Identify からやり直すと 1 回減るので、シャードごとに何度か
/// 繋ぎ直せるだけの余裕を目安にしている (根拠のある値ではない)。
const IDENTIFIES_PER_SHARD_TO_KEEP: u32 = 10;
/// Identify の残りが 1 日の回数の「この分の 1」を下回ったときも警告する。
const IDENTIFY_LIMIT_FRACTION_TO_KEEP: u32 = 10;

/// bot を起動する準備を始める。
#[must_use]
pub fn builder(token: impl Into<Token>) -> Builder {
    Builder {
        token: token.into(),
        intents: Intents::GUILDS,
        presence: None,
        compression: Compression::None,
        encoding: Encoding::Json,
        shards: Shards::Single,
        api_base: None,
    }
}

/// シャードをいくつ使うか。
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
#[non_exhaustive]
pub enum Shards {
    /// 1 つの接続 (シャーディングしない)。既定。
    #[default]
    Single,
    /// 決めた数 (1 以上)。Discord の推奨より多くてもよい。
    Fixed(u32),
    /// Discord の推奨の数 (`GET /gateway/bot` の `shards`)。
    Recommended,
}

/// 起動の設定。
pub struct Builder {
    token: Token,
    intents: Intents,
    presence: Option<UpdatePresence>,
    compression: Compression,
    encoding: Encoding,
    shards: Shards,
    /// REST の接続先 (テスト用)。
    api_base: Option<String>,
}

impl fmt::Debug for Builder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Builder")
            .field("token", &self.token)
            .field("intents", &self.intents)
            .field("presence", &self.presence)
            .field("compression", &self.compression)
            .field("encoding", &self.encoding)
            .field("shards", &self.shards)
            .finish_non_exhaustive()
    }
}

impl Builder {
    /// 受け取るイベントの種類 (既定は GUILDS だけ)。
    #[must_use]
    pub fn intents(mut self, intents: Intents) -> Self {
        self.intents = intents;
        self
    }

    /// 接続したときのプレゼンス。
    #[must_use]
    pub fn presence(mut self, presence: UpdatePresence) -> Self {
        self.presence = Some(presence);
        self
    }

    /// Gateway の通信の圧縮 (既定は圧縮しない)。受信の通信量が減る。
    #[must_use]
    pub fn compression(mut self, compression: Compression) -> Self {
        self.compression = compression;
        self
    }

    /// Gateway のペイロードの形 (既定は JSON)。[`Encoding::Etf`] にすると ETF でやり取りする。
    ///
    /// どちらでも、届くイベント ([`Event`]) は同じ。圧縮 ([`compression`](Self::compression)) や
    /// シャードとも一緒に使える。
    #[must_use]
    pub fn encoding(mut self, encoding: Encoding) -> Self {
        self.encoding = encoding;
        self
    }

    /// シャードの数 (既定は 1 つの接続)。
    #[must_use]
    pub fn shards(mut self, shards: Shards) -> Self {
        self.shards = shards;
        self
    }

    /// 起動する。
    ///
    /// REST で Gateway の接続先・推奨のシャード数・Identify の残り回数を確かめてから
    /// Gateway (シャード) を起動する。トークンが不正ならここでエラーになる (Gateway を
    /// 起動して 4004 で切られる前に分かる)。
    pub async fn start(self) -> Result<Bot, StartError> {
        // REST を呼ぶ前に分かる誤りは先に返す
        if let Shards::Fixed(n) = self.shards {
            Sharding::new(n).validate().map_err(StartError::Shards)?;
        }
        let rest = match &self.api_base {
            Some(base) => Rest::with_base(self.token.clone(), base.clone()),
            None => Rest::new(self.token.clone()),
        }
        .map_err(|e| match e {
            RestBuildError::InvalidToken => StartError::InvalidToken,
            other => StartError::Build(other),
        })?;

        let info = rest.send(&GetBotGateway).await.map_err(|e| {
            if e.is_unauthorized() {
                StartError::InvalidToken
            } else {
                StartError::Rest(e)
            }
        })?;
        let limit = &info.session_start_limit;
        let shards = match self.shards {
            Shards::Single => 1,
            Shards::Fixed(n) => n,
            // 0 が返ってきても 1 つは動かす
            Shards::Recommended => info.shards.max(1),
        };
        tracing::info!(
            remaining = limit.remaining,
            total = limit.total,
            max_concurrency = limit.max_concurrency,
            recommended_shards = info.shards,
            shards,
            "identify limit"
        );
        // 起動だけでシャードの数だけ Identify する。足りなければ途中で使い切るので始めない
        // (使い切っているのに Identify すると、トークンがリセットされることがある)
        if limit.remaining < shards {
            return Err(StartError::SessionLimit {
                resets_in: Duration::from_millis(limit.reset_after),
            });
        }
        // 繋ぎ直し (Identify からのやり直し) でも減るので、残りが少なければ知らせる
        let low = shards
            .saturating_mul(IDENTIFIES_PER_SHARD_TO_KEEP)
            .max(limit.total / IDENTIFY_LIMIT_FRACTION_TO_KEEP);
        if limit.remaining < low {
            tracing::warn!(
                remaining = limit.remaining,
                total = limit.total,
                resets_in = ?Duration::from_millis(limit.reset_after),
                "few identifies are left"
            );
        }
        if shards < info.shards {
            tracing::warn!(
                recommended = info.shards,
                shards,
                "running fewer shards than Discord recommends"
            );
        }
        // 0 が返ってきたら 1 とみなす (0 では Identify できない)
        let sharding = Sharding::new(shards).max_concurrency(limit.max_concurrency.max(1));

        let mut config = GatewayConfig::new(self.token, self.intents)
            .url(info.url)
            .compression(self.compression)
            .encoding(self.encoding);
        if let Some(presence) = self.presence {
            config = config.presence(presence);
        }
        let ShardGroup {
            handle,
            events,
            task,
        } = ShardGroup::spawn(config, sharding).map_err(StartError::Shards)?;

        let voice = Arc::new(voice::VoiceRouter::new());
        let (tx, rx) = mpsc::unbounded_channel();
        let backlog = Arc::new(AtomicUsize::new(0));
        tokio::spawn(event::pump(events, tx, backlog.clone(), voice.clone()));

        Ok(Bot {
            discord: Discord {
                rest,
                shards: handle,
                voice,
            },
            events: Events::new(rx, backlog),
            task,
        })
    }
}

/// 起動した bot。
pub struct Bot {
    /// Discord を操作する口。Clone して配れる。
    pub discord: Discord,
    /// Gateway から届くイベント (すべてのシャードの分)。
    pub events: Events,
    /// Gateway のタスク。回復できない切断 (トークン不正、許可されていない intents など) で
    /// 終わると `Err` を返す。シャードを使うときは、どれか 1 つがそうなるとほかも止めて
    /// `Err` を返す ([`GatewayError::shard`] でどのシャードか分かる)。
    /// 正常に止めたときは `Ok(())`。
    pub task: JoinHandle<Result<(), GatewayError>>,
}

/// Discord を操作する口。Clone は安い。
#[derive(Clone)]
pub struct Discord {
    rest: Rest,
    shards: ShardGroupHandle,
    voice: Arc<voice::VoiceRouter>,
}

impl fmt::Debug for Discord {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Discord")
            .field("rest", &self.rest)
            .field("shards", &self.shards)
            .finish_non_exhaustive()
    }
}

impl Discord {
    /// REST API。`discord.rest().send(&endpoints::…)` で使う。
    #[must_use]
    pub fn rest(&self) -> &Rest {
        &self.rest
    }

    /// シャード 0 へのコマンド (プレゼンス、VC の参加・退出など)。
    ///
    /// 1 つの接続ならこれだけでよい。シャードを使うときは、サーバーに向けたコマンドは
    /// [`gateway_for`](Self::gateway_for) か [`shards`](Self::shards) で送る
    /// (ほかのシャードに送っても Discord は受け付けない)。
    #[must_use]
    pub fn gateway(&self) -> &GatewayHandle {
        self.shards.shard(0).expect("oxicord runs every shard id")
    }

    /// サーバーのイベントが届くシャードへのコマンド。サーバーのないもの (`None`) はシャード 0。
    #[must_use]
    pub fn gateway_for(&self, guild_id: impl Into<Option<GuildId>>) -> &GatewayHandle {
        self.shards
            .for_guild(guild_id)
            .expect("oxicord runs every shard id")
    }

    /// すべてのシャード。[`ShardGroupHandle::send`] はコマンドの送り先を選んで送る
    /// (プレゼンスはすべてのシャードへ)。
    #[must_use]
    pub fn shards(&self) -> &ShardGroupHandle {
        &self.shards
    }

    /// VC に入る。同じサーバーの VC にすでに入っていたら、その接続は閉じて入り直す。
    ///
    /// Discord から音声サーバーが割り当てられるまで (最長 10 秒) 待ってから、接続を始めて返す。
    /// 返った時点ではまだ繋がっていない。繋がったら [`VoiceEvent::Ready`] が届く。
    /// 接続のタスクが回復できずに終わったら (蹴られたなど)、入り直すにはもう一度 `join` する。
    pub async fn join(&self, guild_id: GuildId, channel_id: ChannelId) -> Result<Voice, JoinError> {
        self.voice
            .join(
                self.gateway_for(guild_id),
                guild_id,
                channel_id,
                voice::JOIN_TIMEOUT,
            )
            .await
    }

    /// VC から抜ける (接続を閉じ、Gateway に Voice State Update を送る)。
    pub async fn leave(&self, guild_id: GuildId) -> Result<(), GatewayHandleError> {
        self.voice.leave(self.gateway_for(guild_id), guild_id).await
    }

    /// Gateway (すべてのシャード) を正常に閉じる。`Bot::task` が `Ok(())` で終わる。
    pub fn shutdown(&self) {
        self.shards.shutdown();
    }
}

/// 起動できなかった理由。
///
/// 表示には自分の層の説明だけを書き、原因のエラーは `source()` でたどる。
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum StartError {
    /// トークンが不正。HTTP ヘッダに入れられない文字 (改行などの制御文字) を含んでいるか、
    /// Discord に拒否された (401)。
    #[error("the token is invalid")]
    InvalidToken,
    /// REST の HTTP クライアントを作れなかった (TLS の初期化に失敗したなど)。
    /// トークンとは関係ない。
    #[error("failed to set up the REST client")]
    Build(#[source] RestBuildError),
    /// Identify の回数 (24 時間ごと) の残りが、起動するシャードの数より少ない。
    #[error("identify limit is exhausted; it resets in {resets_in:?}")]
    SessionLimit {
        /// 残りの回数がリセットされるまでの時間。
        resets_in: Duration,
    },
    /// シャードの指定が正しくない (数が 0 など)。
    #[error("invalid sharding")]
    Shards(#[source] ShardError),
    /// REST での確認に失敗した。
    #[error("failed to fetch gateway info")]
    Rest(#[source] RestError),
}

#[cfg(test)]
mod tests;
