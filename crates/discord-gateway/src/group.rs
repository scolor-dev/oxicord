//! 複数のシャードをまとめて動かす。
//!
//! シャードは 1 つずつがふつうの Gateway の接続 (それぞれが自分で繋ぎ直し、圧縮の状態も
//! 別々) で、まとめる側は次のことだけをする。
//! - Identify の間隔を、すべてのシャードで 1 つの [`IdentifyLimiter`] で調整する。
//! - イベントを 1 つの受け口 ([`ShardEvents`]) にまとめ、シャードの番号を付ける。
//! - コマンドを、サーバーの ID から選んだシャードに送る ([`ShardGroupHandle`])。
//! - どれかのシャードが回復できずに止まったら、ほかのシャードも止める。

use std::collections::BTreeMap;
use std::ops::Range;
use std::sync::Arc;

use discord_model::{GuildId, RequestGuildMembers, RequestSoundboardSounds, UpdatePresence};
use tokio::task::{JoinHandle, JoinSet};

use crate::channel::{self, EventSender, ShardEvents};
use crate::command::{Command, GatewayHandle, GatewayHandleError, Stopper, UpdateVoiceState};
use crate::config::GatewayConfig;
use crate::error::Error;
use crate::shard::{IdentifyLimiter, ShardError, ShardId, shard_for};

/// どのシャードをいくつ動かすか。
///
/// ```
/// use discord_gateway::Sharding;
///
/// // 2 つのシャード。`GET /gateway/bot` の max_concurrency が 1 なら、Identify は 5 秒あける
/// let sharding = Sharding::new(2).max_concurrency(1);
/// assert!(sharding.validate().is_ok());
/// assert!(Sharding::new(0).validate().is_err());
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Sharding {
    total: u32,
    ids: Option<Range<u32>>,
    max_concurrency: u32,
}

impl Sharding {
    /// `total` 個のシャードをすべて動かす。`max_concurrency` は 1。
    #[must_use]
    pub fn new(total: u32) -> Self {
        Self {
            total,
            ids: None,
            max_concurrency: 1,
        }
    }

    /// 同時に Identify できる数 (`GET /gateway/bot` の
    /// `session_start_limit.max_concurrency`)。既定は 1。
    ///
    /// [`GatewayConfig::identify_limiter`] を渡したときは、そちらが優先される
    /// (この値は使わず、0 でも [`ShardGroup::spawn`] はエラーにしない)。
    #[must_use]
    pub fn max_concurrency(mut self, max_concurrency: u32) -> Self {
        self.max_concurrency = max_concurrency;
        self
    }

    /// 動かすシャードを一部に絞る (残りはほかのプロセスで動かすとき)。既定はすべて。
    #[must_use]
    pub fn ids(mut self, ids: Range<u32>) -> Self {
        self.ids = Some(ids);
        self
    }

    /// シャードの数。
    #[must_use]
    pub fn total(&self) -> u32 {
        self.total
    }

    /// 指定が正しいか確かめる。[`ShardGroup::spawn`] も同じことを確かめる
    /// (ただし [`GatewayConfig::identify_limiter`] を渡したときは、`max_concurrency` は
    /// 使わないので確かめない)。
    pub fn validate(&self) -> Result<(), ShardError> {
        self.checked_ids()?;
        if self.max_concurrency == 0 {
            return Err(ShardError::NoConcurrency);
        }
        Ok(())
    }

    /// 動かすシャードの番号を確かめて返す (`max_concurrency` は見ない)。
    fn checked_ids(&self) -> Result<Range<u32>, ShardError> {
        if self.total == 0 {
            return Err(ShardError::NoShards);
        }
        let ids = self.ids.clone().unwrap_or(0..self.total);
        if ids.is_empty() {
            return Err(ShardError::EmptyRange);
        }
        if ids.end > self.total {
            return Err(ShardError::OutOfRange {
                id: ids.end - 1,
                total: self.total,
            });
        }
        Ok(ids)
    }
}

/// 起動したシャードの集まり。
pub struct ShardGroup {
    /// コマンド送信用のハンドル。Clone して配れる。
    /// すべてのハンドル (各シャードのものも含む) が drop されると、シャードは終了する。
    pub handle: ShardGroupHandle,
    /// すべてのシャードからの受信イベント。
    pub events: ShardEvents,
    /// すべてのシャードを見守るタスク。どれかのシャードが回復できない切断で終わると、
    /// ほかのシャードも止めてから、最初の [`Error`] を返す ([`Error::shard`] でどのシャードか
    /// 分かる)。すべて正常に止まったときは `Ok(())`。
    pub task: JoinHandle<Result<(), Error>>,
}

