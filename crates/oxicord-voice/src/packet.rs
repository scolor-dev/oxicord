//! Conversion between audio frames (Opus) and the encrypted RTP packets sent and received over UDP.
//!
//! A "frame" here is the content inside the transport encryption. In E2EE (DAVE) calls, the frame
//! is the Opus frame encrypted with DAVE (DAVE is applied as a layer outside this one).

use std::collections::HashMap;
use std::hash::{BuildHasher, RandomState};

use crate::crypto::{Cipher, CryptoError};
use crate::pacing::SAMPLES_PER_FRAME;
use crate::rtp::{self, OPUS_PAYLOAD_TYPE, PacketKind, ReceivedHeader, RtpError, RtpHeader};

/// The maximum size of a packet received over UDP (the length of the receive buffer).
pub(crate) const MAX_UDP_PACKET: usize = 2048;

/// When the sequence goes back by more than this, the sender is taken to have restarted counting
/// (not resending), and the packet is accepted.
const RESTART_GAP: i16 = 1000;

/// The sending state (sequence, timestamp, nonce). Advanced each time a frame is sent.
#[derive(Debug)]
pub struct Outgoing {
    cipher: Cipher,
    ssrc: u32,
    sequence: u16,
    timestamp: u32,
    nonce: u32,
}

impl Outgoing {
    /// Creates the sending state. The sequence and timestamp start from random values (as RTP
    /// requires); the nonce starts at 0.
    #[must_use]
    pub fn new(cipher: Cipher, ssrc: u32) -> Self {
        let random = RandomState::new().hash_one(ssrc);
        // Take 16 and 32 bits out of a random 64-bit value (the truncation is intended)
        Self::starting_at(cipher, ssrc, (random >> 32) as u16, random as u32, 0)
    }

    /// Creates one with the given starting values (for tests).
    #[must_use]
    pub fn starting_at(
        cipher: Cipher,
        ssrc: u32,
        sequence: u16,
        timestamp: u32,
        nonce: u32,
    ) -> Self {
        Self {
            cipher,
            ssrc,
            sequence,
            timestamp,
            nonce,
        }
    }

    /// The SSRC of the bot's own audio.
    #[must_use]
    pub fn ssrc(&self) -> u32 {
        self.ssrc
    }

    /// The sequence of the next packet to send.
    #[must_use]
    pub fn sequence(&self) -> u16 {
        self.sequence
    }

    /// The timestamp of the next packet to send.
    #[must_use]
    pub fn timestamp(&self) -> u32 {
        self.timestamp
    }

    /// Turns one 20 ms frame into a packet. Advances the sequence by 1, the timestamp by 960 and
    /// the nonce by 1 (each wraps to 0 on overflow).
    pub fn seal(&mut self, frame: &[u8]) -> Result<Vec<u8>, CryptoError> {
        let header = RtpHeader {
            sequence: self.sequence,
            timestamp: self.timestamp,
            ssrc: self.ssrc,
        }
        .to_bytes();
        let packet = self.cipher.seal(&header, frame, self.nonce)?;
        self.sequence = self.sequence.wrapping_add(1);
        self.timestamp = self.timestamp.wrapping_add(SAMPLES_PER_FRAME);
        self.nonce = self.nonce.wrapping_add(1);
        Ok(packet)
    }

    /// Advances the timestamp by the time not sent (the sequence does not advance).
    ///
    /// Keeping the timestamp in step with real time while silent lets the receiver handle the
    /// length of the gap correctly.
    pub fn skip_frames(&mut self, frames: u32) {
        self.timestamp = self
            .timestamp
            .wrapping_add(frames.wrapping_mul(SAMPLES_PER_FRAME));
    }
}

/// A received audio packet.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AudioPacket {
    /// The sender's identifier (tied to a user by the Voice Gateway's Speaking).
    pub ssrc: u32,
    /// The RTP sequence.
    pub sequence: u16,
    /// The RTP timestamp (in 48 kHz samples).
    pub timestamp: u32,
    /// The contents with the transport encryption removed and the extension and padding stripped.
    /// In E2EE calls, this is the frame still encrypted with DAVE.
    pub frame: Vec<u8>,
}

