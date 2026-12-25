//! E2EE (the DAVE protocol) key management and encryption and decryption of audio frames.
//!
//! The MLS group and the frame encryption itself are handled by the davey crate's [`DaveSession`].
//! This module passes the DAVE messages (op 21-30) from the Voice Gateway to `DaveSession` and
//! returns what to send in reply ([`DaveReply`]). It does not own the connection (WebSocket).
//!
//! The flow (from voice-connections.mdx in the official docs and the whitepaper):
//! - On Session Description (op 4) / Prepare Epoch (op 24 with `epoch` 1), recreate the
//!   `DaveSession` and send a key package (op 26).
//! - On receiving the external sender (op 25), set it (it is needed to create the group).
//! - Process proposals (op 27) and send the commit (and welcome) (op 28).
//! - Process the announced commit (op 29) or welcome (op 30), and send op 23 once ready for the
//!   transition. If it cannot be processed, send op 31, recreate the session and resend the key
//!   package.
//! - On transition execution (op 22), start using the new key (or version).
//!
//! Unencrypted frames are accepted (passthrough) only during a transition:
//! - From when the session is created (or recreated) until the transition into the group is
//!   executed. Peers send unencrypted until the transition is executed.
//! - For [`UPGRADE_PASSTHROUGH_SECS`] seconds after executing it (for packets that arrive late).
//! - When a transition that leaves DAVE (op 21, version 0) has been announced.
//!
//! davey remembers, per user, how long to accept them. Here, frames without the DAVE marker
//! (`0xFAFA`) at the end are decided on without passing them to davey (davey logs a warning for
//! short frames even when they could pass through).

use std::borrow::Cow;
use std::collections::HashMap;
use std::fmt;
use std::num::NonZeroU16;

use davey::{DaveSession, MediaType, ProposalsOperationType};
use oxicord_model::{
    DaveBinaryMessage, DaveMlsInvalidCommitWelcome, DavePrepareEpoch, DavePrepareTransition,
    DaveTransitionReady, ProposalsOperation,
};

use crate::pacing::SILENCE_FRAME;

/// The latest supported DAVE protocol version (Identify's `max_dave_protocol_version`).
pub const MAX_DAVE_PROTOCOL_VERSION: u16 = davey::DAVE_PROTOCOL_VERSION;

/// How long (in seconds) unencrypted frames are accepted after executing the transition that
/// starts DAVE. The same as the default of discord.js and libdave.
const UPGRADE_PASSTHROUGH_SECS: u32 = 10;

/// The marker at the end of a DAVE-encrypted frame (the whitepaper's Magic Marker).
const MAGIC_MARKER: [u8; 2] = [0xFA, 0xFA];
/// The minimum length of what is always appended to a DAVE-encrypted frame:
/// auth tag (8) + supplemental size (1) + marker (2).
const MIN_SUPPLEMENTAL_BYTES: usize = 8 + 1 + MAGIC_MARKER.len();

/// Returns whether the frame has the shape of a DAVE-encrypted frame.
fn is_protocol_frame(frame: &[u8]) -> bool {
    frame.len() > MIN_SUPPLEMENTAL_BYTES && frame.ends_with(&MAGIC_MARKER)
}

/// A reply to send to the Voice Gateway.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum DaveReply {
    /// Sent as binary (op 26 key package, op 28 commit and welcome).
    Binary(DaveBinaryMessage),
    /// op 23: ready for the transition.
    TransitionReady(DaveTransitionReady),
    /// op 31: received a commit or welcome that cannot be processed.
    InvalidCommitWelcome(DaveMlsInvalidCommitWelcome),
}

/// The DAVE state of one voice connection.
pub(crate) struct Dave {
    user_id: u64,
    channel_id: u64,
    session: Option<DaveSession>,
    /// The protocol version in use (0 means no E2EE).
    protocol_version: u16,
    /// The version of a group being prepared before the transition executes.
    epoch_protocol_version: Option<u16>,
    /// Prepared transitions (ID -> version after the transition).
    pending: HashMap<u16, u16>,
    /// The external sender (op 25). Also used when the session is recreated.
    external_sender: Option<Vec<u8>>,
}

