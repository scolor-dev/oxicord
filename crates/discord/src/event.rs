//! Gateway から届くイベントを、型の付いた形で受け取る口。
//!
//! discord-gateway は Dispatch を「名前と生の JSON」のまま流す (使わないイベントを読まずに
//! 済ませるため)。app はイベントをどれも型で扱いたいので、ここで受け取ったときに
//! [`DispatchEvent`] にしてから渡す。

use discord_gateway::Event as GatewayEvent;
use discord_model::{DispatchEvent, Ready};

pub use discord_gateway::{Disconnected, Dispatch};

/// Gateway から届くイベント。
#[derive(Debug, Clone)]
#[non_exhaustive]
pub enum Event {
    /// 新しいセッションが始まった (Identify が通った)。
    Ready(Box<Ready>),
    /// 切れたセッションを Resume できた。取りこぼしたイベントはこの前に届いている。
    Resumed,
    /// 接続が切れた。Gateway は自分で繋ぎ直す。
    Disconnected(Disconnected),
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

/// 型にできなかった Dispatch。
#[derive(Debug, Clone)]
pub struct Undecodable {
    /// 届いたままのイベント (名前・シーケンス番号・中身の JSON)。
    pub dispatch: Dispatch,
    /// 型にできなかった理由 (serde のエラーの説明)。
    pub error: String,
}

impl Event {
    /// Gateway のイベントを型にする。Gateway に知らない種類のイベントが増えていたら None。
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
                        error = %e,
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

/// Gateway から届くイベントの受け口。
#[derive(Debug)]
pub struct Events {
    inner: discord_gateway::Events,
}

impl Events {
    pub(crate) fn new(inner: discord_gateway::Events) -> Self {
        Self { inner }
    }

    /// 次のイベントを待つ。Gateway のタスクが終わると `None`。
    pub async fn recv(&mut self) -> Option<Event> {
        loop {
            if let Some(event) = Event::from_gateway(self.inner.recv().await?) {
                return Some(event);
            }
        }
    }

    /// まだ受け取っていないイベントの数。
    #[must_use]
    pub fn pending(&self) -> usize {
        self.inner.pending()
    }
}
