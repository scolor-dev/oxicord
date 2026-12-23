//! Voice Gateway でやり取りする JSON の中身 (`d`) の型。
//!
//! 送るもの ([`VoiceCommand`] を実装する) は、受け取った JSON (テストや記録) も読めるよう
//! `Deserialize` も持つ。受け取るものも、テスト用の偽のサーバーが送れるよう `Serialize` を持つ。

use std::collections::BTreeMap;
use std::fmt;

use serde::de::{self, Deserializer};
use serde::ser::{SerializeMap, Serializer};
use serde::{Deserialize, Serialize};

use crate::{EncryptionMode, GuildId, SpeakingFlags, Token, UserId, VoiceOpcode};

/// Voice Gateway に送るものの `d` の型。送るときの op コードを持つ。
pub trait VoiceCommand: Serialize {
    /// 送るときの op コード。
    const OPCODE: VoiceOpcode;
}

/// op 0: 接続を始める。
///
/// `server_id` / `session_id` / `token` は、メインの Gateway の `VOICE_STATE_UPDATE`
/// (`session_id`) と `VOICE_SERVER_UPDATE` (`token`, `guild_id`) から。
/// トークンは [`Token`] なので Debug には出ない。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct VoiceIdentify {
    /// サーバー (guild) の ID。
    pub server_id: GuildId,
    /// 自分 (bot) の ID。
    pub user_id: UserId,
    pub session_id: String,
    pub token: Token,
    /// 対応している DAVE プロトコルの最新のバージョン。省くか 0 なら対応していない。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_dave_protocol_version: Option<u16>,
}

impl VoiceCommand for VoiceIdentify {
    const OPCODE: VoiceOpcode = VoiceOpcode::Identify;
}

/// op 1: UDP の接続先と暗号化モードを伝える。1 つのセッションで 1 回だけ送る
/// (Resume したあとも送り直さない。2 回送ると 4006 で切られる)。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SelectProtocol {
    /// プロトコル (`udp`)。
    pub protocol: String,
    pub data: SelectProtocolData,
}

impl SelectProtocol {
    /// UDP で、IP Discovery で分かった自分の外から見た IP とポートを伝える。
    #[must_use]
    pub fn udp(address: impl Into<String>, port: u16, mode: EncryptionMode) -> Self {
        Self {
            protocol: "udp".to_owned(),
            data: SelectProtocolData {
                address: address.into(),
                port,
                mode,
            },
        }
    }
}

impl VoiceCommand for SelectProtocol {
    const OPCODE: VoiceOpcode = VoiceOpcode::SelectProtocol;
}

/// Select Protocol の `data`。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SelectProtocolData {
    /// 外から見た自分の IP アドレス。
    pub address: String,
    /// 外から見た自分の UDP のポート。
    pub port: u16,
    /// 使う暗号化モード (Ready の `modes` のどれか)。
    pub mode: EncryptionMode,
}

/// op 2 Ready の中身。Identify が通ったときに届く。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct VoiceReady {
    /// 自分の音声の SSRC (RTP の送信元の番号)。
    pub ssrc: u32,
    /// UDP の接続先の IP アドレス。
    pub ip: String,
    /// UDP の接続先のポート。
    pub port: u16,
    /// 使える暗号化モード。
    pub modes: Vec<EncryptionMode>,
}

/// op 3: ハートビート (バージョン 8 の形)。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct VoiceHeartbeat {
    /// 確かめるための値 (ふつうは今の時刻のミリ秒)。Heartbeat ACK に同じ値が入る。
    pub t: u64,
    /// 最後に受け取ったシーケンス番号 (`seq`)。まだ受け取っていなければ None
    /// (読むときは -1 も None にする)。
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "seq_ack"
    )]
    pub seq_ack: Option<u16>,
}

impl VoiceCommand for VoiceHeartbeat {
    const OPCODE: VoiceOpcode = VoiceOpcode::Heartbeat;
}

/// op 6 Heartbeat ACK の中身 (バージョン 8 の形)。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct VoiceHeartbeatAck {
    /// 送ったハートビートの `t`。
    pub t: u64,
}

/// op 8 Hello の中身。接続した直後に届く。
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct VoiceHello {
    /// ハートビートを送る間隔 (ミリ秒。小数で届くことがある)。
    pub heartbeat_interval: f64,
    /// 使われている Voice Gateway のバージョン。
    #[serde(rename = "v")]
    pub version: u8,
}

/// op 4 Session Description の中身。Select Protocol が通ったときに届く。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SessionDescription {
    /// 使う暗号化モード。
    pub mode: EncryptionMode,
    /// 音声の暗号化の鍵 (32 バイト)。
    pub secret_key: SecretKey,
    /// 最初の DAVE プロトコルのバージョン (0 なら E2EE なし)。
    #[serde(default)]
    pub dave_protocol_version: u16,
}

/// 音声の暗号化の鍵 (32 バイト)。ログに出さないよう Debug は伏せ字にする。
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct SecretKey(pub [u8; 32]);

impl fmt::Debug for SecretKey {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("SecretKey(<redacted>)")
    }
}

