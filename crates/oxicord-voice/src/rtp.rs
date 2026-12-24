//! Building and parsing RTP headers (RFC 3550).
//!
//! Outgoing packets have only the 12-byte fixed header (no CSRC or extension). Incoming packets
//! may carry CSRCs, a header extension and padding, so those are told apart.
//!
//! In the rtpsize encryption modes, the header sent as plaintext (the additional authenticated
//! data of the encryption) is, as in SRTP, "fixed header + CSRCs + (if there is an extension) the
//! first 4 bytes of the extension". The extension body is on the ciphertext side, so it is
//! skipped after decryption.

/// The length of the fixed header.
pub const HEADER_LEN: usize = 12;

/// The first byte with the RTP version (2) in its top 2 bits (no padding, extension or CSRC).
pub const VERSION_BYTE: u8 = 0x80;

/// The payload type of Discord audio (Opus).
pub const OPUS_PAYLOAD_TYPE: u8 = 0x78;

/// The length of the first 4 bytes of an extension (profile and length).
const EXTENSION_PREAMBLE_LEN: usize = 4;

/// The RTP header of an outgoing packet.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RtpHeader {
    /// Incremented by 1 per packet (wraps at 16 bits).
    pub sequence: u16,
    /// The time counted in 48 kHz samples. Increases by 960 per 20 ms frame.
    pub timestamp: u32,
    /// The sender's identifier. Learned from the Voice Gateway's Ready.
    pub ssrc: u32,
}

impl RtpHeader {
    /// Converts it into the 12-byte fixed header (version 2, payload type 0x78).
    #[must_use]
    pub fn to_bytes(&self) -> [u8; HEADER_LEN] {
        let mut b = [0u8; HEADER_LEN];
        b[0] = VERSION_BYTE;
        b[1] = OPUS_PAYLOAD_TYPE;
        b[2..4].copy_from_slice(&self.sequence.to_be_bytes());
        b[4..8].copy_from_slice(&self.timestamp.to_be_bytes());
        b[8..12].copy_from_slice(&self.ssrc.to_be_bytes());
        b
    }
}

/// The kind of a packet received over UDP.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum PacketKind {
    /// RTP, such as audio.
    Rtp,
    /// RTCP (sender/receiver reports, etc.; payload type 72-76 = packet type 200-204). Can be
    /// dropped without reading.
    Rtcp,
}

/// Tells the kind of a packet. `None` if it is not RTP version 2 (such as an IP Discovery
/// response).
#[must_use]
pub fn classify(packet: &[u8]) -> Option<PacketKind> {
    if packet.len() < 2 || packet[0] >> 6 != 2 {
        return None;
    }
    // The RTCP packet type (200-204) sits where the RTP marker bit and payload type (7 bits) are
    match packet[1] & 0x7F {
        72..=76 => Some(PacketKind::Rtcp),
        _ => Some(PacketKind::Rtp),
    }
}

/// The header of a received RTP packet.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ReceivedHeader {
    /// The marker bit.
    pub marker: bool,
    /// The payload type ([`OPUS_PAYLOAD_TYPE`] for audio).
    pub payload_type: u8,
    /// A number incremented by 1 per packet (wraps at 16 bits).
    pub sequence: u16,
    /// The time counted in 48 kHz samples.
    pub timestamp: u32,
    /// The sender's identifier.
    pub ssrc: u32,
    /// The number of CSRCs.
    pub csrc_count: u8,
    /// Whether there is padding (the last byte after decryption is the padding length).
    pub padding: bool,
    /// The header extension's profile (such as `0xBEDE`) and body length (in bytes), if any.
    pub extension: Option<Extension>,
    /// The length of the part sent as plaintext (fixed header + CSRCs + first 4 bytes of the
    /// extension). In the rtpsize encryption modes, everything up to here is the additional
    /// authenticated data and the ciphertext starts here.
    pub plain_len: usize,
}

/// An RTP header extension.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Extension {
    /// The kind of extension (`0xBEDE` is the one-byte header format of RFC 8285).
    pub profile: u16,
    /// The body length (in bytes). With rtpsize, it is at the start of the ciphertext.
    pub len: usize,
}

/// The packet could not be read as RTP.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
#[non_exhaustive]
pub enum RtpError {
    /// The header does not fit (the value is the packet length).
    #[error("packet is too short ({0} bytes)")]
    TooShort(usize),
    /// The RTP version is not 2.
    #[error("not an RTP version 2 packet")]
    BadVersion,
    /// The header extension body does not fit in the decrypted contents.
    #[error("header extension does not fit in the payload")]
    BadExtension,
    /// The padding length is invalid (0, or longer than the contents).
    #[error("padding is longer than the payload")]
    BadPadding,
}

impl ReceivedHeader {
    /// Reads the header from the start of a packet.
    pub fn parse(packet: &[u8]) -> Result<Self, RtpError> {
        if packet.len() < HEADER_LEN {
            return Err(RtpError::TooShort(packet.len()));
        }
        if packet[0] >> 6 != 2 {
            return Err(RtpError::BadVersion);
        }
        let padding = packet[0] & 0x20 != 0;
        let has_extension = packet[0] & 0x10 != 0;
        let csrc_count = packet[0] & 0x0F;
        let mut plain_len = HEADER_LEN + usize::from(csrc_count) * 4;
        let extension = if has_extension {
            let preamble = packet
                .get(plain_len..plain_len + EXTENSION_PREAMBLE_LEN)
                .ok_or(RtpError::TooShort(packet.len()))?;
            plain_len += EXTENSION_PREAMBLE_LEN;
            Some(Extension {
                profile: u16::from_be_bytes([preamble[0], preamble[1]]),
                len: usize::from(u16::from_be_bytes([preamble[2], preamble[3]])) * 4,
            })
        } else {
            None
        };
        if packet.len() < plain_len {
            return Err(RtpError::TooShort(packet.len()));
        }
        Ok(Self {
            marker: packet[1] & 0x80 != 0,
            payload_type: packet[1] & 0x7F,
            sequence: u16::from_be_bytes([packet[2], packet[3]]),
            timestamp: u32::from_be_bytes([packet[4], packet[5], packet[6], packet[7]]),
            ssrc: u32::from_be_bytes([packet[8], packet[9], packet[10], packet[11]]),
            csrc_count,
            padding,
            extension,
            plain_len,
        })
    }

