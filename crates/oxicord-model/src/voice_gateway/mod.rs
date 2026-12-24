//! Types for the payloads exchanged over the Voice Gateway (the voice WebSocket).
//!
//! Fields come from the official docs (developers/topics/voice-connections.mdx and
//! developers/topics/opcodes-and-status-codes.mdx), and the DAVE (E2EE) binary messages from the whitepaper
//! (spec/dave-protocol/protocol.md).
//!
//! - `opcode`: opcodes, close codes, encryption modes, Speaking flags, and versions.
//! - `payload`: the JSON payloads (`d`). What is sent ([`VoiceCommand`]) and what is received.
//! - `message`: [`VoiceServerMessage`], which dispatches received JSON by opcode.
//! - `binary`: reading and writing DAVE binary messages (op 25-30).
//!
//! Communication (connecting, heartbeats, reconnection), the `{ op, d, seq }` envelope, UDP audio (RTP, encryption,
//! IP Discovery), and the E2EE of MLS and audio frames belong to oxicord-voice.
//! For video, only the fields in the official docs (Speaking's `SOUNDSHARE` and the quality values of
//! Media Sink Wants) are typed.

mod binary;
mod message;
mod opcode;
mod payload;

pub use binary::{BinaryMessageError, DaveBinaryMessage, ProposalsOperation};
pub use message::VoiceServerMessage;
pub use opcode::{
    DAVE_PROTOCOL_VERSION, EncryptionMode, SpeakingFlags, VOICE_GATEWAY_VERSION, VoiceCloseCode,
    VoiceOpcode,
};
pub use payload::{
    ClientDisconnect, ClientsConnect, DaveExecuteTransition, DaveMlsInvalidCommitWelcome,
    DavePrepareEpoch, DavePrepareTransition, DaveTransitionReady, MediaSinkWants, SecretKey,
    SelectProtocol, SelectProtocolData, SessionDescription, Speaking, VoiceCommand, VoiceHeartbeat,
    VoiceHeartbeatAck, VoiceHello, VoiceIdentify, VoiceReady, VoiceResume, VoiceResumed,
};

#[cfg(test)]
mod tests;
