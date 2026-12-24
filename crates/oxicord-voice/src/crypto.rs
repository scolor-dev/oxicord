//! Transport encryption: the encryption between the client and Discord's voice server, also used
//! as the outer layer in E2EE (DAVE) calls.
//!
//! Only the two rtpsize AEAD modes are available (the other modes were discontinued on
//! 2024-11-18). Both use the following packet layout.
//!
//! ```text
//! | plaintext header (AAD) | ciphertext | auth tag (16 bytes) | nonce (4 bytes) |
//! ```
//!
//! The nonce is a 32-bit number incremented by 1 for every packet sent, appended big-endian at
//! the end. The nonce given to the cipher has those 4 bytes at the start and the rest (8 bytes for
//! AES-GCM, 20 bytes for `XChaCha20`) filled with zeros.

use std::fmt;

use aes_gcm::Aes256Gcm;
use aes_gcm::aead::{AeadInOut, KeyInit};
use chacha20poly1305::XChaCha20Poly1305;
use oxicord_model::{EncryptionMode, SecretKey};

/// The length of the auth tag (the same for both modes).
pub const TAG_LEN: usize = 16;

/// The length of the nonce appended to the end of a packet.
pub const NONCE_LEN: usize = 4;

/// The key length (the `secret_key` of Session Description).
pub const KEY_LEN: usize = 32;

/// The supported encryption modes (in order of preference). The other modes were discontinued on
/// 2024-11-18.
pub const SUPPORTED_MODES: [EncryptionMode; 2] = [
    EncryptionMode::AeadAes256GcmRtpsize,
    EncryptionMode::AeadXChaCha20Poly1305Rtpsize,
];

/// Chooses the mode to use from the `modes` (available modes) of the Voice Gateway's Ready.
/// AES-GCM if present (officially recommended), otherwise `XChaCha20`. `None` if neither is.
#[must_use]
pub fn choose_mode(available: &[EncryptionMode]) -> Option<EncryptionMode> {
    SUPPORTED_MODES.into_iter().find(|m| available.contains(m))
}

/// Encryption or decryption failed.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[non_exhaustive]
pub enum CryptoError {
    /// The packet is too short to hold the header, auth tag and nonce.
    #[error("packet is too short to be encrypted ({0} bytes)")]
    TooShort(usize),
    /// The auth tag does not match (wrong key, or the packet is corrupted or tampered with).
    #[error("failed to decrypt the packet")]
    Decrypt,
    /// Could not encrypt (for example, the payload is too long).
    #[error("failed to encrypt the packet")]
    Encrypt,
    /// An unsupported (discontinued) encryption mode.
    #[error("unsupported encryption mode: {0}")]
    UnsupportedMode(String),
}

/// A cipher holding the key. Created once Session Description arrives.
#[derive(Clone)]
pub struct Cipher {
    inner: Inner,
}

#[derive(Clone)]
enum Inner {
    // The expanded AES key schedule is large, so it is boxed
    Aes(Box<Aes256Gcm>),
    XChaCha(Box<XChaCha20Poly1305>),
}

// The inner cipher types have no `Debug` (and hold the key), so only the mode is shown
impl fmt::Debug for Cipher {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Cipher")
            .field("mode", &self.mode())
            .finish_non_exhaustive()
    }
}

impl Cipher {
    /// Creates a cipher. Returns an error for an unsupported mode (anything not in
    /// [`SUPPORTED_MODES`]).
    pub fn new(mode: &EncryptionMode, key: &SecretKey) -> Result<Self, CryptoError> {
        let inner = match mode {
            EncryptionMode::AeadAes256GcmRtpsize => {
                Inner::Aes(Box::new(Aes256Gcm::new(&(*key.expose()).into())))
            }
            EncryptionMode::AeadXChaCha20Poly1305Rtpsize => {
                Inner::XChaCha(Box::new(XChaCha20Poly1305::new(&(*key.expose()).into())))
            }
            other => return Err(CryptoError::UnsupportedMode(other.as_str().to_owned())),
        };
        Ok(Self { inner })
    }

