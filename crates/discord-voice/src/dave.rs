//! E2EE (DAVE プロトコル) の鍵の管理と、音声のフレームの暗号化・復号。
//!
//! MLS のグループと、フレームの暗号化そのものは davey crate の [`DaveSession`] がする。
//! ここでは Voice Gateway から届いた DAVE のメッセージ (op 21-30) を `DaveSession` に渡し、
//! 返事として送るもの ([`DaveReply`]) を返す。通信 (WebSocket) は持たない。
//!
//! 流れ (公式ドキュメントの voice-connections.mdx と whitepaper から):
//! - Session Description (op 4) / Prepare Epoch (op 24, `epoch` が 1) で、`DaveSession` を
//!   作り直してキーパッケージ (op 26) を送る。
//! - 外部送信者 (op 25) を受け取ったら設定する (グループの作成に要る)。
//! - 提案 (op 27) を処理して、コミット (とウェルカム) を送る (op 28)。
//! - 選ばれたコミット (op 29) かウェルカム (op 30) を処理して、切り替えの準備ができたら
//!   op 23 を送る。処理できなければ op 31 を送り、作り直してキーパッケージを送り直す。
//! - 切り替えの実行 (op 22) で、新しい鍵 (またはバージョン) を使い始める。
//!
//! 暗号化されていないフレームを受け入れる (passthrough) のは、切り替えの途中だけ:
//! - セッションを作った (作り直した) ときから、グループに入る切り替えを実行するまで。
//!   相手は、切り替えが実行されるまで暗号化せずに送ってくる。
//! - 実行したあとも [`UPGRADE_PASSTHROUGH_SECS`] 秒は受け入れる (遅れて届くパケットのため)。
//! - DAVE をやめる切り替え (op 21、バージョン 0) を予告されたとき。
//!
//! いつまで受け入れるかは davey が人ごとに覚えている。ここでは、末尾に DAVE の印 (`0xFAFA`)
//! のないフレームを davey に渡さずに判断する (davey は、素通しできるフレームでも
//! 短いと警告のログを出すため)。

use std::borrow::Cow;
use std::collections::HashMap;
use std::fmt;
use std::num::NonZeroU16;

use davey::{DaveSession, MediaType, ProposalsOperationType};
use discord_model::{
    DaveBinaryMessage, DaveMlsInvalidCommitWelcome, DavePrepareEpoch, DavePrepareTransition,
    DaveTransitionReady, ProposalsOperation,
};

use crate::pacing::SILENCE_FRAME;

/// 対応している DAVE プロトコルの最新のバージョン (Identify の `max_dave_protocol_version`)。
pub const MAX_DAVE_PROTOCOL_VERSION: u16 = davey::DAVE_PROTOCOL_VERSION;

/// DAVE を使い始める切り替えを実行したあと、暗号化されていないフレームを受け入れる時間 (秒)。
/// discord.js と libdave の既定と同じ。
const UPGRADE_PASSTHROUGH_SECS: u32 = 10;

/// DAVE で暗号化したフレームの末尾の印 (whitepaper の Magic Marker)。
const MAGIC_MARKER: [u8; 2] = [0xFA, 0xFA];
/// DAVE で暗号化したフレームの末尾に必ず付くもののいちばん短い長さ:
/// 認証タグ (8) + 付け足しの長さ (1) + 印 (2)。
const MIN_SUPPLEMENTAL_BYTES: usize = 8 + 1 + MAGIC_MARKER.len();

/// DAVE で暗号化したフレームの形をしているか。
fn is_protocol_frame(frame: &[u8]) -> bool {
    frame.len() > MIN_SUPPLEMENTAL_BYTES && frame.ends_with(&MAGIC_MARKER)
}

/// Voice Gateway に送る返事。
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum DaveReply {
    /// バイナリで送るもの (op 26 キーパッケージ、op 28 コミットとウェルカム)。
    Binary(DaveBinaryMessage),
    /// op 23: 切り替えの準備ができた。
    TransitionReady(DaveTransitionReady),
    /// op 31: 処理できないコミットかウェルカムを受け取った。
    InvalidCommitWelcome(DaveMlsInvalidCommitWelcome),
}

