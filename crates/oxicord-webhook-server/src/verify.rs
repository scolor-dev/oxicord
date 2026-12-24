//! Signature (Ed25519) verification.
//!
//! Discord signs the concatenation of the `X-Signature-Timestamp` value and the body (the bytes
//! as they are) with the app's private key, and sends the signature in hex in
//! `X-Signature-Ed25519`. This is verified with the app's public key (the Public Key under
//! General Information in the Developer Portal).

use std::fmt;

use ed25519_dalek::{Signature, VerifyingKey};

/// The name of the header that holds the signature.
pub const SIGNATURE_HEADER: &str = "X-Signature-Ed25519";
/// The name of the header that holds the signing time.
pub const TIMESTAMP_HEADER: &str = "X-Signature-Timestamp";

/// The values of the two headers used to verify a signature.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SignatureHeaders<'a> {
    /// `X-Signature-Ed25519` (the signature, in hex).
    pub signature: Option<&'a str>,
    /// `X-Signature-Timestamp` (the signing time).
    pub timestamp: Option<&'a str>,
}

impl<'a> SignatureHeaders<'a> {
    /// Creates it from the two header values (when both are present).
    #[must_use]
    pub const fn new(signature: &'a str, timestamp: &'a str) -> Self {
        Self {
            signature: Some(signature),
            timestamp: Some(timestamp),
        }
    }

    /// Creates it from a function that looks up a value by header name (so as not to depend on an
    /// HTTP server's header type).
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

/// The public key is invalid.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[non_exhaustive]
pub enum KeyError {
    /// Not 64 hex characters (32 bytes).
    #[error("public key must be 64 hex characters")]
    Malformed,
    /// Not a valid Ed25519 public key.
    #[error("public key is not a valid Ed25519 key")]
    Invalid,
}

/// The signature could not be verified (401 is returned).
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[non_exhaustive]
pub enum VerifyError {
    /// The `X-Signature-Ed25519` header is missing.
    #[error("missing X-Signature-Ed25519 header")]
    MissingSignature,
    /// The `X-Signature-Timestamp` header is missing.
    #[error("missing X-Signature-Timestamp header")]
    MissingTimestamp,
    /// The signature is not 128 hex characters (64 bytes).
    #[error("malformed signature")]
    MalformedSignature,
    /// The signature does not match (the body or time was altered, another app's key, etc.).
    #[error("signature does not match")]
    BadSignature,
}

/// Verifies signatures with the app's public key.
///
/// The public key is checked only once, at creation. Cloning is cheap (a 32-byte copy).
#[derive(Clone, PartialEq, Eq)]
pub struct Verifier {
    key: VerifyingKey,
}

impl Verifier {
    /// Creates it from the app's public key (64 hex characters). Surrounding whitespace is ignored.
    pub fn new(public_key: &str) -> Result<Self, KeyError> {
        let bytes: [u8; 32] = decode_hex(public_key.trim()).ok_or(KeyError::Malformed)?;
        let key = VerifyingKey::from_bytes(&bytes).map_err(|_| KeyError::Invalid)?;
        Ok(Self { key })
    }

    /// Creates it from a public key (32 bytes).
    pub fn from_bytes(public_key: &[u8; 32]) -> Result<Self, KeyError> {
        let key = VerifyingKey::from_bytes(public_key).map_err(|_| KeyError::Invalid)?;
        Ok(Self { key })
    }

    /// Verifies a signature. `body` is the received body bytes as they are (not re-serialized).
    ///
    /// Does not check whether the signing time is too old (the Discord docs set no rule).
    pub fn verify(&self, headers: SignatureHeaders<'_>, body: &[u8]) -> Result<(), VerifyError> {
        let signature = headers.signature.ok_or(VerifyError::MissingSignature)?;
        let timestamp = headers.timestamp.ok_or(VerifyError::MissingTimestamp)?;
        let signature: [u8; 64] =
            decode_hex(signature.trim()).ok_or(VerifyError::MalformedSignature)?;
        let signature = Signature::from_bytes(&signature);
        let mut message = Vec::with_capacity(timestamp.len() + body.len());
        message.extend_from_slice(timestamp.as_bytes());
        message.extend_from_slice(body);
        // verify_strict always accepts correctly made signatures and rejects altered ones
        // (malleability)
        self.key
            .verify_strict(&message, &signature)
            .map_err(|_| VerifyError::BadSignature)
    }
}

impl fmt::Debug for Verifier {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // It is a public key, so it need not be redacted
        let hex: String = self
            .key
            .as_bytes()
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect();
        f.debug_tuple("Verifier").field(&hex).finish()
    }
}

/// Reads a hex string into exactly `N` bytes. Returns `None` if the length differs or it is not
/// hex.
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
