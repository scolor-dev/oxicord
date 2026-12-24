//! Discord の VC (音声) の接続。
//!
//! # 責務
//! - Voice Gateway (WebSocket, v8) の接続: Identify、ハートビート、Resume、繋ぎ直し、
//!   close code ごとの判断。
//! - 音声サーバーとの UDP の通信: IP Discovery、RTP のパケットの組み立てと読み取り、
//!   通信の暗号化 (transport encryption: `aead_aes256_gcm_rtpsize` と
//!   `aead_xchacha20_poly1305_rtpsize`)。
//! - E2EE (DAVE プロトコル): MLS のグループへの参加と鍵の切り替え、音声のフレームの暗号化・
//!   復号。MLS とフレームの暗号化そのものは davey crate に任せる。
//! - 送信のペース (20 ms ごとに 1 フレーム)、Speaking の送信、止める前の無音のフレーム。
//! - 受け取った音声を、話した人 (SSRC とユーザーの対応) と一緒に渡す。重複・古いパケットは捨てる。
//!
//! # 責務でないもの
//! - Opus と PCM の変換 (audio crate の役目)。ここでは Opus のフレームをそのまま扱う。
//! - メインの Gateway (discord-gateway の役目)。VC に入るための Voice State Update を送り、
//!   `VOICE_STATE_UPDATE` と `VOICE_SERVER_UPDATE` から [`VoiceConfig`] を作って渡すのは
//!   discord crate がする。
//! - 映像の送受信 (映像の RTP は読み飛ばす)。
//! - 受け取った音声を並べ替えて待つこと (ジッターバッファ)。必要なら使う側で持つ。
//!
//! # 使い方
//! ```no_run
//! # async fn f() -> Result<(), Box<dyn std::error::Error>> {
//! use discord_model::{ChannelId, GuildId, UserId};
//! use discord_voice::{Voice, VoiceConfig, VoiceEvent, VoiceServer};
//!
//! // VOICE_STATE_UPDATE の session_id と、VOICE_SERVER_UPDATE の endpoint・token から
//! let config = VoiceConfig::new(
//!     GuildId::new(1),
//!     ChannelId::new(2),
//!     UserId::new(3),
//!     "session_id",
//!     VoiceServer::new("xxx.discord.media:443", "voice token"),
//! );
//! let Voice { handle, mut events, task } = Voice::spawn(config);
//!
//! while let Some(event) = events.recv().await {
//!     if let VoiceEvent::Audio(audio) = event {
//!         // 聞こえた声 (Opus) をそのまま送り返す
//!         handle.send_opus(audio.opus).await?;
//!     }
//! }
//! task.await??;
//! # Ok(()) }
//! ```
//!
//! # 動き
//! - 接続は裏で動く 1 つの tokio タスクで、外とはチャネルだけで繋がる。
//! - 送る音声はキュー (1 秒分) に入れ、20 ms ごとに 1 つずつ送る。キューが空になったら
//!   無音のフレームを 5 つ送って止める。
//! - 切れたら Resume を試し (UDP と鍵はそのまま)、できなければ Identify からやり直す。
//!   繋ぎ直さない close code (4014 蹴られた、4021、4022 通話が終わった) ならタスクを終える。
//! - 送るパケットの sequence と timestamp は、でたらめな値から始める (RTP の決まり)。
//!   nonce は 0 から 1 ずつ増やす。
//! - 鍵やトークンはログにも Debug にも出さない。
//! - 繋がってすぐ切られるのを繰り返すときは、再接続の待ち時間を延ばしていく
//!   (しばらく続いた接続が切れたときだけ待たずに繋ぎ直す)。
//! - ログには `voice` の span (`guild_id` 付き) を付ける。
//!
//! # feature
//! - `testing`: テスト用の偽の音声サーバー (`testing` モジュール)。discord crate のテストで使う。

#![warn(missing_docs)]

mod config;
mod connection;
pub mod crypto;
mod dave;
mod error;
mod event;
mod handle;
pub mod ip_discovery;
pub mod pacing;
pub mod packet;
pub mod rtp;
#[cfg(any(test, feature = "testing"))]
#[doc(hidden)]
pub mod testing;
#[cfg(test)]
mod tests;

use tokio::sync::{mpsc, watch};
use tokio::task::JoinHandle;
use tracing::Instrument;

pub use config::{VoiceConfig, VoiceServer};
pub use crypto::{Cipher, CryptoError, SUPPORTED_MODES, choose_mode};
pub use dave::MAX_DAVE_PROTOCOL_VERSION;
// 暗号化モードと鍵の型は discord-model にある (Voice Gateway のメッセージに入るため)。
// [`Cipher`] と一緒に使うので、ここからも使えるようにしておく
pub use discord_model::{EncryptionMode, SecretKey};
pub use error::{ConnectionError, Error};
pub use event::{
    VoiceAudio, VoiceClientDisconnect, VoiceClientsConnect, VoiceDaveProtocolChanged,
    VoiceDisconnected, VoiceEvent, VoiceEvents, VoiceSessionReady, VoiceSpeaking,
};
pub use handle::{VoiceHandle, VoiceHandleError};
pub use ip_discovery::{Discovered, IpDiscoveryError, discover};
pub use pacing::{
    FRAME_DURATION, Pacer, SAMPLES_PER_FRAME, SILENCE_FRAME, SILENCE_FRAMES_BEFORE_STOP,
};
pub use packet::{AudioPacket, Incoming, Outgoing, PacketError, SequenceFilter, open};

/// 起動した VC の接続。
#[derive(Debug)]
pub struct Voice {
    /// 接続を操作するハンドル (音声を送る、サーバーの変更を伝える、閉じる)。Clone して配れる。
    pub handle: VoiceHandle,
    /// 接続から届くイベント (ほかの人の音声など)。
    pub events: VoiceEvents,
    /// 接続のタスク。回復できない切断 (蹴られた、通話が終わったなど) で終わると [`Error`]。
    /// 正常に閉じたときは `Ok(())`。
    pub task: JoinHandle<Result<(), Error>>,
}

impl Voice {
    /// 接続のタスクを起動する。接続は裏で始まり、できたら [`VoiceEvent::Ready`] が届く。
    #[must_use]
    pub fn spawn(config: VoiceConfig) -> Self {
        let (event_tx, events) = event::channel();
        let (frame_tx, frame_rx) = mpsc::channel(handle::FRAME_QUEUE);
        let (command_tx, command_rx) = mpsc::channel(handle::COMMAND_QUEUE);
        let (shutdown_tx, shutdown_rx) = watch::channel(false);
        // サーバーごとに別の接続を持つので、ログにサーバーの ID を付ける
        let span = tracing::info_span!("voice", guild_id = %config.guild_id);
        let runner = connection::Runner::new(config, event_tx, frame_rx, command_rx, shutdown_rx);
        let task = tokio::spawn(runner.run().instrument(span));
        Self {
            handle: VoiceHandle::new(frame_tx, command_tx, shutdown_tx),
            events,
            task,
        }
    }
}