// davey's `DaveSession` has no `Debug` (and holds keys), so only the state is shown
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
            epoch_protocol_version: None,
            pending: HashMap::new(),
            external_sender: None,
        }
    }

    /// The protocol version in use (0 means no E2EE).
    pub(crate) fn protocol_version(&self) -> u16 {
        self.protocol_version
    }

    /// Returns whether frames can be encrypted and sent (in the group with a key).
    pub(crate) fn is_ready(&self) -> bool {
        self.session.as_ref().is_some_and(DaveSession::is_ready)
    }

    /// A code the call's participants compare to verify (the "voice privacy code" in Discord's UI).
    pub(crate) fn privacy_code(&self) -> Option<String> {
        self.session
            .as_ref()
            .and_then(DaveSession::voice_privacy_code)
            .map(str::to_owned)
    }

    /// op 4 Session Description's `dave_protocol_version`.
    pub(crate) fn on_session_description(&mut self, protocol_version: u16) -> Vec<DaveReply> {
        self.protocol_version = protocol_version;
        self.epoch_protocol_version = None;
        self.reinit(protocol_version)
    }

    /// op 25: the external sender's (Voice Gateway's) public key and credential.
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

    /// op 24: the protocol version or group changes. With `epoch` 1, a new group is created.
    pub(crate) fn on_prepare_epoch(&mut self, epoch: DavePrepareEpoch) -> Vec<DaveReply> {
        if epoch.epoch == 1 {
            self.epoch_protocol_version = Some(epoch.protocol_version);
            return self.reinit(epoch.protocol_version);
        }
        Vec::new()
    }

    /// op 27: proposals. Processes them and returns the commit (and welcome).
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
            // `Unknown`, and values oxicord-model adds later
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

    /// op 29: the commit to use in the next transition.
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

    /// op 30: a welcome to the group.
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

    /// op 21: an announcement of a transition that leaves DAVE (to version 0).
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

    /// op 22: executes an announced transition.
    pub(crate) fn on_execute_transition(&mut self, transition_id: u16) {
        self.execute(transition_id);
    }

    /// Encrypts an outgoing Opus frame. Unchanged if E2EE is not in use.
    /// Returns `None` (do not send) if encryption fails.
    pub(crate) fn encrypt<'a>(&mut self, frame: &'a [u8]) -> Option<Cow<'a, [u8]>> {
        if self.protocol_version == 0 {
            return Some(Cow::Borrowed(frame));
        }
        let session = self.session.as_mut().filter(|s| s.is_ready())?;
        if frame == SILENCE_FRAME {
            return Some(Cow::Borrowed(frame));
        }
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

    /// Decrypts a received frame. Unencrypted frames are passed as is if E2EE is not in use or
    /// during a transition (passthrough).
    /// Returns `None` if it cannot be decrypted (such as an encrypted frame arriving before joining
    /// the group).
    pub(crate) fn decrypt(&mut self, user_id: u64, frame: Vec<u8>) -> Option<Vec<u8>> {
        if frame == SILENCE_FRAME {
            return Some(frame);
        }
        let protocol_version = self.protocol_version;
        let ready_session = self.session.as_mut().filter(|s| s.is_ready());
        if !is_protocol_frame(&frame) {
            let accept = match &ready_session {
                // Not in the group: there is no key, so only unencrypted frames can arrive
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

    /// A commit or welcome was processed, so prepares the transition.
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
            // A transition ID of 0 means (re)initialization, and davey already uses the new key
            self.protocol_version = version;
            self.epoch_protocol_version = None;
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
        self.epoch_protocol_version = None;
        if version != 0
            && let Some(session) = &mut self.session
            && session.is_ready()
        {
            // Started using the group key: unencrypted frames are refused after a short while
            session.set_passthrough_mode(false, Some(UPGRADE_PASSTHROUGH_SECS));
        }
        tracing::debug!(transition_id, version, "executed a DAVE transition");
    }

    /// Received a commit or welcome that cannot be processed: sends op 31, recreates the session
    /// and resends the key package.
    fn recover(&mut self, transition_id: u16) -> Vec<DaveReply> {
        let mut replies = vec![DaveReply::InvalidCommitWelcome(
            DaveMlsInvalidCommitWelcome { transition_id },
        )];
        let version = self.epoch_protocol_version.unwrap_or(self.protocol_version);
        replies.extend(self.reinit(version));
        replies
    }

    /// (Re)creates the session and returns the key package. With version 0, stops the session.
    fn reinit(&mut self, protocol_version: u16) -> Vec<DaveReply> {
        let Some(version) = NonZeroU16::new(protocol_version) else {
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
        // Accept unencrypted frames until the transition into the group is executed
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
    //! Builds a group between davey instances, standing up a fake external sender (playing the
    //! Voice Gateway). The fake external sender is built the same way as in davey's tests (ported
    //! from libdave).

    use openmls::prelude::tls_codec::Serialize as _;
    use openmls::prelude::*;
    use openmls_basic_credential::SignatureKeyPair;
    use openmls_rust_crypto::OpenMlsRustCrypto;

    use super::*;

    const CHANNEL: u64 = 1_234_567_890;
    const USER_A: u64 = 1_111;
    const USER_B: u64 = 2_222;

    /// Plays the Voice Gateway's external sender.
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

        /// The payload of op 25.
        pub(crate) fn package(&self) -> Vec<u8> {
            self.external_sender.tls_serialize_detached().unwrap()
        }

        /// The payload of op 27 (append): a proposal to add the owner of `key_package`.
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

    /// Starts an E2EE call between two users (the same flow as when Discord has a group with
    /// `epoch` 1 created).
    fn establish() -> (Dave, Dave) {
        let sender = TestExternalSender::new(CHANNEL);
        let mut a = Dave::new(USER_A, CHANNEL);
        let mut b = Dave::new(USER_B, CHANNEL);

        // Session Description with version 1 -> send a key package
        let _ = key_package(&a.on_session_description(1));
        let kb = key_package(&b.on_session_description(1));
        assert_eq!(a.protocol_version(), 1);
        assert!(!a.is_ready());

        // The external sender (op 25)
        a.on_external_sender(sender.package());
        b.on_external_sender(sender.package());

        // A proposal to add B (op 27) -> A sends the commit and welcome (op 28)
        let recognized = [USER_A, USER_B];
        let replies = a.on_proposals(
            ProposalsOperation::Append,
            &sender.propose_add(0, &kb),
            &recognized,
        );
        let [DaveReply::Binary(DaveBinaryMessage::CommitWelcome(_))] = replies.as_slice() else {
            panic!("{replies:?}");
        };
        // The commit and welcome cannot be separated from what was sent, so recreate them with
        // davey (the Voice Gateway separates them and distributes them as op 29 / op 30)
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

        // The announced commit (op 29) and the welcome to B (op 30) -> both ready (op 23)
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

        // Execute (op 22)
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
        // The other direction
        let encrypted = b.encrypt(&frame).unwrap().into_owned();
        assert_eq!(a.decrypt(USER_B, encrypted).unwrap(), frame);
        // Silence frames are not encrypted
        assert_eq!(a.encrypt(&SILENCE_FRAME).unwrap().as_ref(), SILENCE_FRAME);
        // Cannot be read with another user's key
        let encrypted = a.encrypt(&frame).unwrap().into_owned();
        assert_eq!(b.decrypt(USER_B, encrypted), None);
    }

    #[test]
    fn downgrade_stops_encrypting_and_accepts_plain_frames() {
        let (mut a, mut b) = establish();
        // A transition that leaves DAVE (op 21 -> op 23 -> op 22)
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

    /// An unencrypted frame without the DAVE marker.
    const PLAIN: [u8; 4] = [0x78, 9, 9, 9];

    #[test]
    fn unencrypted_frames_pass_before_joining_the_group() {
        let mut d = Dave::new(USER_A, CHANNEL);
        let _ = d.on_session_description(1);
        assert!(!d.is_ready());
        assert_eq!(d.decrypt(USER_B, PLAIN.to_vec()).unwrap(), PLAIN);
        // There is no key, so DAVE frames cannot be read
        let mut protocol = vec![0u8; 20];
        protocol.extend_from_slice(&MAGIC_MARKER);
        assert_eq!(d.decrypt(USER_B, protocol), None);
    }

    #[test]
    fn unencrypted_frames_pass_only_during_the_transition() {
        let (mut a, mut b) = establish();
        // Right after executing the transition, unencrypted frames are still accepted
        assert_eq!(b.decrypt(USER_A, PLAIN.to_vec()).unwrap(), PLAIN);
        // Encrypted frames decrypt normally
        let encrypted = a.encrypt(&PLAIN).unwrap().into_owned();
        assert!(is_protocol_frame(&encrypted));
        assert_eq!(b.decrypt(USER_A, encrypted).unwrap(), PLAIN);
        // Once the acceptance time has passed, unencrypted frames are dropped
        b.session
            .as_mut()
            .unwrap()
            .set_passthrough_mode(false, Some(0));
        assert_eq!(b.decrypt(USER_A, PLAIN.to_vec()), None);
        // Silence frames and encrypted frames are unaffected
        assert_eq!(
            b.decrypt(USER_A, SILENCE_FRAME.to_vec()).unwrap(),
            SILENCE_FRAME
        );
        let encrypted = a.encrypt(&PLAIN).unwrap().into_owned();
        assert_eq!(b.decrypt(USER_A, encrypted).unwrap(), PLAIN);
        // Unencrypted frames from a user not in the group are dropped too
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
        // Announcing epoch 1 starts DAVE -> send a key package
        let replies = d.on_prepare_epoch(DavePrepareEpoch {
            protocol_version: 1,
            epoch: 1,
        });
        let _ = key_package(&replies);
        assert_eq!(d.protocol_version(), 0);
        // Keep sending unencrypted until the upgrade executes
        assert_eq!(d.encrypt(&frame).unwrap().as_ref(), frame);
    }
}