impl ShardGroup {
    /// シャードを起動する。接続は裏で始まり、各シャードの Ready は `events` に届く。
    ///
    /// `config` はすべてのシャードで共有する (シャードの番号だけを差しかえる)。
    /// Identify の間隔は [`IdentifyLimiter`] で調整するので、シャードが多くても一度に
    /// Identify しすぎない。
    pub fn spawn(config: GatewayConfig, sharding: Sharding) -> Result<Self, ShardError> {
        let ids = sharding.checked_ids()?;
        // max_concurrency が 0 なら、ここで ShardError::NoConcurrency になる
        let limiter = match &config.identify_limiter {
            Some(limiter) => limiter.clone(),
            None => IdentifyLimiter::with_interval(
                sharding.max_concurrency,
                config.timings.identify_interval,
            )?,
        };

        let (tx, rx) = channel::channel();
        let mut runners = JoinSet::new();
        let mut handles = Vec::with_capacity(ids.len());
        for id in ids.clone() {
            let config = config
                .clone()
                .shard(ShardId::new(id, sharding.total)?)
                .identify_limiter(limiter.clone());
            let events = EventSender::Shard { id, tx: tx.clone() };
            let (handle, run) = crate::runner(config, events);
            runners.spawn(run);
            handles.push(handle);
        }
        let stoppers = handles.iter().map(GatewayHandle::stopper).collect();
        let task = tokio::spawn(supervise(runners, stoppers));
        Ok(Self {
            handle: ShardGroupHandle {
                total: sharding.total,
                first: ids.start,
                shards: handles.into(),
            },
            events: ShardEvents(rx),
            task,
        })
    }
}

/// シャードのタスクが終わるのを待つ。1 つが回復できずに止まったら、ほかも止める。
async fn supervise(
    mut runners: JoinSet<Result<(), Error>>,
    stoppers: Vec<Stopper>,
) -> Result<(), Error> {
    let mut failed = None;
    while let Some(joined) = runners.join_next().await {
        match joined {
            Ok(Ok(())) => {}
            Ok(Err(e)) => {
                if failed.is_none() {
                    tracing::error!(
                        error = &e as &dyn std::error::Error,
                        "a shard stopped; stopping the other shards"
                    );
                    for stopper in &stoppers {
                        stopper.shutdown();
                    }
                    failed = Some(e);
                }
            }
            // シャードの panic は、そのままこのタスクの panic にする (1 つの接続のときと同じ)
            Err(e) if e.is_panic() => std::panic::resume_unwind(e.into_panic()),
            Err(_) => {}
        }
    }
    failed.map_or(Ok(()), Err)
}

/// シャードへコマンドを送るハンドル。Clone して配れる。
///
/// サーバーに向けたコマンド (Voice State Update、Request Guild Members など) は、
/// そのサーバーのイベントが届くシャード (`(guild_id >> 22) % total`) に送る
/// (ほかのシャードに送っても Discord は受け付けない)。
#[derive(Debug, Clone)]
pub struct ShardGroupHandle {
    total: u32,
    /// `shards[0]` のシャードの番号。
    first: u32,
    shards: Arc<[GatewayHandle]>,
}

impl ShardGroupHandle {
    /// シャードの数 (ほかのプロセスで動かす分も含む)。
    #[must_use]
    pub fn total(&self) -> u32 {
        self.total
    }

    /// このグループで動かしているシャードの番号。
    #[must_use]
    pub fn ids(&self) -> Range<u32> {
        // 長さは u32 の範囲から作ったので収まる
        let len = u32::try_from(self.shards.len()).expect("shard count fits in u32");
        self.first..self.first + len
    }

    /// 番号でシャードを選ぶ。このグループで動かしていなければ `None`。
    #[must_use]
    pub fn shard(&self, id: u32) -> Option<&GatewayHandle> {
        let index = usize::try_from(id.checked_sub(self.first)?).ok()?;
        self.shards.get(index)
    }

    /// 動かしているシャードを、番号と一緒に順に返す。
    pub fn iter(&self) -> impl Iterator<Item = (u32, &GatewayHandle)> {
        self.ids().zip(self.shards.iter())
    }

    /// サーバーのイベントが届くシャードの番号。サーバーのないもの (DM など) は 0。
    #[must_use]
    pub fn shard_for(&self, guild_id: impl Into<Option<GuildId>>) -> u32 {
        shard_for(guild_id, self.total)
    }

    /// サーバーのイベントが届くシャード。このグループで動かしていなければ `None`。
    #[must_use]
    pub fn for_guild(&self, guild_id: impl Into<Option<GuildId>>) -> Option<&GatewayHandle> {
        self.shard(self.shard_for(guild_id))
    }

