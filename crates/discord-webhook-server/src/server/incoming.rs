//! サーバーから app に渡すもの。

use std::fmt;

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
    pub interaction: Box<Interaction>,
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
pub struct Late {
    pub response: Box<InteractionResponse>,
}

/// サーバーに届いたものを受け取る口。
///
/// 容量は無制限 (署名を確かめたもの、つまり Discord が送ったものだけが入る)。
/// drop すると、サーバーはそれからのリクエストに 503 を返す。
#[derive(Debug)]
pub struct Events {
    pub(crate) rx: mpsc::UnboundedReceiver<Incoming>,
}

impl Events {
    /// 次に届いたもの。サーバーが止まると None。
    pub async fn recv(&mut self) -> Option<Incoming> {
        self.rx.recv().await
    }
}