/// 1 つの VC の接続の DAVE の状態。
pub(crate) struct Dave {
    user_id: u64,
    channel_id: u64,
    session: Option<DaveSession>,
    /// 今使っているプロトコルのバージョン (0 なら E2EE なし)。
    protocol_version: u16,
    /// 準備した切り替え (ID → 切り替えたあとのバージョン)。
    pending: HashMap<u16, u16>,
    /// 外部送信者 (op 25)。セッションを作り直したときにも使う。
    external_sender: Option<Vec<u8>>,
}

// davey の `DaveSession` は Debug を持たない (鍵も入っている) ので、状態だけを出す
impl fmt::Debug for Dave {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Dave")
            .field("protocol_version", &self.protocol_version)
            .field("ready", &self.is_ready())
            .finish_non_exhaustive()
    }
}

impl Dave {
    pub(crate) fn new(user_id: u64, channel_id: u64) -> Self {
        Self {
            user_id,
            channel_id,
            session: None,
            protocol_version: 0,
            pending: HashMap::new(),
            external_sender: None,
        }
    }

    /// 今使っているプロトコルのバージョン (0 なら E2EE なし)。
    pub(crate) fn protocol_version(&self) -> u16 {
        self.protocol_version
    }

    /// 暗号化して送れる状態か (グループに入って鍵がある)。
    pub(crate) fn is_ready(&self) -> bool {
        self.session.as_ref().is_some_and(DaveSession::is_ready)
    }

    /// 通話の参加者が見比べて確かめるためのコード (Discord の画面の「音声のプライバシーコード」)。
    pub(crate) fn privacy_code(&self) -> Option<String> {
        self.session
            .as_ref()
            .and_then(DaveSession::voice_privacy_code)
            .map(str::to_owned)
    }

    /// op 4 Session Description の `dave_protocol_version`。
    pub(crate) fn on_session_description(&mut self, protocol_version: u16) -> Vec<DaveReply> {
        self.protocol_version = protocol_version;
        self.reinit()
    }

    /// op 25: 外部送信者 (Voice Gateway) の公開鍵と資格情報。
    pub(crate) fn on_external_sender(&mut self, data: Vec<u8>) {
        if let Some(session) = &mut self.session
            && let Err(e) = session.set_external_sender(&data)
        {
            tracing::warn!(
                error = &e as &dyn std::error::Error,
                "failed to set the DAVE external sender"
            );
        }
        self.external_sender = Some(data);
    }

    /// op 24: プロトコルのバージョンかグループが変わる。`epoch` が 1 なら新しいグループを作る。
    pub(crate) fn on_prepare_epoch(&mut self, epoch: DavePrepareEpoch) -> Vec<DaveReply> {
        if epoch.epoch == 1 {
            self.protocol_version = epoch.protocol_version;
            return self.reinit();
        }
        Vec::new()
    }

    /// op 27: 提案。処理してコミット (とウェルカム) を返す。
    pub(crate) fn on_proposals(
        &mut self,
        operation: ProposalsOperation,
        proposals: &[u8],
        recognized_user_ids: &[u64],
    ) -> Vec<DaveReply> {
        let Some(session) = &mut self.session else {
            tracing::debug!("ignoring DAVE proposals without a session");
            return Vec::new();
        };
        let operation = match operation {
            ProposalsOperation::Append => ProposalsOperationType::APPEND,
            ProposalsOperation::Revoke => ProposalsOperationType::REVOKE,
            // `Unknown` と、discord-model があとから足した値
            other => {
                tracing::warn!(
                    operation = other.value(),
                    "unknown DAVE proposals operation"
                );
                return Vec::new();
            }
        };
        match session.process_proposals(operation, proposals, Some(recognized_user_ids)) {
            Ok(Some(cw)) => {
                let mut bytes = cw.commit;
                if let Some(welcome) = cw.welcome {
                    bytes.extend_from_slice(&welcome);
                }
                vec![DaveReply::Binary(DaveBinaryMessage::CommitWelcome(bytes))]
            }
            Ok(None) => Vec::new(),
            Err(e) => {
                tracing::warn!(
                    error = &e as &dyn std::error::Error,
                    "failed to process DAVE proposals"
                );
                Vec::new()
            }
        }
    }