    /// Returns the body (the Opus frame) of the decrypted contents with the extension body and
    /// padding removed.
    pub fn payload<'a>(&self, decrypted: &'a [u8]) -> Result<&'a [u8], RtpError> {
        let mut body = decrypted;
        if self.padding {
            let pad = usize::from(*body.last().ok_or(RtpError::BadPadding)?);
            if pad == 0 || pad > body.len() {
                return Err(RtpError::BadPadding);
            }
            body = &body[..body.len() - pad];
        }
        if let Some(ext) = self.extension {
            body = body.get(ext.len..).ok_or(RtpError::BadExtension)?;
        }
        Ok(body)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn writes_fixed_header() {
        let h = RtpHeader {
            sequence: 0x0102,
            timestamp: 0x0304_0506,
            ssrc: 0x0708_090A,
        };
        assert_eq!(h.to_bytes(), [0x80, 0x78, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10]);
        let back = ReceivedHeader::parse(&h.to_bytes()).unwrap();
        assert_eq!(back.sequence, 0x0102);
        assert_eq!(back.timestamp, 0x0304_0506);
        assert_eq!(back.ssrc, 0x0708_090A);
        assert_eq!(back.payload_type, OPUS_PAYLOAD_TYPE);
        assert_eq!(back.plain_len, HEADER_LEN);
        assert!(!back.marker && !back.padding && back.extension.is_none());
    }

    #[test]
    fn reads_csrc_and_extension_preamble_as_plain_header() {
        // Two CSRCs + an extension (0xBEDE, a one-word body)
        let mut p = vec![0x80 | 0x10 | 2, 0x80 | 0x78, 0, 9, 0, 0, 0, 1, 0, 0, 0, 7];
        p.extend_from_slice(&[0xAA; 8]); // CSRC
        p.extend_from_slice(&[0xBE, 0xDE, 0, 1]); // first 4 bytes of the extension
        p.extend_from_slice(&[0x11; 4]); // extension body (ciphertext side)
        p.extend_from_slice(b"opus");
        let h = ReceivedHeader::parse(&p).unwrap();
        assert!(h.marker);
        assert_eq!(h.csrc_count, 2);
        assert_eq!(
            h.extension,
            Some(Extension {
                profile: 0xBEDE,
                len: 4
            })
        );
        assert_eq!(h.plain_len, 12 + 8 + 4);
        // Decrypted contents = extension body + Opus
        assert_eq!(h.payload(&p[h.plain_len..]).unwrap(), b"opus");
    }

    #[test]
    fn strips_padding_after_decryption() {
        let p = [0x80 | 0x20, 0x78, 0, 1, 0, 0, 0, 0, 0, 0, 0, 1];
        let h = ReceivedHeader::parse(&p).unwrap();
        assert!(h.padding);
        assert_eq!(h.payload(b"opus\0\0\x03").unwrap(), b"opus");
        assert_eq!(h.payload(b"op\x09"), Err(RtpError::BadPadding));
        assert_eq!(h.payload(b"op\0"), Err(RtpError::BadPadding));
        assert_eq!(h.payload(b""), Err(RtpError::BadPadding));
    }

    #[test]
    fn rejects_broken_packets() {
        assert_eq!(
            ReceivedHeader::parse(&[0x80; 5]),
            Err(RtpError::TooShort(5))
        );
        assert_eq!(
            ReceivedHeader::parse(&[0x40; 12]),
            Err(RtpError::BadVersion)
        );
        // Should have 15 CSRCs, but they are missing
        assert!(matches!(
            ReceivedHeader::parse(&[0x8F, 0x78, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]),
            Err(RtpError::TooShort(12))
        ));
        // Should have an extension, but its first 4 bytes are missing
        assert!(matches!(
            ReceivedHeader::parse(&[0x90, 0x78, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0xBE]),
            Err(RtpError::TooShort(13))
        ));
        // The extension body is longer than the decrypted contents
        let h =
            ReceivedHeader::parse(&[0x90, 0x78, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0xBE, 0xDE, 0, 2])
                .unwrap();
        assert_eq!(h.payload(&[0; 7]), Err(RtpError::BadExtension));
    }

    #[test]
    fn classifies_rtcp_and_non_rtp() {
        assert_eq!(
            classify(
                &RtpHeader {
                    sequence: 0,
                    timestamp: 0,
                    ssrc: 0
                }
                .to_bytes()
            ),
            Some(PacketKind::Rtp)
        );
        for kind in 200u8..=204 {
            assert_eq!(
                classify(&[0x81, kind, 0, 7]),
                Some(PacketKind::Rtcp),
                "{kind}"
            );
        }
        // An IP Discovery response (starts with 0x00 0x02)
        assert_eq!(classify(&[0x00, 0x02, 0, 70]), None);
        assert_eq!(classify(&[0x80]), None);
    }
}
