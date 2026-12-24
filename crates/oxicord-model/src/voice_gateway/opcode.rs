//! Voice Gateway の op コード・close code・暗号化モード・バージョン。
//!
//! 値は公式ドキュメント (developers/topics/opcodes-and-status-codes.mdx の Voice Opcodes /
//! Voice Close Event Codes と、developers/topics/voice-connections.mdx の Gateway Versions /
//! Transport Encryption Modes) から。

/// 使う Voice Gateway のバージョン (接続先の URL に `?v=8` を付ける)。
///
/// 公式ドキュメントで「recommended」のもの。8 から、取りこぼしたメッセージを Resume で
/// 送り直してもらえる (Buffered Resume) ので、ハートビートと Resume に `seq_ack` が要る。
pub const VOICE_GATEWAY_VERSION: u8 = 8;

/// 対応している DAVE プロトコル (E2EE) の最新のバージョン (Identify の
/// `max_dave_protocol_version`)。0 は対応していないことを表す。
pub const DAVE_PROTOCOL_VERSION: u16 = 1;

int_enum! {
    /// Voice Gateway の op コード (ペイロードの `op`)。
    ///
    /// 21-31 は DAVE プロトコル (E2EE) のもの。25-30 は JSON ではなくバイナリで届く・送る
    /// ([`VoiceOpcode::is_binary`] と [`DaveBinaryMessage`](crate::DaveBinaryMessage))。
    /// Discord は公式ドキュメントにない op コード (クライアント向けのもの) も送ってくるので、
    /// それは `Unknown` になる。
    pub enum VoiceOpcode: u8 {
        /// 送信: 接続を始める。
        Identify = 0,
        /// 送信: UDP の接続先 (自分の IP とポート) と暗号化モードを伝える。
        SelectProtocol = 1,
        /// 受信: Identify が通った。SSRC と UDP の接続先を持つ。
        Ready = 2,
        /// 送信: ハートビート。
        Heartbeat = 3,
        /// 受信: Select Protocol が通った。暗号化の鍵を持つ。
        SessionDescription = 4,
        /// 送受信: 話しているかどうか (受け取るときは、ほかの人の SSRC と `user_id` の対応)。
        Speaking = 5,
        /// 受信: ハートビートを受け取った。
        HeartbeatAck = 6,
        /// 送信: 切れたセッションを再開する。
        Resume = 7,
        /// 受信: 接続した直後に届く。ハートビートの間隔を持つ。
        Hello = 8,
        /// 受信: Resume が通った。
        Resumed = 9,
        /// 受信: ほかの人がチャンネルに入った。
        ClientsConnect = 11,
        /// 受信: ほかの人がチャンネルから抜けた。
        ClientDisconnect = 13,
        /// 送受信: どの人の音声を受け取りたいか。
        MediaSinkWants = 15,
        /// 受信: DAVE をやめる (バージョン 0 にする) 切り替えが近い。
        DavePrepareTransition = 21,
        /// 受信: 予告した切り替えを実行する。
        DaveExecuteTransition = 22,
        /// 送信: 予告された切り替えの準備ができた。
        DaveTransitionReady = 23,
        /// 受信: DAVE のバージョンかグループが変わる (新しい epoch) のが近い。
        DavePrepareEpoch = 24,
        /// 受信 (バイナリ): MLS の外部送信者 (Voice Gateway) の資格情報と公開鍵。
        DaveMlsExternalSender = 25,
        /// 送信 (バイナリ): MLS のキーパッケージ (グループに入れてもらうため)。
        DaveMlsKeyPackage = 26,
        /// 受信 (バイナリ): MLS の提案 (追加か取り消し)。
        DaveMlsProposals = 27,
        /// 送信 (バイナリ): MLS のコミットと、必要ならウェルカム。
        DaveMlsCommitWelcome = 28,
        /// 受信 (バイナリ): 次の切り替えで処理する MLS のコミット。
        DaveMlsAnnounceCommitTransition = 29,
        /// 受信 (バイナリ): MLS のグループへのウェルカム。
        DaveMlsWelcome = 30,
        /// 送信: 処理できないコミットかウェルカムを受け取ったので、入れ直してほしい。
        DaveMlsInvalidCommitWelcome = 31,
    }
}

impl VoiceOpcode {
    /// JSON ではなくバイナリのメッセージで送る・届くか (公式ドキュメントの Binary の列)。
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

    /// こちら (クライアント) から送るか (公式ドキュメントの Sent By に client を含むか)。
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

    /// サーバーから届くか (公式ドキュメントの Sent By に server を含むか)。
    #[must_use]
    pub const fn is_sent_by_server(self) -> bool {
        !self.is_sent_by_client() || matches!(self, Self::Speaking | Self::MediaSinkWants)
    }
}