    /// op 29: 次の切り替えで使うコミット。
    pub(crate) fn on_commit(&mut self, transition_id: u16, commit: &[u8]) -> Vec<DaveReply> {
        let Some(session) = &mut self.session else {
            return Vec::new();
        };
        match session.process_commit(commit) {
            Ok(true) => self.prepare(transition_id),
            Ok(false) => Vec::new(),
            Err(e) => {
                tracing::warn!(
                    error = &e as &dyn std::error::Error,
                    transition_id,
                    "failed to process a DAVE commit"
                );
                self.recover(transition_id)
            }
        }
    }

    /// op 30: グループへのウェルカム。
    pub(crate) fn on_welcome(
        &mut self,
        transition_id: u16,
        welcome: &[u8],
        recognized_user_ids: &[u64],
    ) -> Vec<DaveReply> {
        let Some(session) = &mut self.session else {
            return Vec::new();
        };
        match session.process_welcome(welcome, Some(recognized_user_ids)) {
            Ok(()) => self.prepare(transition_id),
            Err(e) => {
                tracing::warn!(
                    error = &e as &dyn std::error::Error,
                    transition_id,
                    "failed to process a DAVE welcome"
                );
                self.recover(transition_id)
            }
        }
    }

    /// op 21: DAVE をやめる (バージョン 0 にする) 切り替えの予告。
    pub(crate) fn on_prepare_transition(&mut self, t: DavePrepareTransition) -> Vec<DaveReply> {
        if let Some(session) = &mut self.session {
            if let Err(e) = session.prepare_transition(t.transition_id, t.protocol_version) {
                tracing::warn!(
                    error = &e as &dyn std::error::Error,
                    "failed to prepare an announced DAVE transition"
                );
            }
            if t.protocol_version == 0 {
                session.set_passthrough_mode(true, None);
            }
        }
        self.pending.insert(t.transition_id, t.protocol_version);
        if t.transition_id == 0 {
            self.execute(0);
            Vec::new()
        } else {
            vec![Self::ready(t.transition_id)]
        }
    }

    /// op 22: 予告した切り替えを実行する。
    pub(crate) fn on_execute_transition(&mut self, transition_id: u16) {
        self.execute(transition_id);
    }

