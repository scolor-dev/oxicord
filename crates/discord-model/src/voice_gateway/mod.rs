//! Voice Gateway (ボイスの WebSocket) でやり取りする中身の型。
//!
//! 項目は公式ドキュメント (developers/topics/voice-connections.mdx と
//! developers/topics/opcodes-and-status-codes.mdx) と、DAVE (E2EE) のバイナリのメッセージは whitepaper
//! (rikka/spec/dave-protocol/protocol.md) から。
//!
//! - `opcode`: op コード・close code・暗号化モード・Speaking のフラグ・バージョン。
//! - `payload`: JSON の中身 (`d`)。送るもの ([`VoiceCommand`]) と受け取るもの。
//! - `message`: 受け取った JSON を op コードで振り分ける [`VoiceServerMessage`]。
//! - `binary`: DAVE のバイナリのメッセージ (op 25-30) の読み書き。
//!
//! 通信 (接続・ハートビート・再接続)、`{ op, d, seq }` の封筒、UDP の音声 (RTP・暗号化・
//! IP Discovery)、MLS と音声のフレームの E2EE は discord-voice が持つ。
//! 映像まわりは、公式ドキュメントにある項目 (Speaking の `SOUNDSHARE`、Media Sink Wants の
//! 画質の値) だけを型にしている。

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
