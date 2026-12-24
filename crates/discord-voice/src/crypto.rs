//! 通信の暗号化 (transport encryption)。クライアントと Discord の音声サーバーの間の暗号化で、
//! E2EE (DAVE) の通話でも、その外側で使う。
//!
//! 使えるのは rtpsize の AEAD の 2 つだけ (ほかのモードは 2024-11-18 で廃止)。
//! どちらも、パケットの形は次のとおり。
//!
//! ```text
//! | 平文のヘッダ (追加認証データ) | 暗号文 | 認証タグ (16 バイト) | nonce (4 バイト) |
//! ```
//!
//! nonce は 32 ビットの数を送るたびに 1 ずつ増やし、ビッグエンディアンで末尾に付ける。
//! 暗号に渡す nonce は、その 4 バイトを先頭に置き、残り (AES-GCM は 8 バイト、
//! `XChaCha20` は 20 バイト) を 0 で埋めたもの。

use std::fmt;

use aes_gcm::Aes256Gcm;
use aes_gcm::aead::{AeadInOut, KeyInit};
use chacha20poly1305::XChaCha20Poly1305;
use discord_model::{EncryptionMode, SecretKey};

/// 認証タグの長さ (2 つのモードで同じ)。
pub const TAG_LEN: usize = 16;

/// パケットの末尾に付ける nonce の長さ。
pub const NONCE_LEN: usize = 4;

/// 鍵の長さ (Session Description の `secret_key`)。
pub const KEY_LEN: usize = 32;

/// 対応している暗号化モード (使いたい順)。ほかのモードは 2024-11-18 で廃止された。
pub const SUPPORTED_MODES: [EncryptionMode; 2] = [
    EncryptionMode::AeadAes256GcmRtpsize,
    EncryptionMode::AeadXChaCha20Poly1305Rtpsize,
];

/// Voice Gateway の Ready の `modes` (使えるモード) から、使うモードを選ぶ。
/// AES-GCM があればそれ (公式の推奨)、なければ `XChaCha20`。どちらもなければ `None`。
#[must_use]
pub fn choose_mode(available: &[EncryptionMode]) -> Option<EncryptionMode> {
    SUPPORTED_MODES.into_iter().find(|m| available.contains(m))
}

/// 暗号化・復号に失敗した。
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[non_exhaustive]
pub enum CryptoError {
    /// パケットが短すぎて、ヘッダ・認証タグ・nonce が入らない。
    #[error("packet is too short to be encrypted ({0} bytes)")]
    TooShort(usize),
    /// 認証タグが合わない (鍵が違う、パケットが壊れている・書き換えられている)。
    #[error("failed to decrypt the packet")]
    Decrypt,
    /// 暗号化できなかった (中身が長すぎるなど)。
    #[error("failed to encrypt the packet")]
    Encrypt,
    /// 対応していない (廃止された) 暗号化モード。
    #[error("unsupported encryption mode: {0}")]
    UnsupportedMode(String),
}

/// 鍵を入れた暗号。Session Description を受け取ったら作る。
#[derive(Clone)]
pub struct Cipher {
    inner: Inner,
}

#[derive(Clone)]
enum Inner {
    // AES の鍵の展開した表は大きいので Box に入れる
    Aes(Box<Aes256Gcm>),
    XChaCha(Box<XChaCha20Poly1305>),
}

// 中の暗号の型は Debug を持たない (鍵も入っている) ので、モードだけを出す
impl fmt::Debug for Cipher {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Cipher")
            .field("mode", &self.mode())
            .finish_non_exhaustive()
    }
}

impl Cipher {
    /// 対応していないモード ([`SUPPORTED_MODES`] 以外) ならエラー。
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

    /// 通信の暗号化のモード。
    #[must_use]
    pub fn mode(&self) -> EncryptionMode {
        match self.inner {
            Inner::Aes(_) => EncryptionMode::AeadAes256GcmRtpsize,
            Inner::XChaCha(_) => EncryptionMode::AeadXChaCha20Poly1305Rtpsize,
        }
    }

    /// パケットを組み立てる: `header` (平文のまま。追加認証データ) + `payload` を暗号化したもの
    /// + 認証タグ + `nonce` (ビッグエンディアン 4 バイト)。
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

    /// パケットを復号する。先頭の `plain_len` バイトが平文のヘッダ (追加認証データ)。
    /// 復号した中身 (rtpsize では拡張の中身を含む) を返す。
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

/// AES-GCM の nonce (12 バイト): 4 バイトを先頭に置き、残りは 0。
fn aes_nonce(nonce: [u8; NONCE_LEN]) -> aes_gcm::aead::Nonce<Aes256Gcm> {
    let mut full = [0u8; 12];
    full[..NONCE_LEN].copy_from_slice(&nonce);
    full.into()
}

/// XChaCha20-Poly1305 の nonce (24 バイト): 4 バイトを先頭に置き、残りは 0。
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
            // ヘッダは平文のまま、末尾に nonce (ビッグエンディアン)
            assert_eq!(&packet[..12], &header);
            assert_eq!(&packet[packet.len() - 4..], &[1, 2, 3, 4]);
            assert_eq!(packet.len(), 12 + 10 + TAG_LEN + NONCE_LEN);
            // 中身は暗号化されている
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
        // ほかのモードの鍵では開けない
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
            // 平文のヘッダも認証される (追加認証データ)
            for i in [0, 11, 12, packet.len() - 5, packet.len() - 1] {
                let mut bad = packet.clone();
                bad[i] ^= 1;
                assert_eq!(c.open(&bad, 12), Err(CryptoError::Decrypt), "byte {i}");
            }
            // 違う鍵
            let other = Cipher::new(&c.mode(), &SecretKey::new([8; KEY_LEN])).unwrap();
            assert_eq!(other.open(&packet, 12), Err(CryptoError::Decrypt));
        }
    }

    #[test]
    fn aad_range_matters() {
        // 平文のヘッダの範囲 (plain_len) を間違えると開けない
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
            // ちょうど (中身が空)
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