    /// 送る Opus のフレームを暗号化する。E2EE を使っていなければそのまま。
    /// 暗号化に失敗したら `None` (送らない)。
    pub(crate) fn encrypt<'a>(&mut self, frame: &'a [u8]) -> Option<Cow<'a, [u8]>> {
        if self.protocol_version == 0 || frame == SILENCE_FRAME {
            return Some(Cow::Borrowed(frame));
        }
        let Some(session) = self.session.as_mut().filter(|s| s.is_ready()) else {
            // まだグループに入っていない (鍵がない)。暗号化せずに送る
            return Some(Cow::Borrowed(frame));
        };
        match session.encrypt_opus(frame) {
            Ok(encrypted) => Some(encrypted),
            Err(e) => {
                tracing::debug!(
                    error = &e as &dyn std::error::Error,
                    "failed to encrypt a frame with DAVE"
                );
                None
            }
        }
    }

    /// 受け取ったフレームを復号する。暗号化されていないフレームは、E2EE を使っていないか
    /// 切り替えの途中 (passthrough) ならそのまま。
    /// 復号できなければ `None` (グループに入る前に暗号化されたフレームが届いたときなど)。
    pub(crate) fn decrypt(&mut self, user_id: u64, frame: Vec<u8>) -> Option<Vec<u8>> {
        if frame == SILENCE_FRAME {
            return Some(frame);
        }
        let protocol_version = self.protocol_version;
        let ready_session = self.session.as_mut().filter(|s| s.is_ready());
        if !is_protocol_frame(&frame) {
            let accept = match &ready_session {
                // グループに入っていない: 鍵がないので、暗号化されていないフレームしか来ない
                None => true,
                Some(session) => protocol_version == 0 || session.can_passthrough(user_id),
            };
            if !accept {
                tracing::trace!(
                    user_id,
                    len = frame.len(),
                    "dropping an unencrypted frame while DAVE is active"
                );
            }
            return accept.then_some(frame);
        }
        let Some(session) = ready_session else {
            tracing::trace!(user_id, "dropping a DAVE frame before joining the group");
            return None;
        };
        match session.decrypt(user_id, MediaType::AUDIO, &frame) {
            Ok(decrypted) => Some(decrypted),
            Err(e) => {
                tracing::trace!(
                    error = &e as &dyn std::error::Error,
                    user_id,
                    "failed to decrypt a frame with DAVE"
                );
                None
            }
        }
    }

    /// コミットかウェルカムを処理できたので、切り替えを準備する。
    fn prepare(&mut self, transition_id: u16) -> Vec<DaveReply> {
        let Some(session) = &mut self.session else {
            return Vec::new();
        };
        let version = session.protocol_version().get();
        if let Err(e) = session.prepare_transition(transition_id, version) {
            tracing::warn!(
                error = &e as &dyn std::error::Error,
                "failed to prepare a DAVE transition"
            );
        }
        if transition_id == 0 {
            // 切り替えの ID が 0 なら (再) 初期化で、davey はもう新しい鍵を使っている
            self.protocol_version = version;
            Vec::new()
        } else {
            self.pending.insert(transition_id, version);
            vec![Self::ready(transition_id)]
        }
    }

    fn execute(&mut self, transition_id: u16) {
        let Some(version) = self.pending.remove(&transition_id) else {
            tracing::debug!(transition_id, "no prepared DAVE transition to execute");
            return;
        };
        if let Some(session) = &mut self.session
            && let Err(e) = session.execute_transition(transition_id)
        {
            tracing::warn!(
                error = &e as &dyn std::error::Error,
                "failed to execute a DAVE transition"
            );
        }
        self.protocol_version = version;
        if version != 0
            && let Some(session) = &mut self.session
            && session.is_ready()
        {
            // グループの鍵を使い始めた: 暗号化されていないフレームは、少し待ってから断る
            session.set_passthrough_mode(false, Some(UPGRADE_PASSTHROUGH_SECS));
        }
        tracing::debug!(transition_id, version, "executed a DAVE transition");
    }

    /// 処理できないコミットかウェルカムを受け取った: op 31 を送り、作り直して
    /// キーパッケージを送り直す。
    fn recover(&mut self, transition_id: u16) -> Vec<DaveReply> {
        let mut replies = vec![DaveReply::InvalidCommitWelcome(
            DaveMlsInvalidCommitWelcome { transition_id },
        )];
        replies.extend(self.reinit());
        replies
    }

    /// セッションを (作り直して) キーパッケージを返す。バージョン 0 ならセッションを止める。
    fn reinit(&mut self) -> Vec<DaveReply> {
        let Some(version) = NonZeroU16::new(self.protocol_version) else {
            if let Some(session) = &mut self.session {
                if let Err(e) = session.reset() {
                    tracing::warn!(
                        error = &e as &dyn std::error::Error,
                        "failed to reset the DAVE session"
                    );
                }
                session.set_passthrough_mode(true, None);
            }
            return Vec::new();
        };
        let started = match &mut self.session {
            Some(session) => match session.reinit(version, self.user_id, self.channel_id, None) {
                Ok(()) => true,
                Err(e) => {
                    tracing::warn!(
                        error = &e as &dyn std::error::Error,
                        version,
                        "failed to reinitialize the DAVE session"
                    );
                    false
                }
            },
            None => match DaveSession::new(version, self.user_id, self.channel_id, None) {
                Ok(mut session) => {
                    if let Some(sender) = &self.external_sender
                        && let Err(e) = session.set_external_sender(sender)
                    {
                        tracing::warn!(
                            error = &e as &dyn std::error::Error,
                            "failed to set the DAVE external sender on a new session"
                        );
                    }
                    self.session = Some(session);
                    true
                }
                Err(e) => {
                    tracing::warn!(
                        error = &e as &dyn std::error::Error,
                        version,
                        "failed to create a DAVE session"
                    );
                    false
                }
            },
        };
        if !started {
            return Vec::new();
        }
        let Some(session) = &mut self.session else {
            return Vec::new();
        };
        // グループに入る切り替えを実行するまでは、暗号化されていないフレームを受け入れる
        session.set_passthrough_mode(true, None);
        match session.create_key_package() {
            Ok(key_package) => vec![DaveReply::Binary(DaveBinaryMessage::KeyPackage(
                key_package,
            ))],
            Err(e) => {
                tracing::warn!(
                    error = &e as &dyn std::error::Error,
                    "failed to create a DAVE key package"
                );
                Vec::new()
            }
        }
    }

    fn ready(transition_id: u16) -> DaveReply {
        DaveReply::TransitionReady(DaveTransitionReady { transition_id })
    }
}

