//! 接続を操作するハンドル ([`VoiceHandle`]) と、ハンドルから接続のタスクへの指示。

use std::sync::Arc;

use oxicord_model::{ChannelId, VoiceSessionId};
use tokio::sync::{mpsc, watch};

use crate::config::VoiceServer;

/// 送る音声のキューの長さ (フレーム数。50 で 1 秒分)。いっぱいなら
/// [`VoiceHandle::send_opus`] が空くまで待つ。
pub(crate) const FRAME_QUEUE: usize = 50;
/// 指示 (サーバーの変更など) のキューの長さ。いっぱいなら空くまで待つ。
pub(crate) const COMMAND_QUEUE: usize = 16;

#[derive(Debug)]
pub(crate) enum Command {
    /// 音声サーバーが変わった (`None` なら割り当て直し中)。
    Server(Option<VoiceServer>),
    /// 自分のセッション (`VOICE_STATE_UPDATE`) が変わった。
    Session {
        session_id: VoiceSessionId,
        channel_id: ChannelId,
    },
    /// キューにある音声を捨てる。
    Clear,
}

/// 接続のタスクが終わっている。
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
#[non_exhaustive]
pub enum VoiceHandleError {
    /// 接続のタスクが終わっていて、受け取れない。
    #[error("voice task has stopped")]
    Closed,
}

/// VC の接続を操作するハンドル。Clone して配れる。
///
/// すべてのハンドルが drop されると接続は終わる。
#[derive(Debug, Clone)]
pub struct VoiceHandle {
    frames: mpsc::Sender<Vec<u8>>,
    commands: mpsc::Sender<Command>,
    // 終了指示は音声や指示と別の経路にして、キューが詰まっていてもすぐ届くようにする。
    // すべてのハンドルが drop されたことも、この送り手がなくなることで接続のタスクに伝わる
    shutdown: Arc<watch::Sender<bool>>,
}

impl VoiceHandle {
    pub(crate) fn new(
        frames: mpsc::Sender<Vec<u8>>,
        commands: mpsc::Sender<Command>,
        shutdown: watch::Sender<bool>,
    ) -> Self {
        Self {
            frames,
            commands,
            shutdown: Arc::new(shutdown),
        }
    }

    /// Opus のフレーム (48 kHz・2 ch・20 ms) を 1 つ送る。
    ///
    /// キューに入れて返る。キューから 20 ms ごとに 1 つずつ送り、キューが空になったら
    /// 無音のフレームを 5 つ送って止める。キュー (1 秒分) がいっぱいなら空くまで待つ。
    /// 接続できていないあいだに入れたフレームは、繋がってから送る。
    pub async fn send_opus(&self, frame: Vec<u8>) -> Result<(), VoiceHandleError> {
        self.frames
            .send(frame)
            .await
            .map_err(|_| VoiceHandleError::Closed)
    }

    /// まだ送っていないフレームを捨てる (話している途中で止めるとき)。
    pub async fn clear(&self) -> Result<(), VoiceHandleError> {
        self.command(Command::Clear).await
    }

    /// 音声サーバーが変わった (`VOICE_SERVER_UPDATE` がまた届いた)。新しいサーバーに
    /// 繋ぎ直す。`None` (`endpoint` が null) なら切断して、次の指定を待つ。
    pub async fn update_server(&self, server: Option<VoiceServer>) -> Result<(), VoiceHandleError> {
        self.command(Command::Server(server)).await
    }

    /// 自分のセッションかチャンネルが変わった (自分の `VOICE_STATE_UPDATE` がまた届いた)。
    /// 次に新しく接続するときから使う (次の接続は Resume せず、Identify からやり直す)。
    pub async fn update_session(
        &self,
        session_id: impl Into<VoiceSessionId>,
        channel_id: ChannelId,
    ) -> Result<(), VoiceHandleError> {
        self.command(Command::Session {
            session_id: session_id.into(),
            channel_id,
        })
        .await
    }

    /// 接続を閉じてタスクを終わらせる。
    pub fn shutdown(&self) {
        self.shutdown.send_replace(true);
    }

    /// 接続のタスクが終わっているか。
    #[must_use]
    pub fn is_closed(&self) -> bool {
        self.commands.is_closed()
    }

    /// 送った指示を、接続のタスクがすべて受け取るまで待つ (テスト用)。
    ///
    /// 受け取った指示はその場で (次に WebSocket を読む前に) 処理するので、これが返れば
    /// それまでの指示は反映されている。
    #[cfg(test)]
    pub(crate) async fn wait_commands_taken(&self) {
        while !self.commands.is_closed() && self.commands.capacity() < self.commands.max_capacity()
        {
            tokio::task::yield_now().await;
        }
    }

    async fn command(&self, command: Command) -> Result<(), VoiceHandleError> {
        self.commands
            .send(command)
            .await
            .map_err(|_| VoiceHandleError::Closed)
    }
}