    /// The transport encryption mode.
    #[must_use]
    pub fn mode(&self) -> EncryptionMode {
        match self.inner {
            Inner::Aes(_) => EncryptionMode::AeadAes256GcmRtpsize,
            Inner::XChaCha(_) => EncryptionMode::AeadXChaCha20Poly1305Rtpsize,
        }
    }

    /// Builds a packet: `header` (left as plaintext; additional authenticated data) + the encrypted
    /// `payload` + the auth tag + `nonce` (4 bytes, big-endian).
    pub fn seal(&self, header: &[u8], payload: &[u8], nonce: u32) -> Result<Vec<u8>, CryptoError> {
        let nonce = nonce.to_be_bytes();
        let mut packet = Vec::with_capacity(header.len() + payload.len() + TAG_LEN + NONCE_LEN);
        packet.extend_from_slice(header);
        packet.extend_from_slice(payload);
        let (aad, body) = packet.split_at_mut(header.len());
        let tag: [u8; TAG_LEN] = match &self.inner {
            Inner::Aes(c) => c
                .encrypt_inout_detached(&aes_nonce(nonce), aad, body.into())
                .map(Into::into),
            Inner::XChaCha(c) => c
                .encrypt_inout_detached(&xchacha_nonce(nonce), aad, body.into())
                .map(Into::into),
        }
        .map_err(|_| CryptoError::Encrypt)?;
        packet.extend_from_slice(&tag);
        packet.extend_from_slice(&nonce);
        Ok(packet)
    }

    /// Decrypts a packet. The first `plain_len` bytes are the plaintext header (additional
    /// authenticated data). Returns the decrypted contents (with rtpsize, including the extension
    /// body).
    pub fn open(&self, packet: &[u8], plain_len: usize) -> Result<Vec<u8>, CryptoError> {
        let too_short = || CryptoError::TooShort(packet.len());
        let body_end = packet
            .len()
            .checked_sub(TAG_LEN + NONCE_LEN)
            .filter(|end| *end >= plain_len)
            .ok_or_else(too_short)?;
        let aad = &packet[..plain_len];
        let tag: [u8; TAG_LEN] = packet[body_end..body_end + TAG_LEN]
            .try_into()
            .map_err(|_| too_short())?;
        let nonce: [u8; NONCE_LEN] = packet[body_end + TAG_LEN..]
            .try_into()
            .map_err(|_| too_short())?;
        let mut body = packet[plain_len..body_end].to_vec();
        match &self.inner {
            Inner::Aes(c) => c.decrypt_inout_detached(
                &aes_nonce(nonce),
                aad,
                body.as_mut_slice().into(),
                &tag.into(),
            ),
            Inner::XChaCha(c) => c.decrypt_inout_detached(
                &xchacha_nonce(nonce),
                aad,
                body.as_mut_slice().into(),
                &tag.into(),
            ),
        }
        .map_err(|_| CryptoError::Decrypt)?;
        Ok(body)
    }
}

/// The AES-GCM nonce (12 bytes): the 4 bytes at the start, the rest zeros.
fn aes_nonce(nonce: [u8; NONCE_LEN]) -> aes_gcm::aead::Nonce<Aes256Gcm> {
    let mut full = [0u8; 12];
    full[..NONCE_LEN].copy_from_slice(&nonce);
    full.into()
}

/// The XChaCha20-Poly1305 nonce (24 bytes): the 4 bytes at the start, the rest zeros.
fn xchacha_nonce(nonce: [u8; NONCE_LEN]) -> chacha20poly1305::XNonce {
    let mut full = [0u8; 24];
    full[..NONCE_LEN].copy_from_slice(&nonce);
    full.into()
}

#[cfg(test)]
mod tests {
    use super::*;

    const KEY: SecretKey = SecretKey::new([7; KEY_LEN]);

    fn both() -> [Cipher; 2] {
        SUPPORTED_MODES.map(|m| Cipher::new(&m, &KEY).unwrap())
    }