#[cfg(test)]
pub(crate) mod tests {
    //! davey どうしで、偽の外部送信者 (Voice Gateway の役) を立ててグループを作る。
    //! 偽の外部送信者は davey のテスト (libdave から移したもの) と同じ作り方。

    use openmls::prelude::tls_codec::Serialize as _;
    use openmls::prelude::*;
    use openmls_basic_credential::SignatureKeyPair;
    use openmls_rust_crypto::OpenMlsRustCrypto;

    use super::*;

    const CHANNEL: u64 = 1_234_567_890;
    const USER_A: u64 = 1_111;
    const USER_B: u64 = 2_222;

    /// Voice Gateway の外部送信者の役。
    pub(crate) struct TestExternalSender {
        provider: OpenMlsRustCrypto,
        group_id: GroupId,
        signer: SignatureKeyPair,
        external_sender: ExternalSender,
    }

    impl TestExternalSender {
        pub(crate) fn new(channel_id: u64) -> Self {
            let ciphersuite = Ciphersuite::MLS_128_DHKEMP256_AES128GCM_SHA256_P256;
            let signer = SignatureKeyPair::new(ciphersuite.signature_algorithm()).unwrap();
            let external_sender = ExternalSender::new(
                signer.public().into(),
                BasicCredential::new(vec![0x00, 0x01, 0x01, 0x00]).into(),
            );
            Self {
                provider: OpenMlsRustCrypto::default(),
                group_id: GroupId::from_slice(&channel_id.to_be_bytes()),
                signer,
                external_sender,
            }
        }

        /// op 25 の中身。
        pub(crate) fn package(&self) -> Vec<u8> {
            self.external_sender.tls_serialize_detached().unwrap()
        }

        /// op 27 (足す) の中身: `key_package` の持ち主を足す提案。
        fn propose_add(&self, epoch: u64, key_package: &[u8]) -> Vec<u8> {
            let key_package = KeyPackageIn::tls_deserialize_exact_bytes(key_package)
                .unwrap()
                .validate(self.provider.crypto(), ProtocolVersion::Mls10)
                .unwrap();
            let message = ExternalProposal::new_add::<OpenMlsRustCrypto>(
                key_package,
                self.group_id.clone(),
                GroupEpoch::from(epoch),
                &self.signer,
                SenderExtensionIndex::new(0),
            )
            .unwrap();
            VLBytes::new(message.tls_serialize_detached().unwrap())
                .tls_serialize_detached()
                .unwrap()
        }
    }

    fn key_package(replies: &[DaveReply]) -> Vec<u8> {
        replies
            .iter()
            .find_map(|r| match r {
                DaveReply::Binary(DaveBinaryMessage::KeyPackage(k)) => Some(k.clone()),
                _ => None,
            })
            .expect("a key package should be sent")
    }

