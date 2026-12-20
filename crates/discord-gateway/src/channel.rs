//! Gateway からイベントを受け取るチャネル。
//!
//! ハートビートを止めないよう容量は無制限にしている。受け取る側が詰まると
//! たまっていくので、一定数ごとに警告を出す。

use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use tokio::sync::mpsc;

use crate::event::Event;

/// この件数ごとに警告する。
const BACKLOG_WARN_STEP: usize = 1000;

pub(crate) fn channel() -> (EventSender, Events) {
    let (tx, rx) = mpsc::unbounded_channel();
    let backlog = Arc::new(AtomicUsize::new(0));
    (
        EventSender {
            tx,
            backlog: backlog.clone(),
        },
        Events { rx, backlog },
    )
}

pub(crate) struct EventSender {
    tx: mpsc::UnboundedSender<Event>,
    backlog: Arc<AtomicUsize>,
}

impl EventSender {
    /// 受け取り手がいなくなっていたら `false`。
    pub fn send(&self, event: Event) -> bool {
        // 先に数えてから入れる。入れたあとに数えると、その間に受け取る側が読んで
        // 引いてしまい、数が 0 を下回ることがある
        let pending = self.backlog.fetch_add(1, Ordering::Relaxed) + 1;
        if self.tx.send(event).is_err() {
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

/// Gateway からのイベントの受け口。
#[derive(Debug)]
pub struct Events {
    rx: mpsc::UnboundedReceiver<Event>,
    backlog: Arc<AtomicUsize>,
}

impl Events {
    /// 次のイベントを待つ。Gateway タスクが終了すると `None`。
    pub async fn recv(&mut self) -> Option<Event> {
        let event = self.rx.recv().await?;
        // 念のため 0 より下には引かない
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

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn tracks_backlog() {
        let (tx, mut rx) = channel();
        assert!(tx.send(Event::Resumed));
        assert!(tx.send(Event::Resumed));
        assert_eq!(rx.pending(), 2);
        rx.recv().await.unwrap();
        assert_eq!(rx.pending(), 1);
        drop(rx);
        assert!(!tx.send(Event::Resumed));
    }

    /// 送る側が「チャネルに入れた」直後で止まり、受け取る側が先に読んでも、
    /// 数が 0 を下回らない (以前はここで usize が回り込み、debug ビルドでは panic した)。
    #[tokio::test]
    async fn backlog_does_not_underflow_when_receiver_wins_the_race() {
        let (tx, mut rx) = channel();
        // EventSender::send の途中 (数える前) を再現する
        tx.tx.send(Event::Resumed).unwrap();
        rx.recv().await.unwrap();
        assert_eq!(rx.pending(), 0);
        // そのあとも普通に数えられる
        assert!(tx.send(Event::Resumed));
        assert_eq!(rx.pending(), 1);
    }
}