int_enum! {
    /// Voice Gateway が接続を閉じたときの close code。
    pub enum VoiceCloseCode: u16 {
        /// 知らない op コードを送った。
        UnknownOpcode = 4001,
        /// 読めないペイロードを送った。
        FailedToDecode = 4002,
        /// Identify の前に送った。
        NotAuthenticated = 4003,
        /// Identify のトークンが正しくない。
        AuthenticationFailed = 4004,
        /// Identify を 2 回送った。
        AlreadyAuthenticated = 4005,
        /// セッションが無効になった (Select Protocol を 2 回送ったときなど)。
        /// 新しいセッションを始める (メインの Gateway からやり直す)。
        SessionNoLongerValid = 4006,
        /// セッションが切れた。
        SessionTimeout = 4009,
        /// 接続しようとしたサーバーが見つからない。
        ServerNotFound = 4011,
        /// Select Protocol のプロトコルを知らない。
        UnknownProtocol = 4012,
        /// 切断された (蹴られた、メインの Gateway のセッションが切れたなど)。繋ぎ直さない。
        Disconnected = 4014,
        /// ボイスサーバーが落ちた。Resume を試す。
        VoiceServerCrashed = 4015,
        /// 暗号化モードを知らない。
        UnknownEncryptionMode = 4016,
        /// このチャンネルは E2EE (DAVE プロトコル) に対応したクライアントでないと入れない。
        DaveProtocolRequired = 4017,
        /// 形の正しくない要求を送った。
        BadRequest = 4020,
        /// 送信制限を超えたので切断された。繋ぎ直さない。
        RateLimited = 4021,
        /// 通話が終わった (チャンネルが消された、ボイスサーバーが変わったなど)。繋ぎ直さない。
        CallTerminated = 4022,
    }
}

impl VoiceCloseCode {
    /// Resume を試してよいか (公式ドキュメントで「Try resuming」とあるもの)。
    ///
    /// 知らない値 (1006 などの WebSocket の close code、通信が途切れたときを含む) も `true` にする。
    #[must_use]
    pub const fn can_resume(self) -> bool {
        matches!(self, Self::VoiceServerCrashed | Self::Unknown(_))
    }

    /// 繋ぎ直してよいか (公式ドキュメントで「Should not reconnect」とあるものは `false`)。
    ///
    /// Resume できないときは、メインの Gateway の Voice State Update からやり直す
    /// (新しいトークンとセッションをもらう)。
    #[must_use]
    pub const fn can_reconnect(self) -> bool {
        !matches!(
            self,
            Self::Disconnected | Self::RateLimited | Self::CallTerminated
        )
    }

    /// 短い説明 (英語。エラーメッセージ用)。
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
    /// UDP の音声の暗号化モード (Transport Encryption Modes)。
    ///
    /// DAVE (E2EE) を使う通話でも、この暗号化は重ねて使う。
    /// `aead_xchacha20_poly1305_rtpsize` は必ず使えて、対応が必須。
    /// `aead_aes256_gcm_rtpsize` は、使えるとき (Ready の `modes` にあるとき) に優先して使う。
    /// それ以外は非推奨で、もう接続できない (2024-11-18 から)。
    pub enum EncryptionMode {
        /// AEAD AES256-GCM (RTP Size)。使えるなら優先する。nonce は 32 ビットの増えていく
        /// 数で、暗号文のあとに付ける。
        AeadAes256GcmRtpsize = "aead_aes256_gcm_rtpsize",
        /// AEAD `XChaCha20` Poly1305 (RTP Size)。必ず使える (対応必須)。nonce は 32 ビットの
        /// 増えていく数で、暗号文のあとに付ける。
        AeadXChaCha20Poly1305Rtpsize = "aead_xchacha20_poly1305_rtpsize",
        /// 非推奨 (もう使えない)。
        XSalsa20Poly1305LiteRtpsize = "xsalsa20_poly1305_lite_rtpsize",
        /// 非推奨 (もう使えない)。
        AeadAes256Gcm = "aead_aes256_gcm",
        /// 非推奨 (もう使えない)。
        XSalsa20Poly1305 = "xsalsa20_poly1305",
        /// 非推奨 (もう使えない)。
        XSalsa20Poly1305Suffix = "xsalsa20_poly1305_suffix",
        /// 非推奨 (もう使えない)。
        XSalsa20Poly1305Lite = "xsalsa20_poly1305_lite",
    }
}

impl EncryptionMode {
    /// 非推奨 (もう接続に使えない) か。
    #[must_use]
    pub fn is_deprecated(&self) -> bool {
        !matches!(
            self,
            Self::AeadAes256GcmRtpsize | Self::AeadXChaCha20Poly1305Rtpsize | Self::Unknown(_)
        )
    }
}

flags! {
    /// Speaking (op 5) の `speaking`: 何を送っているか。
    ///
    /// 音声を送るときは 0 にしない (ふつうは `MICROPHONE`)。
    pub struct SpeakingFlags: u8 {
        /// ふつうの音声 (話している表示が出る)。
        const MICROPHONE = 1 << 0;
        /// 映像に付く音声 (話している表示は出ない)。
        const SOUNDSHARE = 1 << 1;
        /// 優先スピーカー (ほかの人の音量を下げる)。
        const PRIORITY = 1 << 2;
    }
}
