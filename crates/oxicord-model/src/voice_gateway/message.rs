//! Voice Gateway から届く JSON のメッセージを、op コードで振り分ける [`VoiceServerMessage`]。

use serde::de::DeserializeOwned;
use serde_json::Value;

use crate::{
    ClientDisconnect, ClientsConnect, DaveExecuteTransition, DavePrepareEpoch,
    DavePrepareTransition, MediaSinkWants, SessionDescription, Speaking, VoiceHeartbeatAck,
    VoiceHello, VoiceOpcode, VoiceReady,
};

/// Voice Gateway から届く JSON のメッセージ (`d` を op コードで型にしたもの)。
///
/// [`VoiceServerMessage::from_value`] / [`VoiceServerMessage::from_json`] で、op コードと
/// 中身 (`d`) から作る。届くはずのない op コードと知らない op コード (Discord は公式
/// ドキュメントにない op コードも送ってくる) は [`VoiceServerMessage::Unknown`] になる。
/// バイナリで届くもの (op 25-30) は [`DaveBinaryMessage`](crate::DaveBinaryMessage) で読む。
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub enum VoiceServerMessage {
    /// op 2。
    Ready(VoiceReady),
    /// op 4。
    SessionDescription(SessionDescription),
    /// op 5。ほかの人の SSRC と `user_id` の対応。
    Speaking(Speaking),
    /// op 6。
    HeartbeatAck(VoiceHeartbeatAck),
    /// op 8。
    Hello(VoiceHello),
    /// op 9。
    Resumed,
    /// op 11。
    ClientsConnect(ClientsConnect),
    /// op 13。
    ClientDisconnect(ClientDisconnect),
    /// op 15。
    MediaSinkWants(MediaSinkWants),
    /// op 21。
    DavePrepareTransition(DavePrepareTransition),
    /// op 22。
    DaveExecuteTransition(DaveExecuteTransition),
    /// op 24。
    DavePrepareEpoch(DavePrepareEpoch),
    /// まだ型を付けていない (か、サーバーからは届かないはずの) op コード。
    Unknown { op: u8, data: Value },
}

impl VoiceServerMessage {
    /// op コードと、中身の JSON の値から作る。
    ///
    /// 知っている op コードで中身が型に合わなければエラー。
    pub fn from_value(op: u8, data: Value) -> serde_json::Result<Self> {
        fn decode<T: DeserializeOwned>(data: Value) -> serde_json::Result<T> {
            serde_json::from_value(data)
        }
        Ok(match VoiceOpcode::from(op) {
            VoiceOpcode::Ready => Self::Ready(decode(data)?),
            VoiceOpcode::SessionDescription => Self::SessionDescription(decode(data)?),
            VoiceOpcode::Speaking => Self::Speaking(decode(data)?),
            VoiceOpcode::HeartbeatAck => Self::HeartbeatAck(decode(data)?),
            VoiceOpcode::Hello => Self::Hello(decode(data)?),
            VoiceOpcode::Resumed => Self::Resumed,
            VoiceOpcode::ClientsConnect => Self::ClientsConnect(decode(data)?),
            VoiceOpcode::ClientDisconnect => Self::ClientDisconnect(decode(data)?),
            VoiceOpcode::MediaSinkWants => Self::MediaSinkWants(decode(data)?),
            VoiceOpcode::DavePrepareTransition => Self::DavePrepareTransition(decode(data)?),
            VoiceOpcode::DaveExecuteTransition => Self::DaveExecuteTransition(decode(data)?),
            VoiceOpcode::DavePrepareEpoch => Self::DavePrepareEpoch(decode(data)?),
            _ => Self::Unknown { op, data },
        })
    }

    /// op コードと、中身の JSON の文字列から作る。
    pub fn from_json(op: u8, data: &str) -> serde_json::Result<Self> {
        Self::from_value(op, serde_json::from_str(data)?)
    }

    /// op コード。
    #[must_use]
    pub fn opcode(&self) -> VoiceOpcode {
        match self {
            Self::Ready(_) => VoiceOpcode::Ready,
            Self::SessionDescription(_) => VoiceOpcode::SessionDescription,
            Self::Speaking(_) => VoiceOpcode::Speaking,
            Self::HeartbeatAck(_) => VoiceOpcode::HeartbeatAck,
            Self::Hello(_) => VoiceOpcode::Hello,
            Self::Resumed => VoiceOpcode::Resumed,
            Self::ClientsConnect(_) => VoiceOpcode::ClientsConnect,
            Self::ClientDisconnect(_) => VoiceOpcode::ClientDisconnect,
            Self::MediaSinkWants(_) => VoiceOpcode::MediaSinkWants,
            Self::DavePrepareTransition(_) => VoiceOpcode::DavePrepareTransition,
            Self::DaveExecuteTransition(_) => VoiceOpcode::DaveExecuteTransition,
            Self::DavePrepareEpoch(_) => VoiceOpcode::DavePrepareEpoch,
            Self::Unknown { op, .. } => VoiceOpcode::from(*op),
        }
    }
}

impl crate::Known for VoiceServerMessage {
    fn is_known(&self) -> bool {
        !matches!(self, Self::Unknown { .. })
    }
}
