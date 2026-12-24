//! [`VoiceServerMessage`], which dispatches JSON messages from the Voice Gateway by opcode.

use serde::de::DeserializeOwned;
use serde_json::Value;

use crate::{
    ClientDisconnect, ClientsConnect, DaveExecuteTransition, DavePrepareEpoch,
    DavePrepareTransition, MediaSinkWants, SessionDescription, Speaking, VoiceHeartbeatAck,
    VoiceHello, VoiceOpcode, VoiceReady,
};

/// A JSON message from the Voice Gateway (`d` typed according to the opcode).
///
/// Built from the opcode and the payload (`d`) with [`VoiceServerMessage::from_value`] / [`VoiceServerMessage::from_json`].
/// Opcodes that should never arrive and unknown opcodes (Discord also sends opcodes not in the
/// official docs) become [`VoiceServerMessage::Unknown`].
/// Binary messages (op 25-30) are read with [`DaveBinaryMessage`](crate::DaveBinaryMessage).
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub enum VoiceServerMessage {
    /// op 2.
    Ready(VoiceReady),
    /// op 4.
    SessionDescription(SessionDescription),
    /// op 5. Maps another user's SSRC to `user_id`.
    Speaking(Speaking),
    /// op 6.
    HeartbeatAck(VoiceHeartbeatAck),
    /// op 8.
    Hello(VoiceHello),
    /// op 9.
    Resumed,
    /// op 11.
    ClientsConnect(ClientsConnect),
    /// op 13.
    ClientDisconnect(ClientDisconnect),
    /// op 15.
    MediaSinkWants(MediaSinkWants),
    /// op 21.
    DavePrepareTransition(DavePrepareTransition),
    /// op 22.
    DaveExecuteTransition(DaveExecuteTransition),
    /// op 24.
    DavePrepareEpoch(DavePrepareEpoch),
    /// An opcode not typed yet (or one that should never arrive from the server).
    Unknown { op: u8, data: Value },
}

impl VoiceServerMessage {
    /// Builds it from the opcode and the JSON value of the payload.
    ///
    /// An error if the opcode is known but the payload does not match its type.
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

    /// Builds it from the opcode and the JSON string of the payload.
    pub fn from_json(op: u8, data: &str) -> serde_json::Result<Self> {
        Self::from_value(op, serde_json::from_str(data)?)
    }

    /// The opcode.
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