    fn route(&self, guild_id: GuildId) -> Result<&GatewayHandle, GatewayHandleError> {
        let id = self.shard_for(guild_id);
        self.shard(id)
            .ok_or(GatewayHandleError::ShardNotRunning(id))
    }

    /// コマンドを、送るべきシャードに送る。
    ///
    /// - サーバーに向けたもの: そのサーバーのシャードへ。
    /// - Request Soundboard Sounds: サーバーをシャードごとに分けて、それぞれへ。
    /// - Update Presence: すべてのシャードへ (プレゼンスはシャードごと)。
    ///
    /// 送り先のシャードを動かしていなければ [`GatewayHandleError::ShardNotRunning`]
    /// (何も送らない)。
    /// 複数のシャードへ送るもの (Update Presence と Request Soundboard Sounds) は、
    /// 止まっているシャードがあっても残りには送り、最初に失敗したシャードのエラー
    /// ([`GatewayHandleError::Closed`]) を返す。
    pub async fn send(&self, command: Command) -> Result<(), GatewayHandleError> {
        match command {
            Command::UpdatePresence(presence) => self.update_presence(presence).await,
            Command::UpdateVoiceState(update) => self.update_voice_state(update).await,
            Command::RequestGuildMembers(request) => self.request_guild_members(request).await,
            Command::RequestChannelInfo(request) => {
                self.route(request.guild_id)?
                    .send(Command::RequestChannelInfo(request))
                    .await
            }
            Command::RequestSoundboardSounds(request) => {
                let mut by_shard: BTreeMap<u32, Vec<GuildId>> = BTreeMap::new();
                for guild_id in request.guild_ids {
                    by_shard
                        .entry(self.shard_for(guild_id))
                        .or_default()
                        .push(guild_id);
                }
                // 先にすべての送り先を確かめる (途中まで送ってから失敗しない)
                if let Some(&id) = by_shard.keys().find(|&&id| self.shard(id).is_none()) {
                    return Err(GatewayHandleError::ShardNotRunning(id));
                }
                let mut result = Ok(());
                for (id, guild_ids) in by_shard {
                    let command =
                        Command::RequestSoundboardSounds(RequestSoundboardSounds { guild_ids });
                    let sent = self.shard(id).expect("checked above").send(command).await;
                    if result.is_ok() {
                        result = sent;
                    }
                }
                result
            }
        }
    }

    /// すべてのシャードのプレゼンスを変える。
    ///
    /// 止まっているシャードがあっても残りには送り、最初に失敗したシャードのエラー
    /// ([`GatewayHandleError::Closed`]) を返す。
    pub async fn update_presence(
        &self,
        presence: UpdatePresence,
    ) -> Result<(), GatewayHandleError> {
        let mut result = Ok(());
        for (_, shard) in self.iter() {
            let sent = shard.update_presence(presence.clone()).await;
            if result.is_ok() {
                result = sent;
            }
        }
        result
    }

    /// VC への参加・移動・退出。サーバーのシャードに送る。
    pub async fn update_voice_state(
        &self,
        update: UpdateVoiceState,
    ) -> Result<(), GatewayHandleError> {
        self.route(update.guild_id)?
            .update_voice_state(update)
            .await
    }

    /// サーバーのメンバーを要求する。サーバーのシャードに送る。
    pub async fn request_guild_members(
        &self,
        request: RequestGuildMembers,
    ) -> Result<(), GatewayHandleError> {
        self.route(request.guild_id)?
            .request_guild_members(request)
            .await
    }

    /// すべてのシャードを正常に閉じて終了させる。1 つだけを止めるなら
    /// [`shard`](Self::shard) で選んで [`GatewayHandle::shutdown`] を呼ぶ。
    pub fn shutdown(&self) {
        for shard in self.shards.iter() {
            shard.shutdown();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_sharding() {
        assert_eq!(Sharding::new(2).checked_ids(), Ok(0..2));
        // max_concurrency は identify_limiter を渡せば使わないので、番号の確認では見ない
        assert_eq!(Sharding::new(2).max_concurrency(0).checked_ids(), Ok(0..2));
        assert_eq!(Sharding::new(4).ids(2..4).checked_ids(), Ok(2..4));
        assert_eq!(Sharding::new(0).validate(), Err(ShardError::NoShards));
        assert_eq!(
            Sharding::new(2).max_concurrency(0).validate(),
            Err(ShardError::NoConcurrency)
        );
        assert_eq!(
            Sharding::new(2).ids(1..1).validate(),
            Err(ShardError::EmptyRange)
        );
        assert_eq!(
            Sharding::new(2).ids(1..3).validate(),
            Err(ShardError::OutOfRange { id: 2, total: 2 })
        );
    }
}
