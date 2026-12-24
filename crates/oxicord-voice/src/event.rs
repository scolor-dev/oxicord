//! 接続から届くイベント ([`VoiceEvent`]) と、その受け口 ([`VoiceEvents`])。

use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use oxicord_model::{EncryptionMode, SpeakingFlags, UserId};
use tokio::sync::mpsc;

/// VC の接続から届くイベント。
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum VoiceEvent {
    /// 接続できて、音声を送受信できるようになった (Session Description を受け取った)。
    /// 繋ぎ直して新しいセッションになったときにも届く。
    Ready(VoiceSessionReady),
    /// 切れた接続を Resume できた。
    Resumed,
    /// 接続が切れた。自分で繋ぎ直す (回復できないときはタスクが終わる)。
    Disconnected(VoiceDisconnected),
    /// ほかの人の音声の送信元 (SSRC) が分かった (Voice Gateway の op 5)。
    Speaking(VoiceSpeaking),
    /// ほかの人がチャンネルに入った (接続した直後は、すでにいる人の分も届く)。
    ClientsConnect(VoiceClientsConnect),
    /// ほかの人がチャンネルから抜けた。
    ClientDisconnect(VoiceClientDisconnect),
    /// E2EE (DAVE) のプロトコルのバージョンが変わった (0 なら E2EE なし)。
    DaveProtocolChanged(VoiceDaveProtocolChanged),
    /// ほかの人の音声。
    Audio(VoiceAudio),
}

/// 接続できたときの情報 ([`VoiceEvent::Ready`])。
///
/// Voice Gateway の op 2 Ready (oxicord-model の `VoiceReady`) とは別物で、
/// Session Description まで受け取って音声を送受信できるようになったときに届く。
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct VoiceSessionReady {
    /// 自分の音声の SSRC。
    pub ssrc: u32,
    /// 通信の暗号化のモード。
    pub mode: EncryptionMode,
    /// E2EE (DAVE) のプロトコルのバージョン (0 なら E2EE なし)。
    pub dave_protocol_version: u16,
}

/// 接続が切れたときの情報 ([`VoiceEvent::Disconnected`])。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub struct VoiceDisconnected {
    /// Discord から閉じられたときの close code。通信が途切れたときなどは `None`。
    pub code: Option<u16>,
    /// 次の接続で Resume を試みるか。`false` なら新しいセッションを始める。
    pub resume: bool,
}

/// ほかの人の音声の送信元 (SSRC) ([`VoiceEvent::Speaking`])。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub struct VoiceSpeaking {
    /// 話す人。
    pub user_id: UserId,
    /// その人の音声の SSRC。
    pub ssrc: u32,
    /// 話し方 (マイク・画面共有の音声など)。
    pub flags: SpeakingFlags,
}

/// チャンネルに入った人 ([`VoiceEvent::ClientsConnect`])。
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct VoiceClientsConnect {
    /// 入った人。
    pub user_ids: Vec<UserId>,
}

/// チャンネルから抜けた人 ([`VoiceEvent::ClientDisconnect`])。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub struct VoiceClientDisconnect {
    /// 抜けた人。
    pub user_id: UserId,
}

/// E2EE (DAVE) のプロトコルの変わり目 ([`VoiceEvent::DaveProtocolChanged`])。
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct VoiceDaveProtocolChanged {
    /// 新しいバージョン (0 なら E2EE なし)。
    pub version: u16,
    /// 通話の参加者で見比べるコード (Discord の画面の「音声のプライバシーコード」)。
    pub privacy_code: Option<String>,
}

/// ほかの人の音声のフレーム (20 ms) ([`VoiceEvent::Audio`])。
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct VoiceAudio {
    /// 話した人。SSRC とユーザーの対応 (op 5) がまだ届いていなければ `None`。
    pub user_id: Option<UserId>,
    /// 送り手の SSRC。
    pub ssrc: u32,
    /// RTP の sequence (並べ替えや欠けの検出に使う)。
    pub sequence: u16,
    /// RTP の timestamp (48 kHz のサンプル数)。
    pub timestamp: u32,
    /// Opus のフレーム (E2EE は外してある)。
    pub opus: Vec<u8>,
}

/// この件数ごとに警告する。音声は 1 人あたり 1 秒に 50 個届くので、
/// oxicord-gateway (1000) より大きくしてある。
const BACKLOG_WARN_STEP: usize = 2000;

pub(crate) fn channel() -> (EventSender, VoiceEvents) {
    let (tx, rx) = mpsc::unbounded_channel();
    let backlog = Arc::new(AtomicUsize::new(0));
    (
        EventSender {
            tx,
            backlog: backlog.clone(),
        },
        VoiceEvents { rx, backlog },
    )
}

pub(crate) struct EventSender {
    tx: mpsc::UnboundedSender<VoiceEvent>,
    backlog: Arc<AtomicUsize>,
}

impl EventSender {
    /// 受け取り手がいなくなっていたら `false` (音声の接続はそのまま続ける)。
    pub(crate) fn send(&self, event: VoiceEvent) -> bool {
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
                "voice events are piling up; is the receiver stuck?"
            );
        }
        true
    }
}

/// VC の接続から届くイベントの受け口。
///
/// 容量は無制限 (受け取る側が詰まっても音声の送受信を止めないため)。
#[derive(Debug)]
pub struct VoiceEvents {
    rx: mpsc::UnboundedReceiver<VoiceEvent>,
    backlog: Arc<AtomicUsize>,
}

impl VoiceEvents {
    /// 次のイベントを待つ。接続のタスクが終わると `None`。
    pub async fn recv(&mut self) -> Option<VoiceEvent> {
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
