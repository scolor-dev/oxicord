//! Voice Gateway のバイナリのメッセージ (DAVE の op 25-30)。
//!
//! 形は公式ドキュメント (developers/topics/voice-connections.mdx の Binary Websocket Messages) と、
//! DAVE の whitepaper (rikka/spec/dave-protocol/protocol.md の Voice Gateway Opcodes) から。
//!
//! ```text
//! サーバー → クライアント: [シーケンス番号 (u16, ビッグエンディアン)] [op コード (u8)] [中身]
//! クライアント → サーバー:                                         [op コード (u8)] [中身]
//! ```
//!
//! 中身のうち MLS のメッセージ (`MLSMessage`, `Welcome`, 提案の一覧など、RFC 9420 の形) は、
//! ここでは読まずにバイト列のまま持つ。読むのは DAVE の実装 (MLS のグループを持つ側)。

use std::fmt;

use crate::VoiceOpcode;

int_enum! {
    /// op 27 DAVE MLS Proposals の、提案の扱い方。
    pub enum ProposalsOperation: u8 {
        /// 提案を足す (中身は `MLSMessage` の可変長の一覧)。
        Append = 0,
        /// 提案を取り消す (中身は提案の参照 (`ProposalRef`) の可変長の一覧)。
        Revoke = 1,
    }
}

/// DAVE のバイナリのメッセージ (op 25-30)。
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum DaveBinaryMessage {
    /// op 25 (受信): MLS の外部送信者 (Voice Gateway)。中身は `ExternalSender`
    /// (署名の公開鍵と、basic の資格情報)。
    ExternalSender(Vec<u8>),
    /// op 26 (送信): 自分の MLS のキーパッケージ (`MLSMessage`)。
    KeyPackage(Vec<u8>),
    /// op 27 (受信): MLS の提案。`proposals` は、足すなら `MLSMessage` の一覧、
    /// 取り消すなら `ProposalRef` の一覧 (どちらも可変長の長さの見出しから)。
    Proposals {
        operation: ProposalsOperation,
        proposals: Vec<u8>,
    },
    /// op 28 (送信): MLS のコミット (`MLSMessage`) と、メンバーを足すときはウェルカム
    /// (`Welcome`) を続けたもの。
    CommitWelcome(Vec<u8>),
    /// op 29 (受信): 次の切り替えで処理する MLS のコミット (`MLSMessage`)。
    AnnounceCommitTransition { transition_id: u16, commit: Vec<u8> },
    /// op 30 (受信): MLS のグループへのウェルカム (`Welcome`)。
    Welcome {
        transition_id: u16,
        welcome: Vec<u8>,
    },
}

/// 中身はログに出さない (鍵の材料を含む)。長さだけ出す。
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

/// バイナリのメッセージを読めなかった理由。
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum BinaryMessageError {
    /// 短すぎる (必要な見出しがない)。
    TooShort,
    /// バイナリで送らない op コード (知らない op コードを含む)。
    NotBinary(VoiceOpcode),
    /// その向きでは届かない (送らない) op コード。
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
    /// op コード。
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

    /// サーバーから届いたメッセージを読む。シーケンス番号と中身を返す。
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

    /// クライアントが送るメッセージを読む (テスト用の偽のサーバーが使う)。
    pub fn decode_from_client(bytes: &[u8]) -> Result<Self, BinaryMessageError> {
        let message = Self::decode(bytes)?;
        if !message.opcode().is_sent_by_client() {
            return Err(BinaryMessageError::WrongDirection(message.opcode()));
        }
        Ok(message)
    }

    /// サーバーへ送る形にする (シーケンス番号なし)。
    #[must_use]
    pub fn encode_to_server(&self) -> Vec<u8> {
        let mut out = Vec::new();
        self.encode_body(&mut out);
        out
    }

    /// サーバーから届く形にする (シーケンス番号つき。テスト用の偽のサーバーが使う)。
    #[must_use]
    pub fn encode_from_server(&self, seq: u16) -> Vec<u8> {
        let mut out = seq.to_be_bytes().to_vec();
        self.encode_body(&mut out);
        out
    }

    /// op コードから先を読む。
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

    /// op コードから先を書く。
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
