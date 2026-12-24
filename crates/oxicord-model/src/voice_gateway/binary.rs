//! Voice Gateway binary messages (DAVE op 25-30).
//!
//! The format comes from the official docs (Binary Websocket Messages in developers/topics/voice-connections.mdx) and
//! the DAVE whitepaper (Voice Gateway Opcodes in spec/dave-protocol/protocol.md).
//!
//! ```text
//! server -> client: [sequence number (u16, big-endian)] [opcode (u8)] [payload]
//! client -> server:                                     [opcode (u8)] [payload]
//! ```
//!
//! MLS messages in the payload (`MLSMessage`, `Welcome`, proposal lists, and so on, in the RFC 9420 format)
//! are not parsed here and are kept as bytes. They are parsed by the DAVE implementation (the side holding the MLS group).

use std::fmt;

use crate::VoiceOpcode;

int_enum! {
    /// How proposals are handled in op 27 DAVE MLS Proposals.
    pub enum ProposalsOperation: u8 {
        /// Appends proposals (the payload is a variable-length list of `MLSMessage`).
        Append = 0,
        /// Revokes proposals (the payload is a variable-length list of proposal references (`ProposalRef`)).
        Revoke = 1,
    }
}

/// A DAVE binary message (op 25-30).
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum DaveBinaryMessage {
    /// op 25 (received): the MLS external sender (the Voice Gateway). The payload is an `ExternalSender`
    /// (the signature public key and a basic credential).
    ExternalSender(Vec<u8>),
    /// op 26 (sent): the bot's own MLS key package (`MLSMessage`).
    KeyPackage(Vec<u8>),
    /// op 27 (received): MLS proposals. `proposals` is a list of `MLSMessage` when appending,
    /// and a list of `ProposalRef` when revoking (both starting with a variable-length length prefix).
    Proposals {
        operation: ProposalsOperation,
        proposals: Vec<u8>,
    },
    /// op 28 (sent): an MLS commit (`MLSMessage`), followed by a welcome (`Welcome`) when adding
    /// members.
    CommitWelcome(Vec<u8>),
    /// op 29 (received): an MLS commit to process at the next transition (`MLSMessage`).
    AnnounceCommitTransition { transition_id: u16, commit: Vec<u8> },
    /// op 30 (received): a welcome to the MLS group (`Welcome`).
    Welcome {
        transition_id: u16,
        welcome: Vec<u8>,
    },
}

/// The contents are not logged (they contain key material). Only the lengths are shown.
impl fmt::Debug for DaveBinaryMessage {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let len = |bytes: &Vec<u8>| format!("<{} bytes>", bytes.len());
        match self {
            Self::ExternalSender(b) => f.debug_tuple("ExternalSender").field(&len(b)).finish(),
            Self::KeyPackage(b) => f.debug_tuple("KeyPackage").field(&len(b)).finish(),
            Self::Proposals {
                operation,
                proposals,
            } => f
                .debug_struct("Proposals")
                .field("operation", operation)
                .field("proposals", &len(proposals))
                .finish(),
            Self::CommitWelcome(b) => f.debug_tuple("CommitWelcome").field(&len(b)).finish(),
            Self::AnnounceCommitTransition {
                transition_id,
                commit,
            } => f
                .debug_struct("AnnounceCommitTransition")
                .field("transition_id", transition_id)
                .field("commit", &len(commit))
                .finish(),
            Self::Welcome {
                transition_id,
                welcome,
            } => f
                .debug_struct("Welcome")
                .field("transition_id", transition_id)
                .field("welcome", &len(welcome))
                .finish(),
        }
    }
}

/// Why a binary message could not be read.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum BinaryMessageError {
    /// Too short (a required header is missing).
    TooShort,
    /// An opcode not sent as binary (including unknown opcodes).
    NotBinary(VoiceOpcode),
    /// An opcode that does not arrive (is not sent) in that direction.
    WrongDirection(VoiceOpcode),
}

impl fmt::Display for BinaryMessageError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::TooShort => f.write_str("binary message is too short"),
            Self::NotBinary(op) => write!(f, "opcode {} is not a binary opcode", op.value()),
            Self::WrongDirection(op) => {
                write!(f, "opcode {} is not sent in this direction", op.value())
            }
        }
    }
}

impl std::error::Error for BinaryMessageError {}

