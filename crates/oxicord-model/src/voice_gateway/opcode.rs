//! Voice Gateway opcodes, close codes, encryption modes, and versions.
//!
//! Values come from the official docs (Voice Opcodes / Voice Close Event Codes in
//! developers/topics/opcodes-and-status-codes.mdx, and Gateway Versions / Transport Encryption Modes in
//! developers/topics/voice-connections.mdx).

/// The Voice Gateway version to use (append `?v=8` to the URL to connect to).
///
/// The one marked "recommended" in the official docs. From 8 on, missed messages are resent on
/// Resume (Buffered Resume), so heartbeats and Resume need `seq_ack`.
pub const VOICE_GATEWAY_VERSION: u8 = 8;

/// The latest supported DAVE protocol (E2EE) version (`max_dave_protocol_version` in
/// Identify). 0 means not supported.
pub const DAVE_PROTOCOL_VERSION: u16 = 1;

int_enum! {
    /// A Voice Gateway opcode (`op` of a payload).
    ///
    /// 21-31 belong to the DAVE protocol (E2EE). 25-30 are received and sent as binary, not JSON
    /// ([`VoiceOpcode::is_binary`] and [`DaveBinaryMessage`](crate::DaveBinaryMessage)).
    /// Discord also sends opcodes that are not in the official docs (those meant for clients),
    /// and they become `Unknown`.
    pub enum VoiceOpcode: u8 {
        /// Sent: starts a connection.
        Identify = 0,
        /// Sent: tells the UDP address (the bot's own IP and port) and the encryption mode.
        SelectProtocol = 1,
        /// Received: Identify succeeded. Holds the SSRC and the UDP address.
        Ready = 2,
        /// Sent: a heartbeat.
        Heartbeat = 3,
        /// Received: Select Protocol succeeded. Holds the encryption key.
        SessionDescription = 4,
        /// Sent and received: whether the user is speaking (when received, maps another user's SSRC to `user_id`).
        Speaking = 5,
        /// Received: the heartbeat was received.
        HeartbeatAck = 6,
        /// Sent: resumes a dropped session.
        Resume = 7,
        /// Received: arrives right after connecting. Holds the heartbeat interval.
        Hello = 8,
        /// Received: Resume succeeded.
        Resumed = 9,
        /// Received: another user joined the channel.
        ClientsConnect = 11,
        /// Received: another user left the channel.
        ClientDisconnect = 13,
        /// Sent and received: whose audio the client wants to receive.
        MediaSinkWants = 15,
        /// Received: a transition that stops DAVE (to version 0) is coming.
        DavePrepareTransition = 21,
        /// Received: executes the announced transition.
        DaveExecuteTransition = 22,
        /// Sent: ready for the announced transition.
        DaveTransitionReady = 23,
        /// Received: a change of the DAVE version or group (a new epoch) is coming.
        DavePrepareEpoch = 24,
        /// Received (binary): the credential and public key of the MLS external sender (the Voice Gateway).
        DaveMlsExternalSender = 25,
        /// Sent (binary): an MLS key package (to be added to the group).
        DaveMlsKeyPackage = 26,
        /// Received (binary): MLS proposals (add or revoke).
        DaveMlsProposals = 27,
        /// Sent (binary): an MLS commit, and a welcome if needed.
        DaveMlsCommitWelcome = 28,
        /// Received (binary): an MLS commit to process at the next transition.
        DaveMlsAnnounceCommitTransition = 29,
        /// Received (binary): a welcome to the MLS group.
        DaveMlsWelcome = 30,
        /// Sent: an unprocessable commit or welcome was received; asks to be re-added.
        DaveMlsInvalidCommitWelcome = 31,
    }
}

impl VoiceOpcode {
    /// Whether it is sent and received as a binary message rather than JSON (the Binary column in the official docs).
    #[must_use]
    pub const fn is_binary(self) -> bool {
        matches!(
            self,
            Self::DaveMlsExternalSender
                | Self::DaveMlsKeyPackage
                | Self::DaveMlsProposals
                | Self::DaveMlsCommitWelcome
                | Self::DaveMlsAnnounceCommitTransition
                | Self::DaveMlsWelcome
        )
    }

    /// Whether it is sent from this side (the client) (whether Sent By in the official docs includes client).
    #[must_use]
    pub const fn is_sent_by_client(self) -> bool {
        matches!(
            self,
            Self::Identify
                | Self::SelectProtocol
                | Self::Heartbeat
                | Self::Speaking
                | Self::Resume
                | Self::MediaSinkWants
                | Self::DaveTransitionReady
                | Self::DaveMlsKeyPackage
                | Self::DaveMlsCommitWelcome
                | Self::DaveMlsInvalidCommitWelcome
        )
    }

    /// Whether it arrives from the server (whether Sent By in the official docs includes server).
    #[must_use]
    pub const fn is_sent_by_server(self) -> bool {
        !self.is_sent_by_client() || matches!(self, Self::Speaking | Self::MediaSinkWants)
    }
}

