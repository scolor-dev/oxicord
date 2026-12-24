//! Gateway からイベントを受け取るチャネル。
//!
//! ハートビートを止めないよう容量は無制限にしている。受け取る側が詰まると
//! たまっていくので、一定数ごとに警告を出す。
//!
//! 1 つの接続なら [`GatewayEvents`]、複数のシャードなら [`ShardEvents`] で受け取る。
//! シャードのときは、すべてのシャードが 1 つのチャネルに送る。

use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use tokio::sync::mpsc;

use crate::event::GatewayEvent;

/// この件数ごとに警告する。
const BACKLOG_WARN_STEP: usize = 1000;

pub(crate) fn channel<T>() -> (Sender<T>, Receiver<T>) {
    let (tx, rx) = mpsc::unbounded_channel();
    let backlog = Arc::new(AtomicUsize::new(0));
    (
        Sender {
            tx,
            backlog: backlog.clone(),
        },
        Receiver { rx, backlog },
    )
}

pub(crate) struct Sender<T> {
    tx: mpsc::UnboundedSender<T>,
    backlog: Arc<AtomicUsize>,
}

// T が Clone でなくても送り手は複製できる (derive だと T: Clone を求めてしまう)
impl<T> Clone for Sender<T> {
    fn clone(&self) -> Self {
        Self {
            tx: self.tx.clone(),
            backlog: self.backlog.clone(),
        }
    }
}

impl<T> Sender<T> {
    /// 受け取り手がいなくなっていたら `false`。
    pub fn send(&self, item: T) -> bool {
        // 先に数えてから入れる。入れたあとに数えると、その間に受け取る側が読んで
        // 引いてしまい、数が 0 を下回ることがある
        let pending = self.backlog.fetch_add(1, Ordering::Relaxed) + 1;
        if self.tx.send(item).is_err() {
            self.backlog.fetch_sub(1, Ordering::Relaxed);
            return false;
        }
        if pending.is_multiple_of(BACKLOG_WARN_STEP) {
            tracing::warn!(
                pending,
                "gateway events are piling up; is the receiver stuck?"
            );
        }
        true
    }
}

#[derive(Debug)]
pub(crate) struct Receiver<T> {
    rx: mpsc::UnboundedReceiver<T>,
    backlog: Arc<AtomicUsize>,
}

impl<T> Receiver<T> {
    async fn recv(&mut self) -> Option<T> {
        let item = self.rx.recv().await?;
        // 念のため 0 より下には引かない
        let _ = self
            .backlog
            .fetch_update(Ordering::Relaxed, Ordering::Relaxed, |n| n.checked_sub(1));
        Some(item)
    }

    fn pending(&self) -> usize {
        self.backlog.load(Ordering::Relaxed)
    }
}

/// 接続 (Runner) がイベントを送る先。シャードのときは、シャードの番号を付けて送る。
pub(crate) enum EventSender {
    Single(Sender<GatewayEvent>),
    Shard { id: u32, tx: Sender<ShardEvent> },
}

impl EventSender {
    /// 受け取り手がいなくなっていたら `false`。
    pub fn send(&self, event: GatewayEvent) -> bool {
        match self {
            Self::Single(tx) => tx.send(event),
            Self::Shard { id, tx } => tx.send(ShardEvent { shard: *id, event }),
        }
    }
}

/// Gateway からのイベントの受け口。
#[derive(Debug)]
pub struct GatewayEvents(pub(crate) Receiver<GatewayEvent>);

impl GatewayEvents {
    /// 次のイベントを待つ。Gateway タスクが終了すると `None`。
    pub async fn recv(&mut self) -> Option<GatewayEvent> {
        self.0.recv().await
    }

    /// まだ受け取っていないイベントの数。
    #[must_use]
    pub fn pending(&self) -> usize {
        self.0.pending()
    }
}

/// どのシャードから届いたかを付けたイベント。
#[derive(Debug, Clone)]
pub struct ShardEvent {
    /// 届いたシャードの番号 (0 から)。
    pub shard: u32,
    /// 届いたイベント。
    pub event: GatewayEvent,
}

/// すべてのシャードからのイベントを 1 つにまとめた受け口。
///
/// 同じシャードのイベントは届いた順に並ぶ。シャードどうしの順番は決まっていない。
#[derive(Debug)]
pub struct ShardEvents(pub(crate) Receiver<ShardEvent>);

impl ShardEvents {
    /// 次のイベントを待つ。すべてのシャードのタスクが終了すると `None`。
    pub async fn recv(&mut self) -> Option<ShardEvent> {
        self.0.recv().await
    }

    /// まだ受け取っていないイベントの数 (すべてのシャードの合計)。
    #[must_use]
    pub fn pending(&self) -> usize {
        self.0.pending()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn tracks_backlog() {
        let (tx, rx) = channel();
        let mut rx = GatewayEvents(rx);
        assert!(tx.send(GatewayEvent::Resumed));
        assert!(tx.send(GatewayEvent::Resumed));
        assert_eq!(rx.pending(), 2);
        rx.recv().await.unwrap();
        assert_eq!(rx.pending(), 1);
        drop(rx);
        assert!(!tx.send(GatewayEvent::Resumed));
    }

    /// 送る側が「チャネルに入れた」直後で止まり、受け取る側が先に読んでも、
    /// 数が 0 を下回らない (以前はここで usize が回り込み、debug ビルドでは panic した)。
    #[tokio::test]
    async fn backlog_does_not_underflow_when_receiver_wins_the_race() {
        let (tx, mut rx) = channel();
        // Sender::send の途中 (数える前) を再現する
        tx.tx.send(GatewayEvent::Resumed).unwrap();
        rx.recv().await.unwrap();
        assert_eq!(rx.pending(), 0);
        // そのあとも普通に数えられる
        assert!(tx.send(GatewayEvent::Resumed));
        assert_eq!(rx.pending(), 1);
    }

    /// シャードの送り手は番号を付けて、同じ受け口に送る。
    #[tokio::test]
    async fn shard_senders_tag_events() {
        let (tx, rx) = channel();
        let mut rx = ShardEvents(rx);
        let a = EventSender::Shard {
            id: 0,
            tx: tx.clone(),
        };
        let b = EventSender::Shard { id: 1, tx };
        assert!(b.send(GatewayEvent::Resumed));
        assert!(a.send(GatewayEvent::Resumed));
        assert_eq!(rx.pending(), 2);
        assert_eq!(rx.recv().await.unwrap().shard, 1);
        assert_eq!(rx.recv().await.unwrap().shard, 0);
        drop(rx);
        assert!(!a.send(GatewayEvent::Resumed));
    }
}