    /// 2 人で E2EE の通話を始める (Discord が `epoch` 1 のグループを作らせるときと同じ流れ)。
    fn establish() -> (Dave, Dave) {
        let sender = TestExternalSender::new(CHANNEL);
        let mut a = Dave::new(USER_A, CHANNEL);
        let mut b = Dave::new(USER_B, CHANNEL);

        // Session Description でバージョン 1 → キーパッケージを送る
        let _ = key_package(&a.on_session_description(1));
        let kb = key_package(&b.on_session_description(1));
        assert_eq!(a.protocol_version(), 1);
        assert!(!a.is_ready());

        // 外部送信者 (op 25)
        a.on_external_sender(sender.package());
        b.on_external_sender(sender.package());

        // B を足す提案 (op 27) → A がコミットとウェルカムを送る (op 28)
        let recognized = [USER_A, USER_B];
        let replies = a.on_proposals(
            ProposalsOperation::Append,
            &sender.propose_add(0, &kb),
            &recognized,
        );
        let [DaveReply::Binary(DaveBinaryMessage::CommitWelcome(_))] = replies.as_slice() else {
            panic!("{replies:?}");
        };
        // 送ったものからはコミットとウェルカムを分けられないので、davey で作り直す
        // (Voice Gateway は分けてから op 29 / op 30 で配る)
        let mut a2 = Dave::new(USER_A, CHANNEL);
        let _ = a2.on_session_description(1);
        a2.on_external_sender(sender.package());
        let cw = a2
            .session
            .as_mut()
            .unwrap()
            .process_proposals(
                ProposalsOperationType::APPEND,
                &sender.propose_add(0, &kb),
                Some(&recognized),
            )
            .unwrap()
            .unwrap();
        let mut a = a2;

        // 選ばれたコミット (op 29) と、B へのウェルカム (op 30) → どちらも準備できた (op 23)
        assert_eq!(
            a.on_commit(7, &cw.commit),
            vec![DaveReply::TransitionReady(DaveTransitionReady {
                transition_id: 7
            })]
        );
        assert_eq!(
            b.on_welcome(7, &cw.welcome.unwrap(), &recognized),
            vec![DaveReply::TransitionReady(DaveTransitionReady {
                transition_id: 7
            })]
        );

        // 実行 (op 22)
        a.on_execute_transition(7);
        b.on_execute_transition(7);
        assert!(a.is_ready() && b.is_ready());
        assert_eq!(a.privacy_code(), b.privacy_code());
        assert!(a.privacy_code().is_some());
        (a, b)
    }

    #[test]
    fn encrypts_and_decrypts_frames_between_members() {
        let (mut a, mut b) = establish();
        let frame = [0x78, 1, 2, 3, 4, 5, 6, 7, 8, 9];
        let encrypted = a.encrypt(&frame).unwrap().into_owned();
        assert_ne!(encrypted, frame);
        assert_eq!(b.decrypt(USER_A, encrypted).unwrap(), frame);
        // 逆向き
        let encrypted = b.encrypt(&frame).unwrap().into_owned();
        assert_eq!(a.decrypt(USER_B, encrypted).unwrap(), frame);
        // 無音のフレームは暗号化しない
        assert_eq!(a.encrypt(&SILENCE_FRAME).unwrap().as_ref(), SILENCE_FRAME);
        // 違う人の鍵では読めない
        let encrypted = a.encrypt(&frame).unwrap().into_owned();
        assert_eq!(b.decrypt(USER_B, encrypted), None);
    }

    #[test]
    fn downgrade_stops_encrypting_and_accepts_plain_frames() {
        let (mut a, mut b) = establish();
        // DAVE をやめる切り替え (op 21 → op 23 → op 22)
        let t = DavePrepareTransition {
            protocol_version: 0,
            transition_id: 9,
        };
        assert_eq!(
            a.on_prepare_transition(t),
            vec![DaveReply::TransitionReady(DaveTransitionReady {
                transition_id: 9
            })]
        );
        b.on_prepare_transition(t);
        a.on_execute_transition(9);
        b.on_execute_transition(9);
        assert_eq!(a.protocol_version(), 0);
        let frame = [0x78, 9, 9, 9];
        assert_eq!(a.encrypt(&frame).unwrap().as_ref(), frame);
        assert_eq!(b.decrypt(USER_A, frame.to_vec()).unwrap(), frame);
    }

    /// 暗号化されていない、DAVE の印のないフレーム。
    const PLAIN: [u8; 4] = [0x78, 9, 9, 9];

