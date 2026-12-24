//! RTP のヘッダ (RFC 3550) の組み立てと読み取り。
//!
//! 送るパケットは 12 バイトの固定ヘッダだけ (CSRC・拡張なし)。受け取るパケットは
//! CSRC、ヘッダ拡張、パディングが付いていることがあるので、それを読み分ける。
//!
//! rtpsize の暗号化モードでは、平文のまま送るヘッダ (暗号化の追加認証データ) は
//! SRTP と同じく「固定ヘッダ + CSRC + (拡張があれば) 拡張の最初の 4 バイト」。
//! 拡張の中身は暗号文の側に入るので、復号したあとで飛ばす。

/// 固定ヘッダの長さ。
pub const HEADER_LEN: usize = 12;

/// RTP の版 (2) を上位 2 ビットに入れた最初のバイト (パディング・拡張・CSRC なし)。
pub const VERSION_BYTE: u8 = 0x80;

/// Discord の音声 (Opus) の payload type。
pub const OPUS_PAYLOAD_TYPE: u8 = 0x78;

/// 拡張の最初の 4 バイト (profile と長さ) の長さ。
const EXTENSION_PREAMBLE_LEN: usize = 4;

/// 送るパケットの RTP ヘッダ。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RtpHeader {
    /// パケットごとに 1 ずつ増える (16 ビットで回る)。
    pub sequence: u16,
    /// 48 kHz のサンプル数で数えた時刻。20 ms のフレームごとに 960 増える。
    pub timestamp: u32,
    /// 送り手の番号。Voice Gateway の Ready で教わる。
    pub ssrc: u32,
}

impl RtpHeader {
    /// 12 バイトの固定ヘッダにする (版 2、payload type 0x78)。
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

/// UDP で届いたパケットの種類。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum PacketKind {
    /// 音声などの RTP。
    Rtp,
    /// RTCP (送受信の報告など。payload type 72-76 = パケット種別 200-204)。読まずに捨ててよい。
    Rtcp,
}

/// パケットの種類を見分ける。RTP の版 (2) でなければ `None` (IP Discovery の応答など)。
#[must_use]
pub fn classify(packet: &[u8]) -> Option<PacketKind> {
    if packet.len() < 2 || packet[0] >> 6 != 2 {
        return None;
    }
    // RTCP のパケット種別 (200-204) は、RTP の marker ビットと payload type (7 ビット) の位置に入る
    match packet[1] & 0x7F {
        72..=76 => Some(PacketKind::Rtcp),
        _ => Some(PacketKind::Rtp),
    }
}

/// 受け取った RTP パケットのヘッダ。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ReceivedHeader {
    /// marker ビット。
    pub marker: bool,
    /// payload type (音声は [`OPUS_PAYLOAD_TYPE`])。
    pub payload_type: u8,
    /// パケットごとに 1 ずつ増える番号 (16 ビットで回る)。
    pub sequence: u16,
    /// 48 kHz のサンプル数で数えた時刻。
    pub timestamp: u32,
    /// 送り手の番号。
    pub ssrc: u32,
    /// CSRC の数。
    pub csrc_count: u8,
    /// パディングがあるか (復号したあとの最後のバイトがパディングの長さ)。
    pub padding: bool,
    /// ヘッダ拡張があれば、その profile (`0xBEDE` など) と、中身の長さ (バイト)。
    pub extension: Option<Extension>,
    /// 平文のまま送られる部分の長さ (固定ヘッダ + CSRC + 拡張の最初の 4 バイト)。
    /// rtpsize の暗号化モードでは、ここまでが追加認証データで、ここからが暗号文。
    pub plain_len: usize,
}

/// RTP のヘッダ拡張。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Extension {
    /// 拡張の種類 (`0xBEDE` は RFC 8285 の 1 バイトヘッダの形式)。
    pub profile: u16,
    /// 中身の長さ (バイト)。rtpsize では暗号文の先頭に入っている。
    pub len: usize,
}

/// RTP のパケットとして読めなかった。
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
#[non_exhaustive]
pub enum RtpError {
    /// ヘッダが入りきらない (中身はパケットの長さ)。
    #[error("packet is too short ({0} bytes)")]
    TooShort(usize),
    /// RTP の版が 2 でない。
    #[error("not an RTP version 2 packet")]
    BadVersion,
    /// ヘッダ拡張の中身が、復号した中身に入りきらない。
    #[error("header extension does not fit in the payload")]
    BadExtension,
    /// パディングの長さがおかしい (0 か、中身より長い)。
    #[error("padding is longer than the payload")]
    BadPadding,
}

impl ReceivedHeader {
    /// パケットの先頭からヘッダを読む。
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

    /// 復号した中身から、拡張の中身とパディングを取り除いた本体 (Opus のフレーム) を返す。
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
        // CSRC 2 個 + 拡張 (0xBEDE, 中身 1 ワード)
        let mut p = vec![0x80 | 0x10 | 2, 0x80 | 0x78, 0, 9, 0, 0, 0, 1, 0, 0, 0, 7];
        p.extend_from_slice(&[0xAA; 8]); // CSRC
        p.extend_from_slice(&[0xBE, 0xDE, 0, 1]); // 拡張の最初の 4 バイト
        p.extend_from_slice(&[0x11; 4]); // (暗号文の側) 拡張の中身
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
        // 復号したあとの中身 = 拡張の中身 + Opus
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
        // CSRC が 15 個あるはずなのに足りない
        assert!(matches!(
            ReceivedHeader::parse(&[0x8F, 0x78, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]),
            Err(RtpError::TooShort(12))
        ));
        // 拡張があるはずなのに最初の 4 バイトがない
        assert!(matches!(
            ReceivedHeader::parse(&[0x90, 0x78, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0xBE]),
            Err(RtpError::TooShort(13))
        ));
        // 拡張の中身が復号した中身より長い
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
        // IP Discovery の応答 (先頭が 0x00 0x02)
        assert_eq!(classify(&[0x00, 0x02, 0, 70]), None);
        assert_eq!(classify(&[0x80]), None);
    }
}
