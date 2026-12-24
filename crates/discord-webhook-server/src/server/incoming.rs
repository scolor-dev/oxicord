//! サーバーから app に渡すもの。

use std::fmt;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use discord_model::{Interaction, InteractionResponse};
use tokio::sync::{mpsc, oneshot};
use tokio::time::Instant;

use crate::request::ReceivedEvent;

/// サーバーに届いたもの (署名を確かめ、型を付けたもの)。
///
/// `PING` はサーバーが答えるので、ここには来ない。
#[derive(Debug)]
#[non_exhaustive]
pub enum Incoming {
    /// interaction。[`PendingInteraction::respond`] で答える。
    Interaction(PendingInteraction),
    /// Webhook Events のイベント。サーバーはもう 204 を返している。
    Event(ReceivedEvent),
}

/// 答えを待っている interaction。
///
/// [`Responder::deadline`] までに答えないと、サーバーが代わりに答える
/// ([`TimeoutAction`](crate::TimeoutAction))。答えずに drop すると、サーバーはすぐに 500 を返す。
#[derive(Debug)]
pub struct PendingInteraction {
    /// 届いた interaction。
    pub interaction: Box<Interaction>,
    /// 答える口。
    pub responder: Responder,
}

impl PendingInteraction {
    /// 答える ([`Responder::respond`])。
    pub fn respond(self, response: InteractionResponse) -> Result<(), Late> {
        self.responder.respond(response)
    }
}

/// interaction に答える口 (1 回だけ使える)。
pub struct Responder {
    pub(crate) tx: oneshot::Sender<InteractionResponse>,
    pub(crate) deadline: Instant,
}

impl Responder {
    /// HTTP の応答として答える。
    ///
    /// 時間切れでサーバーがもう答えた (か、Discord が接続を切った) ときは、渡した応答を
    /// [`Late`] に入れて返す。そのときは REST で答える (`TimeoutAction::Defer` なら
    /// followup か元の応答の編集で。`Fail` なら interaction はもう失敗している)。
    pub fn respond(self, response: InteractionResponse) -> Result<(), Late> {
        self.tx.send(response).map_err(|response| Late {
            response: Box::new(response),
        })
    }

    /// サーバーが代わりに答える時刻。
    #[must_use]
    pub fn deadline(&self) -> Instant {
        self.deadline
    }

    /// まだ答えられるか (時間切れになっていないか、接続が切れていないか)。
    #[must_use]
    pub fn is_open(&self) -> bool {
        !self.tx.is_closed() && Instant::now() < self.deadline
    }
}

impl fmt::Debug for Responder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Responder")
            .field("deadline", &self.deadline)
            .finish_non_exhaustive()
    }
}

/// 答えるのが間に合わなかった。渡した応答をそのまま返す。
#[derive(Debug, Clone, PartialEq, thiserror::Error)]
#[error("too late to respond over HTTP (timed out or the connection closed)")]
#[non_exhaustive]
pub struct Late {
    /// 渡した応答 (REST で答えるときに使える)。
    pub response: Box<InteractionResponse>,
}

/// この件数ごとに警告する。
const BACKLOG_WARN_STEP: usize = 1000;

/// サーバーから app へのチャネルを作る。
pub(crate) fn channel() -> (IncomingSender, WebhookServerEvents) {
    let (tx, rx) = mpsc::unbounded_channel();
    let backlog = Arc::new(AtomicUsize::new(0));
    (
        IncomingSender {
            tx,
            backlog: backlog.clone(),
        },
        WebhookServerEvents { rx, backlog },
    )
}

/// サーバーが app に届いたものを送る口。受け取る側が詰まると、一定数ごとに警告する。
pub(crate) struct IncomingSender {
    tx: mpsc::UnboundedSender<Incoming>,
    backlog: Arc<AtomicUsize>,
}

impl IncomingSender {
    /// 受け取り手がいなくなっていたら `false`。
    pub(crate) fn send(&self, item: Incoming) -> bool {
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
                "requests are piling up in discord_webhook_server::WebhookServerEvents; is the receiver stuck?"
            );
        }
        true
    }
}

/// サーバーに届いたものの受け口。
///
/// 容量は無制限 (署名を確かめたもの、つまり Discord が送ったものだけが入る)。
/// 受け取らずにたまっていくと、一定数ごとにログに警告を出す。
/// drop すると、サーバーはそれからのリクエストに 503 を返す。
#[derive(Debug)]
pub struct WebhookServerEvents {
    rx: mpsc::UnboundedReceiver<Incoming>,
    backlog: Arc<AtomicUsize>,
}

impl WebhookServerEvents {
    /// 次に届いたもの。サーバーが止まると `None`。
    pub async fn recv(&mut self) -> Option<Incoming> {
        let item = self.rx.recv().await?;
        // 念のため 0 より下には引かない
        let _ = self
            .backlog
            .fetch_update(Ordering::Relaxed, Ordering::Relaxed, |n| n.checked_sub(1));
        Some(item)
    }

    /// まだ受け取っていないものの数。
    #[must_use]
    pub fn pending(&self) -> usize {
        self.backlog.load(Ordering::Relaxed)
    }
}