    #[test]
    fn unencrypted_frames_pass_before_joining_the_group() {
        let mut d = Dave::new(USER_A, CHANNEL);
        let _ = d.on_session_description(1);
        assert!(!d.is_ready());
        assert_eq!(d.decrypt(USER_B, PLAIN.to_vec()).unwrap(), PLAIN);
        // 鍵がないので、DAVE のフレームは読めない
        let mut protocol = vec![0u8; 20];
        protocol.extend_from_slice(&MAGIC_MARKER);
        assert_eq!(d.decrypt(USER_B, protocol), None);
    }

    #[test]
    fn unencrypted_frames_pass_only_during_the_transition() {
        let (mut a, mut b) = establish();
        // 切り替えを実行した直後は、まだ暗号化されていないフレームも受け入れる
        assert_eq!(b.decrypt(USER_A, PLAIN.to_vec()).unwrap(), PLAIN);
        // 暗号化されたフレームはふつうに復号できる
        let encrypted = a.encrypt(&PLAIN).unwrap().into_owned();
        assert!(is_protocol_frame(&encrypted));
        assert_eq!(b.decrypt(USER_A, encrypted).unwrap(), PLAIN);
        // 受け入れる時間が過ぎたら、暗号化されていないフレームは捨てる
        b.session
            .as_mut()
            .unwrap()
            .set_passthrough_mode(false, Some(0));
        assert_eq!(b.decrypt(USER_A, PLAIN.to_vec()), None);
        // 無音のフレームと、暗号化されたフレームは変わらない
        assert_eq!(
            b.decrypt(USER_A, SILENCE_FRAME.to_vec()).unwrap(),
            SILENCE_FRAME
        );
        let encrypted = a.encrypt(&PLAIN).unwrap().into_owned();
        assert_eq!(b.decrypt(USER_A, encrypted).unwrap(), PLAIN);
        // グループにいない人の暗号化されていないフレームも捨てる
        assert_eq!(b.decrypt(9_999, PLAIN.to_vec()), None);
    }

    #[test]
    fn protocol_frames_need_the_marker_and_the_supplemental_bytes() {
        assert!(!is_protocol_frame(&[0xFA, 0xFA]));
        assert!(!is_protocol_frame(
            &[0; MIN_SUPPLEMENTAL_BYTES - 2]
                .iter()
                .chain(&MAGIC_MARKER)
                .copied()
                .collect::<Vec<_>>()
        ));
        assert!(is_protocol_frame(
            &[0; MIN_SUPPLEMENTAL_BYTES - 1]
                .iter()
                .chain(&MAGIC_MARKER)
                .copied()
                .collect::<Vec<_>>()
        ));
        assert!(!is_protocol_frame(&[0; 20]));
    }

    #[test]
    fn invalid_commit_is_reported_and_a_new_key_package_is_sent() {
        let sender = TestExternalSender::new(CHANNEL);
        let mut b = Dave::new(USER_B, CHANNEL);
        let _ = b.on_session_description(1);
        b.on_external_sender(sender.package());
        let replies = b.on_welcome(3, b"not a welcome", &[USER_A, USER_B]);
        assert_eq!(
            replies[0],
            DaveReply::InvalidCommitWelcome(DaveMlsInvalidCommitWelcome { transition_id: 3 })
        );
        let _ = key_package(&replies[1..]);
    }

    #[test]
    fn version_zero_passes_frames_through() {
        let mut d = Dave::new(USER_A, CHANNEL);
        assert!(d.on_session_description(0).is_empty());
        let frame = [1, 2, 3];
        assert_eq!(d.encrypt(&frame).unwrap().as_ref(), frame);
        assert_eq!(d.decrypt(USER_B, frame.to_vec()).unwrap(), frame);
        // epoch 1 の予告で DAVE を使い始める → キーパッケージを送る
        let replies = d.on_prepare_epoch(DavePrepareEpoch {
            protocol_version: 1,
            epoch: 1,
        });
        let _ = key_package(&replies);
        assert_eq!(d.protocol_version(), 1);
        // まだグループに入っていなければ、暗号化せずに送る
        assert_eq!(d.encrypt(&frame).unwrap().as_ref(), frame);
    }
}
