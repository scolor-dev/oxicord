//! Gateway から届くイベントを、型の付いた形で渡す受け口。
//!
//! discord-gateway は Dispatch を「名前と生の JSON」のまま流す (使わないイベントを読まずに
//! 済ませるため)。app はイベントをどれも型で扱いたいので、ここで受け取ったときに
//! [`DispatchEvent`] にしてから渡す。
//! 受け取りは裏のタスク ([`pump`]) がして、VC への参加の段取りにも見せる。
//!
//! どのシャードから届いたかは、[`Events::recv`] では省き、[`Events::recv_with_shard`] で
//! 分かる (1 つの接続なら、いつもシャード 0)。

use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use discord_gateway::{Dispatch, GatewayDisconnected, GatewayEvent, ShardEvents};
use discord_model::{DispatchEvent, Ready};
use tokio::sync::mpsc;

use crate::voice::VoiceRouter;

/// Gateway から届くイベント。
///
/// シャードを使うとき、接続まわり (`Ready` / `Resumed` / `Disconnected`) はシャードごとに
/// 届く。どのシャードのものかは [`Events::recv_with_shard`] で分かる。
#[derive(Debug, Clone)]
#[non_exhaustive]
pub enum Event {
    /// 新しいセッションが始まった (Identify が通った)。シャードごとに届く。
    Ready(Box<Ready>),
    /// 切れたセッションを Resume できた。取りこぼしたイベントはこの前に届いている。
    Resumed,
    /// 接続が切れた。Gateway は自分で繋ぎ直す (ほかのシャードは関係ない)。
    Disconnected(GatewayDisconnected),
    /// それ以外の Dispatch (op 0) を型にしたもの。
    ///
    /// まだ型を付けていない (知らない) イベント名は [`DispatchEvent::Unknown`] で、
    /// 名前と中身の JSON がそのまま入る。
    Dispatch(DispatchEvent),
    /// 知っているイベント名なのに、中身が型に合わなかった。
    ///
    /// Discord が項目の形を変えたときなどに起きる。ログにも警告を出す。
    /// 中身は [`Dispatch::raw`] で見られる。
    Undecodable(Undecodable),
}

/// どのシャードから届いたかを付けたイベント ([`Events::recv_with_shard`] で受け取る)。
#[derive(Debug, Clone)]
pub struct ShardEvent {
    /// 届いたシャードの番号 (0 から)。サーバーのないイベント (DM など) はシャード 0 に届く。
    pub shard: u32,
    /// 届いたイベント。
    pub event: Event,
}

/// 型にできなかった Dispatch。
#[derive(Debug, Clone)]
pub struct Undecodable {
    /// 届いたままのイベント (名前・シーケンス番号・中身の JSON)。
    pub dispatch: Dispatch,
    /// 型にできなかった理由 (serde のエラーの説明)。
    pub error: String,
}

impl Event {
    /// Gateway のイベントを型にする。Gateway に知らない種類のイベントが増えていたら `None`。
    fn from_gateway(event: GatewayEvent) -> Option<Self> {
        Some(match event {
            GatewayEvent::Ready(ready) => Self::Ready(ready),
            GatewayEvent::Resumed => Self::Resumed,
            GatewayEvent::Disconnected(d) => Self::Disconnected(d),
            GatewayEvent::Dispatch(dispatch) => match dispatch.event() {
                Ok(event) => Self::Dispatch(event),
                Err(e) => {
                    tracing::warn!(
                        event = %dispatch.name,
                        seq = dispatch.seq,
                        error = &e as &dyn std::error::Error,
                        "failed to decode a gateway event"
                    );
                    Self::Undecodable(Undecodable {
                        dispatch,
                        error: e.to_string(),
                    })
                }
            },
            other => {
                tracing::warn!(?other, "skipping a gateway event this crate does not know");
                return None;
            }
        })
    }
}

/// この件数ごとに警告する。
const BACKLOG_WARN_STEP: usize = 1000;

/// Gateway のイベントを型にして、app の受け口に流すタスク。
///
/// VC への参加 ([`Discord::join`](crate::Discord::join)) の待ち合わせにも、ここで見せる。
/// app がイベントを読んでいなくても (例えばイベントの処理の中で `join` を待っていても)
/// 参加の段取りが進むよう、app の受け口とは別のタスクにしている。
pub(crate) async fn pump(
    mut gateway: ShardEvents,
    tx: mpsc::UnboundedSender<ShardEvent>,
    backlog: Arc<AtomicUsize>,
    voice: Arc<VoiceRouter>,
) {
    while let Some(discord_gateway::ShardEvent { shard, event }) = gateway.recv().await {
        let Some(event) = Event::from_gateway(event) else {
            continue;
        };
        voice.observe(&event).await;
        let pending = backlog.fetch_add(1, Ordering::Relaxed) + 1;
        if tx.send(ShardEvent { shard, event }).is_err() {
            // app が受け口を捨てた。VC の段取りのために読み続ける
            backlog.fetch_sub(1, Ordering::Relaxed);
            continue;
        }
        if pending.is_multiple_of(BACKLOG_WARN_STEP) {
            tracing::warn!(
                pending,
                "typed events are piling up in discord::Events; is the receiver stuck?"
            );
        }
    }
}

/// Gateway から届くイベントの受け口。
#[derive(Debug)]
pub struct Events {
    rx: mpsc::UnboundedReceiver<ShardEvent>,
    backlog: Arc<AtomicUsize>,
}

impl Events {
    pub(crate) fn new(rx: mpsc::UnboundedReceiver<ShardEvent>, backlog: Arc<AtomicUsize>) -> Self {
        Self { rx, backlog }
    }

    /// 次のイベントを待つ。Gateway のタスク (すべてのシャード) が終わると `None`。
    ///
    /// どのシャードから届いたかは省く。知りたいときは [`recv_with_shard`](Self::recv_with_shard)。
    pub async fn recv(&mut self) -> Option<Event> {
        Some(self.recv_with_shard().await?.event)
    }

    /// 次のイベントを、届いたシャードの番号と一緒に待つ。
    pub async fn recv_with_shard(&mut self) -> Option<ShardEvent> {
        let event = self.rx.recv().await?;
        let _ = self
            .backlog
            .fetch_update(Ordering::Relaxed, Ordering::Relaxed, |n| n.checked_sub(1));
        Some(event)
    }

    /// まだ受け取っていないイベントの数。
    #[must_use]
    pub fn pending(&self) -> usize {
        self.backlog.load(Ordering::Relaxed)
    }
}
