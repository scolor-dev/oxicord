//! 音声のフレーム (Opus) と、UDP で送受信する暗号化された RTP パケットの間の変換。
//!
//! ここで扱う「フレーム」は、通信の暗号化の内側の中身。E2EE (DAVE) の通話では、
//! Opus のフレームを DAVE で暗号化したものがフレームになる (DAVE はこの外側の層で挟む)。

use std::collections::HashMap;
use std::hash::{BuildHasher, RandomState};

use crate::crypto::{Cipher, CryptoError};
use crate::pacing::SAMPLES_PER_FRAME;
use crate::rtp::{self, OPUS_PAYLOAD_TYPE, PacketKind, ReceivedHeader, RtpError, RtpHeader};

/// UDP で受け取るパケットの最大の大きさ (受け取るバッファの長さ)。
pub(crate) const MAX_UDP_PACKET: usize = 2048;

/// sequence がこれより大きく戻ったら、送り手が数え直した (送り直しではない) とみなして受け入れる。
const RESTART_GAP: i16 = 1000;

/// 送る側の状態 (sequence・timestamp・nonce)。フレームを 1 つ送るたびに進める。
#[derive(Debug)]
pub struct Outgoing {
    cipher: Cipher,
    ssrc: u32,
    sequence: u16,
    timestamp: u32,
    nonce: u32,
}

impl Outgoing {
    /// sequence と timestamp は (RTP の決まりどおり) でたらめな値から始める。nonce は 0 から。
    #[must_use]
    pub fn new(cipher: Cipher, ssrc: u32) -> Self {
        let random = RandomState::new().hash_one(ssrc);
        // でたらめな 64 ビットの値から 16 ビットと 32 ビットを切り出す (切り捨ては意図どおり)
        Self::starting_at(cipher, ssrc, (random >> 32) as u16, random as u32, 0)
    }

    /// 始めの値を決めて作る (テスト用)。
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

    /// 自分の音声の SSRC。
    #[must_use]
    pub fn ssrc(&self) -> u32 {
        self.ssrc
    }

    /// 次に送るパケットの sequence。
    #[must_use]
    pub fn sequence(&self) -> u16 {
        self.sequence
    }

    /// 次に送るパケットの timestamp。
    #[must_use]
    pub fn timestamp(&self) -> u32 {
        self.timestamp
    }

    /// 20 ms のフレームを 1 つパケットにする。sequence を 1、timestamp を 960、nonce を 1 進める
    /// (どれも桁があふれたら 0 に戻る)。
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

    /// 送らなかった時間の分だけ timestamp を進める (sequence は進めない)。
    ///
    /// 黙っていた間も timestamp は実際の時間に合わせて進めておくと、受け取る側が
    /// 間の長さを正しく扱える。
    pub fn skip_frames(&mut self, frames: u32) {
        self.timestamp = self
            .timestamp
            .wrapping_add(frames.wrapping_mul(SAMPLES_PER_FRAME));
    }
}

/// 受け取った音声のパケット。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AudioPacket {
    /// 送り手の番号 (Voice Gateway の Speaking でユーザーと結び付ける)。
    pub ssrc: u32,
    /// RTP の sequence。
    pub sequence: u16,
    /// RTP の timestamp (48 kHz のサンプル数)。
    pub timestamp: u32,
    /// 通信の暗号化をはずし、拡張とパディングを取り除いた中身。
    /// E2EE の通話では DAVE で暗号化されたままのフレーム。
    pub frame: Vec<u8>,
}

/// 受け取った UDP のパケットの中身。
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum Incoming {
    /// 音声 (Opus)。
    Audio(AudioPacket),
    /// RTCP (送受信の報告)。使わない。
    Rtcp,
    /// 音声でない RTP (映像など)。復号せずに捨てる。
    Other {
        /// RTP の payload type。
        payload_type: u8,
    },
    /// RTP でない (IP Discovery の応答など)。
    NotRtp,
}

/// 受け取ったパケットを読めなかった。
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[non_exhaustive]
pub enum PacketError {
    /// RTP のヘッダとして読めない。
    #[error("malformed RTP packet")]
    Rtp(#[from] RtpError),
    /// 通信の暗号化をはずせない。
    #[error("failed to decrypt RTP packet")]
    Crypto(#[from] CryptoError),
}

/// 受け取ったパケットを読む。音声なら復号してフレームを取り出す。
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

/// 送り手 (SSRC) ごとに、重複したパケットと遅れて届いた古いパケットを捨てる。
///
/// 並べ替えのための待ち (ジッターバッファ) はしない。順番が入れ替わって届いた古い方は捨てる。
#[derive(Debug, Default)]
pub struct SequenceFilter {
    last: HashMap<u32, u16>,
}

impl SequenceFilter {
    /// まだ誰の sequence も覚えていないものを作る。
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// 受け入れるなら `true` (最後の sequence を覚える)。重複・古いパケットなら `false`。
    pub fn accept(&mut self, ssrc: u32, sequence: u16) -> bool {
        match self.last.get_mut(&ssrc) {
            None => {
                self.last.insert(ssrc, sequence);
                true
            }
            Some(last) => {
                // 16 ビットで回るので、差を符号付きで見る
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

    /// 送り手を忘れる (VC から抜けたときなど)。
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
            // nonce もあふれたら 0 に戻る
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

    /// Discord から届く形のパケット (拡張あり・CSRC あり) を組み立てて読む。
    #[test]
    fn opens_packets_with_extension_like_discord_sends() {
        for mode in SUPPORTED_MODES {
            let c = cipher(&mode);
            let mut header = vec![0x90 | 1, 0x78, 0, 7, 0, 0, 1, 0, 0, 0, 0, 42];
            header.extend_from_slice(&[0, 0, 0, 5]); // CSRC 1 個
            header.extend_from_slice(&[0xBE, 0xDE, 0, 2]); // 拡張 (中身 2 ワード)
            let mut body = vec![0x10, 0xAA, 0, 0, 0x21, 0xBB, 0xCC, 0]; // 拡張の中身 (暗号文の側)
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
        // 映像 (payload type 101) は復号しない (鍵が違っていてもエラーにならない)
        let video = [0x80, 101, 0, 1, 0, 0, 0, 0, 0, 0, 0, 1, 1, 2, 3];
        assert_eq!(
            open(&c, &video).unwrap(),
            Incoming::Other { payload_type: 101 }
        );
        // 音声なのに壊れている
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
        // ほかの送り手とは別に数える
        assert!(f.accept(2, 11));
        // 16 ビットで回る
        assert!(f.accept(3, u16::MAX));
        assert!(f.accept(3, 0));
        assert!(!f.accept(3, u16::MAX));
        // 大きく戻ったら数え直しとみなす
        assert!(f.accept(1, 12u16.wrapping_sub(5000)));
        f.forget(1);
        assert!(f.accept(1, 0));
    }
}