/// The contents of a received UDP packet.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum Incoming {
    /// Audio (Opus).
    Audio(AudioPacket),
    /// RTCP (sender/receiver reports). Not used.
    Rtcp,
    /// RTP that is not audio (such as video). Dropped without decrypting.
    Other {
        /// The RTP payload type.
        payload_type: u8,
    },
    /// Not RTP (such as an IP Discovery response).
    NotRtp,
}

/// A received packet could not be read.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[non_exhaustive]
pub enum PacketError {
    /// It cannot be read as an RTP header.
    #[error("malformed RTP packet")]
    Rtp(#[from] RtpError),
    /// The transport encryption cannot be removed.
    #[error("failed to decrypt RTP packet")]
    Crypto(#[from] CryptoError),
}

/// Reads a received packet. For audio, decrypts it and extracts the frame.
pub fn open(cipher: &Cipher, packet: &[u8]) -> Result<Incoming, PacketError> {
    match rtp::classify(packet) {
        None => return Ok(Incoming::NotRtp),
        Some(PacketKind::Rtcp) => return Ok(Incoming::Rtcp),
        Some(PacketKind::Rtp) => {}
    }
    let header = ReceivedHeader::parse(packet)?;
    if header.payload_type != OPUS_PAYLOAD_TYPE {
        return Ok(Incoming::Other {
            payload_type: header.payload_type,
        });
    }
    let decrypted = cipher.open(packet, header.plain_len)?;
    let frame = header.payload(&decrypted)?.to_vec();
    Ok(Incoming::Audio(AudioPacket {
        ssrc: header.ssrc,
        sequence: header.sequence,
        timestamp: header.timestamp,
        frame,
    }))
}

/// Drops duplicate packets and stale packets that arrived late, per sender (SSRC).
///
/// There is no waiting for reordering (no jitter buffer). Of packets that arrive out of order,
/// the older one is dropped.
#[derive(Debug, Default)]
pub struct SequenceFilter {
    last: HashMap<u32, u16>,
}

impl SequenceFilter {
    /// Creates a filter that remembers no one's sequence yet.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Returns `true` to accept (and remembers the last sequence), or `false` for a duplicate or
    /// stale packet.
    pub fn accept(&mut self, ssrc: u32, sequence: u16) -> bool {
        match self.last.get_mut(&ssrc) {
            None => {
                self.last.insert(ssrc, sequence);
                true
            }
            Some(last) => {
                // The sequence wraps at 16 bits, so look at the difference as signed
                let diff = sequence.wrapping_sub(*last).cast_signed();
                if !(-RESTART_GAP..=0).contains(&diff) {
                    *last = sequence;
                    true
                } else {
                    false
                }
            }
        }
    }

    /// Forgets a sender (such as when they leave the VC).
    pub fn forget(&mut self, ssrc: u32) {
        self.last.remove(&ssrc);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::crypto::{KEY_LEN, SUPPORTED_MODES};
    use crate::{EncryptionMode, SecretKey};

    fn cipher(mode: &EncryptionMode) -> Cipher {
        Cipher::new(mode, &SecretKey::new([3; KEY_LEN])).unwrap()
    }

    #[test]
    fn seals_and_advances_counters() {
        for mode in SUPPORTED_MODES {
            let mut out =
                Outgoing::starting_at(cipher(&mode), 9, u16::MAX, u32::MAX - 100, u32::MAX);
            let p1 = out.seal(b"one").unwrap();
            let p2 = out.seal(b"two").unwrap();
            let h1 = ReceivedHeader::parse(&p1).unwrap();
            let h2 = ReceivedHeader::parse(&p2).unwrap();
            assert_eq!((h1.sequence, h2.sequence), (u16::MAX, 0));
            assert_eq!(h1.timestamp, u32::MAX - 100);
            assert_eq!(h2.timestamp, (u32::MAX - 100).wrapping_add(960));
            assert_eq!(h1.ssrc, 9);
            // The nonce also wraps to 0 on overflow
            assert_eq!(&p1[p1.len() - 4..], &[0xFF; 4]);
            assert_eq!(&p2[p2.len() - 4..], &[0; 4]);
            assert_eq!(out.sequence(), 1);

            let c = cipher(&mode);
            let Incoming::Audio(a) = open(&c, &p2).unwrap() else {
                panic!("not audio");
            };
            assert_eq!(a.frame, b"two");
            assert_eq!(a.ssrc, 9);
            assert_eq!(a.sequence, 0);
        }
    }

    #[test]
    fn skip_moves_only_timestamp() {
        let mut out =
            Outgoing::starting_at(cipher(&EncryptionMode::AeadAes256GcmRtpsize), 1, 5, 0, 0);
        out.skip_frames(10);
        assert_eq!(out.sequence(), 5);
        assert_eq!(out.timestamp(), 9600);
    }

    #[test]
    fn random_start_differs() {
        let c = cipher(&EncryptionMode::AeadAes256GcmRtpsize);
        let starts: Vec<_> = (0..8)
            .map(|_| {
                let o = Outgoing::new(c.clone(), 1);
                (o.sequence(), o.timestamp())
            })
            .collect();
        assert!(starts.iter().any(|s| *s != starts[0]));
    }

    /// Builds and reads a packet in the shape Discord sends (with an extension and a CSRC).
    #[test]
    fn opens_packets_with_extension_like_discord_sends() {
        for mode in SUPPORTED_MODES {
            let c = cipher(&mode);
            let mut header = vec![0x90 | 1, 0x78, 0, 7, 0, 0, 1, 0, 0, 0, 0, 42];
            header.extend_from_slice(&[0, 0, 0, 5]); // one CSRC
            header.extend_from_slice(&[0xBE, 0xDE, 0, 2]); // extension (two-word body)
            // Extension body (ciphertext side)
            let mut body = vec![0x10, 0xAA, 0, 0, 0x21, 0xBB, 0xCC, 0];
            body.extend_from_slice(b"opus frame");
            let packet = c.seal(&header, &body, 77).unwrap();
            let Incoming::Audio(a) = open(&c, &packet).unwrap() else {
                panic!("not audio");
            };
            assert_eq!(a.frame, b"opus frame");
            assert_eq!(a.ssrc, 42);
            assert_eq!(a.sequence, 7);
            assert_eq!(a.timestamp, 256);
        }
    }

    #[test]
    fn opens_padded_packets() {
        let c = cipher(&EncryptionMode::AeadXChaCha20Poly1305Rtpsize);
        let header = [0x80 | 0x20, 0x78, 0, 1, 0, 0, 0, 0, 0, 0, 0, 1];
        let packet = c.seal(&header, b"opus\0\x02", 0).unwrap();
        let Incoming::Audio(a) = open(&c, &packet).unwrap() else {
            panic!("not audio");
        };
        assert_eq!(a.frame, b"opus");
    }

    #[test]
    fn sorts_out_non_audio() {
        let c = cipher(&EncryptionMode::AeadAes256GcmRtpsize);
        assert_eq!(
            open(&c, &[0x81, 200, 0, 6, 0, 0, 0, 1]).unwrap(),
            Incoming::Rtcp
        );
        assert_eq!(open(&c, &[0, 2, 0, 70]).unwrap(), Incoming::NotRtp);
        // Video (payload type 101) is not decrypted (no error even with the wrong key)
        let video = [0x80, 101, 0, 1, 0, 0, 0, 0, 0, 0, 0, 1, 1, 2, 3];
        assert_eq!(
            open(&c, &video).unwrap(),
            Incoming::Other { payload_type: 101 }
        );
        // Audio, but corrupted
        let audio = [0x80, 0x78, 0, 1, 0, 0, 0, 0, 0, 0, 0, 1, 1, 2, 3];
        assert!(matches!(open(&c, &audio), Err(PacketError::Crypto(_))));
        let short = [0x80, 0x78, 0, 1];
        assert!(matches!(open(&c, &short), Err(PacketError::Rtp(_))));
    }

    #[test]
    fn filter_drops_duplicates_and_late_packets() {
        let mut f = SequenceFilter::new();
        assert!(f.accept(1, 10));
        assert!(!f.accept(1, 10), "duplicate");
        assert!(f.accept(1, 12), "gap is fine");
        assert!(!f.accept(1, 11), "late");
        // Counted separately from other senders
        assert!(f.accept(2, 11));
        // Wraps at 16 bits
        assert!(f.accept(3, u16::MAX));
        assert!(f.accept(3, 0));
        assert!(!f.accept(3, u16::MAX));
        // A large step back is taken as a restart of counting
        assert!(f.accept(1, 12u16.wrapping_sub(5000)));
        f.forget(1);
        assert!(f.accept(1, 0));
    }
}