impl DaveBinaryMessage {
    /// The opcode.
    #[must_use]
    pub const fn opcode(&self) -> VoiceOpcode {
        match self {
            Self::ExternalSender(_) => VoiceOpcode::DaveMlsExternalSender,
            Self::KeyPackage(_) => VoiceOpcode::DaveMlsKeyPackage,
            Self::Proposals { .. } => VoiceOpcode::DaveMlsProposals,
            Self::CommitWelcome(_) => VoiceOpcode::DaveMlsCommitWelcome,
            Self::AnnounceCommitTransition { .. } => VoiceOpcode::DaveMlsAnnounceCommitTransition,
            Self::Welcome { .. } => VoiceOpcode::DaveMlsWelcome,
        }
    }

    /// Reads a message from the server. Returns the sequence number and the message.
    pub fn decode_from_server(bytes: &[u8]) -> Result<(u16, Self), BinaryMessageError> {
        let [s0, s1, rest @ ..] = bytes else {
            return Err(BinaryMessageError::TooShort);
        };
        let seq = u16::from_be_bytes([*s0, *s1]);
        let message = Self::decode(rest)?;
        if !message.opcode().is_sent_by_server() {
            return Err(BinaryMessageError::WrongDirection(message.opcode()));
        }
        Ok((seq, message))
    }

    /// Reads a message sent by the client (used by the fake server for tests).
    pub fn decode_from_client(bytes: &[u8]) -> Result<Self, BinaryMessageError> {
        let message = Self::decode(bytes)?;
        if !message.opcode().is_sent_by_client() {
            return Err(BinaryMessageError::WrongDirection(message.opcode()));
        }
        Ok(message)
    }

    /// Encodes it in the form sent to the server (without a sequence number).
    #[must_use]
    pub fn encode_to_server(&self) -> Vec<u8> {
        let mut out = Vec::new();
        self.encode_body(&mut out);
        out
    }

    /// Encodes it in the form sent from the server (with a sequence number; used by the fake server for tests).
    #[must_use]
    pub fn encode_from_server(&self, seq: u16) -> Vec<u8> {
        let mut out = seq.to_be_bytes().to_vec();
        self.encode_body(&mut out);
        out
    }

    /// Reads from the opcode onward.
    fn decode(bytes: &[u8]) -> Result<Self, BinaryMessageError> {
        let [op, body @ ..] = bytes else {
            return Err(BinaryMessageError::TooShort);
        };
        let opcode = VoiceOpcode::from(*op);
        let transition = |body: &[u8]| match body {
            [t0, t1, rest @ ..] => Ok((u16::from_be_bytes([*t0, *t1]), rest.to_vec())),
            _ => Err(BinaryMessageError::TooShort),
        };
        Ok(match opcode {
            VoiceOpcode::DaveMlsExternalSender => Self::ExternalSender(body.to_vec()),
            VoiceOpcode::DaveMlsKeyPackage => Self::KeyPackage(body.to_vec()),
            VoiceOpcode::DaveMlsProposals => {
                let [operation, rest @ ..] = body else {
                    return Err(BinaryMessageError::TooShort);
                };
                Self::Proposals {
                    operation: ProposalsOperation::from(*operation),
                    proposals: rest.to_vec(),
                }
            }
            VoiceOpcode::DaveMlsCommitWelcome => Self::CommitWelcome(body.to_vec()),
            VoiceOpcode::DaveMlsAnnounceCommitTransition => {
                let (transition_id, commit) = transition(body)?;
                Self::AnnounceCommitTransition {
                    transition_id,
                    commit,
                }
            }
            VoiceOpcode::DaveMlsWelcome => {
                let (transition_id, welcome) = transition(body)?;
                Self::Welcome {
                    transition_id,
                    welcome,
                }
            }
            other => return Err(BinaryMessageError::NotBinary(other)),
        })
    }

    /// Writes from the opcode onward.
    fn encode_body(&self, out: &mut Vec<u8>) {
        out.push(self.opcode().value());
        match self {
            Self::ExternalSender(b) | Self::KeyPackage(b) | Self::CommitWelcome(b) => {
                out.extend_from_slice(b);
            }
            Self::Proposals {
                operation,
                proposals,
            } => {
                out.push(operation.value());
                out.extend_from_slice(proposals);
            }
            Self::AnnounceCommitTransition {
                transition_id,
                commit: rest,
            }
            | Self::Welcome {
                transition_id,
                welcome: rest,
            } => {
                out.extend_from_slice(&transition_id.to_be_bytes());
                out.extend_from_slice(rest);
            }
        }
    }
}