int_enum! {
    /// The close code when the Voice Gateway closes the connection.
    pub enum VoiceCloseCode: u16 {
        /// An unknown opcode was sent.
        UnknownOpcode = 4001,
        /// An unparsable payload was sent.
        FailedToDecode = 4002,
        /// Something was sent before Identify.
        NotAuthenticated = 4003,
        /// The token in Identify is incorrect.
        AuthenticationFailed = 4004,
        /// Identify was sent twice.
        AlreadyAuthenticated = 4005,
        /// The session is no longer valid (such as when Select Protocol was sent twice).
        /// Start a new session (start over from the main Gateway).
        SessionNoLongerValid = 4006,
        /// The session timed out.
        SessionTimeout = 4009,
        /// The server being connected to was not found.
        ServerNotFound = 4011,
        /// The protocol in Select Protocol is unknown.
        UnknownProtocol = 4012,
        /// Disconnected (kicked, the main Gateway session ended, and so on). Do not reconnect.
        Disconnected = 4014,
        /// The voice server crashed. Try to resume.
        VoiceServerCrashed = 4015,
        /// The encryption mode is unknown.
        UnknownEncryptionMode = 4016,
        /// This channel can only be joined by clients that support E2EE (the DAVE protocol).
        DaveProtocolRequired = 4017,
        /// A malformed request was sent.
        BadRequest = 4020,
        /// Disconnected for exceeding the rate limit. Do not reconnect.
        RateLimited = 4021,
        /// The call ended (the channel was deleted, the voice server changed, and so on). Do not reconnect.
        CallTerminated = 4022,
    }
}

impl VoiceCloseCode {
    /// Whether resuming may be attempted (those marked "Try resuming" in the official docs).
    ///
    /// Unknown values (including WebSocket close codes such as 1006, and dropped connections) are also `true`.
    #[must_use]
    pub const fn can_resume(self) -> bool {
        matches!(self, Self::VoiceServerCrashed | Self::Unknown(_))
    }

    /// Whether reconnecting is allowed (`false` for those marked "Should not reconnect" in the official docs).
    ///
    /// When resuming is not possible, start over from the main Gateway's Voice State Update
    /// (to get a new token and session).
    #[must_use]
    pub const fn can_reconnect(self) -> bool {
        !matches!(
            self,
            Self::Disconnected | Self::RateLimited | Self::CallTerminated
        )
    }

    /// A short description (in English, for error messages).
    #[must_use]
    pub const fn description(self) -> &'static str {
        match self {
            Self::UnknownOpcode => "unknown opcode",
            Self::FailedToDecode => "failed to decode payload",
            Self::NotAuthenticated => "not authenticated",
            Self::AuthenticationFailed => "authentication failed",
            Self::AlreadyAuthenticated => "already authenticated",
            Self::SessionNoLongerValid => "session no longer valid",
            Self::SessionTimeout => "session timed out",
            Self::ServerNotFound => "server not found",
            Self::UnknownProtocol => "unknown protocol",
            Self::Disconnected => "disconnected",
            Self::VoiceServerCrashed => "voice server crashed",
            Self::UnknownEncryptionMode => "unknown encryption mode",
            Self::DaveProtocolRequired => "E2EE/DAVE protocol required",
            Self::BadRequest => "bad request",
            Self::RateLimited => "disconnected: rate limited",
            Self::CallTerminated => "disconnected: call terminated",
            Self::Unknown(_) => "connection closed",
        }
    }
}

str_enum! {
    /// The encryption mode for UDP audio (Transport Encryption Modes).
    ///
    /// Calls that use DAVE (E2EE) still apply this encryption on top.
    /// `aead_xchacha20_poly1305_rtpsize` is always available and support for it is required.
    /// `aead_aes256_gcm_rtpsize` is preferred when available (when it is in Ready's `modes`).
    /// All others are deprecated and can no longer connect (since 2024-11-18).
    pub enum EncryptionMode {
        /// AEAD AES256-GCM (RTP Size). Preferred when available. The nonce is a 32-bit incrementing
        /// counter appended after the ciphertext.
        AeadAes256GcmRtpsize = "aead_aes256_gcm_rtpsize",
        /// AEAD `XChaCha20` Poly1305 (RTP Size). Always available (support required). The nonce is a 32-bit
        /// incrementing counter appended after the ciphertext.
        AeadXChaCha20Poly1305Rtpsize = "aead_xchacha20_poly1305_rtpsize",
        /// Deprecated (no longer usable).
        XSalsa20Poly1305LiteRtpsize = "xsalsa20_poly1305_lite_rtpsize",
        /// Deprecated (no longer usable).
        AeadAes256Gcm = "aead_aes256_gcm",
        /// Deprecated (no longer usable).
        XSalsa20Poly1305 = "xsalsa20_poly1305",
        /// Deprecated (no longer usable).
        XSalsa20Poly1305Suffix = "xsalsa20_poly1305_suffix",
        /// Deprecated (no longer usable).
        XSalsa20Poly1305Lite = "xsalsa20_poly1305_lite",
    }
}

impl EncryptionMode {
    /// Whether it is deprecated (can no longer be used to connect).
    #[must_use]
    pub fn is_deprecated(&self) -> bool {
        !matches!(
            self,
            Self::AeadAes256GcmRtpsize | Self::AeadXChaCha20Poly1305Rtpsize | Self::Unknown(_)
        )
    }
}

flags! {
    /// `speaking` of Speaking (op 5): what is being sent.
    ///
    /// Do not set it to 0 when sending audio (normally `MICROPHONE`).
    pub struct SpeakingFlags: u8 {
        /// Normal audio (shows the speaking indicator).
        const MICROPHONE = 1 << 0;
        /// Audio accompanying video (does not show the speaking indicator).
        const SOUNDSHARE = 1 << 1;
        /// Priority speaker (lowers other users' volume).
        const PRIORITY = 1 << 2;
    }
}