/// op 5 Speaking (送受信)。
///
/// 送るとき: `speaking`, `delay` (bot は 0), `ssrc` (自分の SSRC)。音声を送る前に少なくとも
/// 1 回送る (送らないと、SSRC が正しくないとして切られる)。
/// 受け取るとき: ほかの人の `user_id` と `ssrc` の対応。受け取った音声の送り主はこれで分かる。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Speaking {
    pub speaking: SpeakingFlags,
    pub ssrc: u32,
    /// 遅延 (bot は 0)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub delay: Option<u32>,
    /// 話している人 (受け取るときだけ)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub user_id: Option<UserId>,
}

impl Speaking {
    /// 送るときの形 (`delay` は 0)。
    #[must_use]
    pub const fn new(speaking: SpeakingFlags, ssrc: u32) -> Self {
        Self {
            speaking,
            ssrc,
            delay: Some(0),
            user_id: None,
        }
    }
}

impl VoiceCommand for Speaking {
    const OPCODE: VoiceOpcode = VoiceOpcode::Speaking;
}

/// op 7: 切れたセッションを再開する (バージョン 8 の形)。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct VoiceResume {
    /// サーバー (guild) の ID。
    pub server_id: GuildId,
    pub session_id: String,
    pub token: Token,
    /// 最後に受け取ったシーケンス番号 (`seq`)。まだ受け取っていなければ None
    /// (読むときは -1 も None にする)。
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "seq_ack"
    )]
    pub seq_ack: Option<u16>,
}

impl VoiceCommand for VoiceResume {
    const OPCODE: VoiceOpcode = VoiceOpcode::Resume;
}

/// op 9 Resumed の中身 (null)。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct VoiceResumed;

/// op 11 Clients Connect の中身。ほかの人がチャンネルに入った。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ClientsConnect {
    pub user_ids: Vec<UserId>,
}

/// op 13 Client Disconnect の中身。ほかの人がチャンネルから抜けた。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct ClientDisconnect {
    pub user_id: UserId,
}

/// op 15 Media Sink Wants (送受信): どの人の音声を受け取りたいか。
///
/// SSRC ごとに 0-100 (0 なら受け取らない、100 なら受け取る。間の値は映像の画質用)。
/// `any` は、載せていない SSRC すべての値。送るたびに前の指定を置き換える。
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct MediaSinkWants {
    /// 載せていない SSRC の値。
    pub any: Option<u8>,
    /// SSRC ごとの値。
    pub ssrcs: BTreeMap<u32, u8>,
}

impl VoiceCommand for MediaSinkWants {
    const OPCODE: VoiceOpcode = VoiceOpcode::MediaSinkWants;
}

impl Serialize for MediaSinkWants {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let mut map = serializer.serialize_map(None)?;
        if let Some(any) = self.any {
            map.serialize_entry("any", &any)?;
        }
        for (ssrc, value) in &self.ssrcs {
            map.serialize_entry(&ssrc.to_string(), value)?;
        }
        map.end()
    }
}

impl<'de> Deserialize<'de> for MediaSinkWants {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let raw = BTreeMap::<String, u8>::deserialize(deserializer)?;
        let mut out = Self::default();
        for (key, value) in raw {
            if key == "any" {
                out.any = Some(value);
            } else {
                let ssrc = key
                    .parse()
                    .map_err(|_| de::Error::custom(format!("not an SSRC: {key:?}")))?;
                out.ssrcs.insert(ssrc, value);
            }
        }
        Ok(out)
    }
}

/// op 21 DAVE Prepare Transition の中身: DAVE をやめる (バージョン 0 にする) 切り替えが近い。
///
/// `transition_id` が 0 なら (再) 初期化で、すぐに実行してよい。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct DavePrepareTransition {
    pub protocol_version: u16,
    pub transition_id: u16,
}

/// op 22 DAVE Execute Transition の中身: 予告した切り替えを実行する。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct DaveExecuteTransition {
    pub transition_id: u16,
}

/// op 23: 予告された切り替えの準備ができた。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct DaveTransitionReady {
    pub transition_id: u16,
}

impl VoiceCommand for DaveTransitionReady {
    const OPCODE: VoiceOpcode = VoiceOpcode::DaveTransitionReady;
}

/// op 24 DAVE Prepare Epoch の中身: DAVE のバージョンかグループが変わるのが近い。
///
/// `epoch` が 1 なら、新しい MLS のグループを作る (キーパッケージを送る)。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct DavePrepareEpoch {
    pub protocol_version: u16,
    pub epoch: u64,
}

/// op 31: 処理できないコミットかウェルカムを受け取ったので、グループに入れ直してほしい。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct DaveMlsInvalidCommitWelcome {
    /// コミットかウェルカムを受け取った切り替えの ID。
    pub transition_id: u16,
}

impl VoiceCommand for DaveMlsInvalidCommitWelcome {
    const OPCODE: VoiceOpcode = VoiceOpcode::DaveMlsInvalidCommitWelcome;
}

/// `seq_ack` を読む。負の値 (-1 は「まだ受け取っていない」) は None。
fn seq_ack<'de, D: Deserializer<'de>>(deserializer: D) -> Result<Option<u16>, D::Error> {
    match Option::<i64>::deserialize(deserializer)? {
        None => Ok(None),
        Some(n) if n < 0 => Ok(None),
        Some(n) => u16::try_from(n)
            .map(Some)
            .map_err(|_| de::Error::custom(format!("seq_ack out of range: {n}"))),
    }
}
