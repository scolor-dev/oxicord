//! 署名 (Ed25519) の確かめ。
//!
//! Discord は、`X-Signature-Timestamp` の値と本文 (バイト列そのまま) を繋げたものに
//! アプリの秘密鍵で署名し、署名を `X-Signature-Ed25519` に 16 進で入れて送ってくる。
//! それをアプリの公開鍵 (開発者ポータルの General Information の Public Key) で確かめる。

use std::fmt;

use ed25519_dalek::{Signature, VerifyingKey};

/// 署名の入ったヘッダの名前。
pub const SIGNATURE_HEADER: &str = "X-Signature-Ed25519";
/// 署名した時刻の入ったヘッダの名前。
pub const TIMESTAMP_HEADER: &str = "X-Signature-Timestamp";

/// 署名を確かめるのに使う 2 つのヘッダの値。
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SignatureHeaders<'a> {
    /// `X-Signature-Ed25519` (署名、16 進)。
    pub signature: Option<&'a str>,
    /// `X-Signature-Timestamp` (署名した時刻)。
    pub timestamp: Option<&'a str>,
}

impl<'a> SignatureHeaders<'a> {
    /// 2 つのヘッダの値から作る (どちらもあるとき)。
    #[must_use]
    pub const fn new(signature: &'a str, timestamp: &'a str) -> Self {
        Self {
            signature: Some(signature),
            timestamp: Some(timestamp),
        }
    }

    /// ヘッダの名前から値を引く関数で作る (HTTP サーバーのヘッダの型に依らないように)。
    ///
    /// ```
    /// use oxicord_webhook_server::SignatureHeaders;
    ///
    /// let headers = [("x-signature-ed25519", "ab"), ("x-signature-timestamp", "1")];
    /// let found = SignatureHeaders::from_fn(|name| {
    ///     headers
    ///         .iter()
    ///         .find(|(n, _)| n.eq_ignore_ascii_case(name))
    ///         .map(|(_, v)| *v)
    /// });
    /// assert_eq!(found, SignatureHeaders::new("ab", "1"));
    /// ```
    pub fn from_fn(mut get: impl FnMut(&str) -> Option<&'a str>) -> Self {
        Self {
            signature: get(SIGNATURE_HEADER),
            timestamp: get(TIMESTAMP_HEADER),
        }
    }
}

/// 公開鍵が正しくない。
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[non_exhaustive]
pub enum KeyError {
    /// 16 進の 64 文字 (32 バイト) でない。
    #[error("public key must be 64 hex characters")]
    Malformed,
    /// Ed25519 の公開鍵として正しくない。
    #[error("public key is not a valid Ed25519 key")]
    Invalid,
}

/// 署名を確かめられなかった (401 を返す)。
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[non_exhaustive]
pub enum VerifyError {
    /// `X-Signature-Ed25519` ヘッダがない。
    #[error("missing X-Signature-Ed25519 header")]
    MissingSignature,
    /// `X-Signature-Timestamp` ヘッダがない。
    #[error("missing X-Signature-Timestamp header")]
    MissingTimestamp,
    /// 署名が 16 進の 128 文字 (64 バイト) でない。
    #[error("malformed signature")]
    MalformedSignature,
    /// 署名が合わない (本文か時刻が書き換えられた、別のアプリの鍵、など)。
    #[error("signature does not match")]
    BadSignature,
}

/// アプリの公開鍵で署名を確かめるもの。
///
/// 公開鍵は作るときに 1 度だけ確かめる。Clone は安い (32 バイトの写し)。
#[derive(Clone, PartialEq, Eq)]
pub struct Verifier {
    key: VerifyingKey,
}

impl Verifier {
    /// アプリの公開鍵 (16 進の 64 文字) から作る。前後の空白は無視する。
    pub fn new(public_key: &str) -> Result<Self, KeyError> {
        let bytes: [u8; 32] = decode_hex(public_key.trim()).ok_or(KeyError::Malformed)?;
        let key = VerifyingKey::from_bytes(&bytes).map_err(|_| KeyError::Invalid)?;
        Ok(Self { key })
    }

    /// 公開鍵 (32 バイト) から作る。
    pub fn from_bytes(public_key: &[u8; 32]) -> Result<Self, KeyError> {
        let key = VerifyingKey::from_bytes(public_key).map_err(|_| KeyError::Invalid)?;
        Ok(Self { key })
    }

    /// 署名を確かめる。`body` は受け取った本文のバイト列そのまま (読み直したものでなく)。
    ///
    /// 署名した時刻が古すぎるかは確かめない (Discord のドキュメントに決まりがない)。
    pub fn verify(&self, headers: SignatureHeaders<'_>, body: &[u8]) -> Result<(), VerifyError> {
        let signature = headers.signature.ok_or(VerifyError::MissingSignature)?;
        let timestamp = headers.timestamp.ok_or(VerifyError::MissingTimestamp)?;
        let signature: [u8; 64] =
            decode_hex(signature.trim()).ok_or(VerifyError::MalformedSignature)?;
        let signature = Signature::from_bytes(&signature);
        let mut message = Vec::with_capacity(timestamp.len() + body.len());
        message.extend_from_slice(timestamp.as_bytes());
        message.extend_from_slice(body);
        // verify_strict は、正しく作った署名なら必ず通り、作り変えた署名 (malleability) を通さない
        self.key
            .verify_strict(&message, &signature)
            .map_err(|_| VerifyError::BadSignature)
    }
}

impl fmt::Debug for Verifier {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // 公開鍵なので伏せなくてよい
        let hex: String = self
            .key
            .as_bytes()
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect();
        f.debug_tuple("Verifier").field(&hex).finish()
    }
}

/// 16 進の文字列を、ちょうど `N` バイトに読む。長さが違う・16 進でないなら `None`。
fn decode_hex<const N: usize>(text: &str) -> Option<[u8; N]> {
    let text = text.as_bytes();
    if text.len() != N * 2 {
        return None;
    }
    let mut out = [0u8; N];
    let (pairs, _) = text.as_chunks::<2>();
    for (byte, pair) in out.iter_mut().zip(pairs) {
        let high = char::from(pair[0]).to_digit(16)?;
        let low = char::from(pair[1]).to_digit(16)?;
        *byte = u8::try_from(high << 4 | low).ok()?;
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decodes_hex() {
        assert_eq!(decode_hex::<2>("0aFf"), Some([0x0a, 0xff]));
        assert_eq!(decode_hex::<2>("0aF"), None);
        assert_eq!(decode_hex::<2>("0aFg"), None);
        assert_eq!(decode_hex::<1>("+1"), None);
    }
}