    #[test]
    fn prefers_aes_and_rejects_deprecated_modes() {
        let m = |s: &str| EncryptionMode::from(s);
        assert_eq!(
            choose_mode(&[
                m("aead_xchacha20_poly1305_rtpsize"),
                m("aead_aes256_gcm_rtpsize"),
                m("xsalsa20_poly1305"),
            ]),
            Some(EncryptionMode::AeadAes256GcmRtpsize)
        );
        assert_eq!(
            choose_mode(&[m("aead_xchacha20_poly1305_rtpsize")]),
            Some(EncryptionMode::AeadXChaCha20Poly1305Rtpsize)
        );
        assert_eq!(choose_mode(&[m("xsalsa20_poly1305"), m("new_mode")]), None);
        assert!(matches!(
            Cipher::new(&m("xsalsa20_poly1305"), &KEY),
            Err(CryptoError::UnsupportedMode(name)) if name == "xsalsa20_poly1305"
        ));
    }

    #[test]
    fn seals_and_opens() {
        for c in both() {
            let header = [0x80, 0x78, 0, 1, 0, 0, 0, 2, 0, 0, 0, 3];
            let packet = c.seal(&header, b"hello opus", 0x0102_0304).unwrap();
            // The header stays plaintext, with the nonce (big-endian) at the end
            assert_eq!(&packet[..12], &header);
            assert_eq!(&packet[packet.len() - 4..], &[1, 2, 3, 4]);
            assert_eq!(packet.len(), 12 + 10 + TAG_LEN + NONCE_LEN);
            // The payload is encrypted
            assert_ne!(&packet[12..22], b"hello opus");
            assert_eq!(
                c.open(&packet, 12).unwrap(),
                b"hello opus",
                "{:?}",
                c.mode()
            );
        }
    }

    #[test]
    fn modes_produce_different_ciphertext() {
        let [aes, xchacha] = both();
        let h = [0u8; 12];
        let a = aes.seal(&h, b"same", 1).unwrap();
        let x = xchacha.seal(&h, b"same", 1).unwrap();
        assert_ne!(a, x);
        // A key for the other mode cannot open it
        assert_eq!(aes.open(&x, 12), Err(CryptoError::Decrypt));
        assert_eq!(xchacha.open(&a, 12), Err(CryptoError::Decrypt));
    }

    #[test]
    fn nonce_changes_ciphertext() {
        for c in both() {
            let a = c.seal(&[0; 12], b"same", 1).unwrap();
            let b = c.seal(&[0; 12], b"same", 2).unwrap();
            assert_ne!(a[12..16], b[12..16]);
        }
    }

    #[test]
    fn detects_tampering_with_header_body_tag_and_nonce() {
        for c in both() {
            let packet = c.seal(&[0x80; 12], b"payload", 9).unwrap();
            // The plaintext header is authenticated too (additional authenticated data)
            for i in [0, 11, 12, packet.len() - 5, packet.len() - 1] {
                let mut bad = packet.clone();
                bad[i] ^= 1;
                assert_eq!(c.open(&bad, 12), Err(CryptoError::Decrypt), "byte {i}");
            }
            // A different key
            let other = Cipher::new(&c.mode(), &SecretKey::new([8; KEY_LEN])).unwrap();
            assert_eq!(other.open(&packet, 12), Err(CryptoError::Decrypt));
        }
    }

    #[test]
    fn aad_range_matters() {
        // Getting the plaintext header range (plain_len) wrong makes it fail to open
        for c in both() {
            let packet = c.seal(&[0x90; 16], b"payload", 3).unwrap();
            assert!(c.open(&packet, 16).is_ok());
            assert_eq!(c.open(&packet, 12), Err(CryptoError::Decrypt));
        }
    }

    #[test]
    fn rejects_short_packets() {
        for c in both() {
            assert_eq!(c.open(&[0; 31], 12), Err(CryptoError::TooShort(31)));
            // Exactly the minimum (empty payload)
            let empty = c.seal(&[0; 12], b"", 0).unwrap();
            assert_eq!(empty.len(), 32);
            assert_eq!(c.open(&empty, 12).unwrap(), b"");
        }
    }

    #[test]
    fn debug_hides_key() {
        assert!(!format!("{KEY:?}").contains('7'));
        let c = Cipher::new(&EncryptionMode::AeadAes256GcmRtpsize, &KEY).unwrap();
        assert!(!format!("{c:?}").contains('7'));
    }
}
