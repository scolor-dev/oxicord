//! Base64 (RFC 4648) and the `Authorization: Basic` value.
//!
//! Written here so that no dependency is added for it.

use oxicord_model::{ApplicationId, ClientSecret};

use crate::request::percent_encode;

pub(crate) const STANDARD: &[u8; 64] =
    b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
#[cfg(feature = "oauth2")]
pub(crate) const URL_SAFE: &[u8; 64] =
    b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";

/// Base64 (RFC 4648). With `pad`, pads with `=` to a multiple of 4 characters.
pub(crate) fn encode(bytes: &[u8], alphabet: &[u8; 64], pad: bool) -> String {
    let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for chunk in bytes.chunks(3) {
        let n = chunk
            .iter()
            .enumerate()
            .fold(0u32, |n, (i, &b)| n | u32::from(b) << (16 - 8 * i));
        let chars = chunk.len() + 1;
        for i in 0..4 {
            if i < chars {
                out.push(char::from(alphabet[(n >> (18 - 6 * i)) as usize & 63]));
            } else if pad {
                out.push('=');
            }
        }
    }
    out
}

/// The `Authorization: Basic` value. As in RFC 6749 section 2.3.1, the ID and secret are
/// encoded as `application/x-www-form-urlencoded` and then joined with `:`
/// (Discord IDs and secrets are alphanumerics and `-_`, so this equals the raw form).
pub(crate) fn basic_credentials(client_id: ApplicationId, client_secret: &ClientSecret) -> String {
    let raw = format!(
        "{}:{}",
        percent_encode(&client_id.to_string()),
        percent_encode(client_secret.expose())
    );
    format!("Basic {}", encode(raw.as_bytes(), STANDARD, true))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encodes_base64() {
        for (bytes, standard, url_safe) in [
            (&b""[..], "", ""),
            (b"f", "Zg==", "Zg"),
            (b"fo", "Zm8=", "Zm8"),
            (b"foo", "Zm9v", "Zm9v"),
            (b"foob", "Zm9vYg==", "Zm9vYg"),
            (b"\xfb\xff", "+/8=", "-_8"),
        ] {
            assert_eq!(encode(bytes, STANDARD, true), standard);
            #[cfg(feature = "oauth2")]
            assert_eq!(encode(bytes, URL_SAFE, false), url_safe);
            #[cfg(not(feature = "oauth2"))]
            let _ = url_safe;
        }
    }

    #[test]
    fn encodes_basic_credentials() {
        // The ID and secret from the official docs' example (the same value as Python's requests)
        assert_eq!(
            basic_credentials(
                ApplicationId::new(332_269_999_912_132_097),
                &ClientSecret::new("937it3ow87i4ery69876wqire")
            ),
            "Basic MzMyMjY5OTk5OTEyMTMyMDk3OjkzN2l0M293ODdpNGVyeTY5ODc2d3FpcmU="
        );
    }
}
