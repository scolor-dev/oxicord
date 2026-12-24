//! Gateway の通信の圧縮 (transport compression) の展開。
//!
//! 接続 URL に `compress=zlib-stream` か `compress=zstd-stream` を付けると、Discord は
//! すべてのペイロードを圧縮し、WebSocket の binary メッセージで送ってくる。
//!
//! - zlib-stream: 1 つの接続で 1 つの zlib の展開の状態を使い続ける。メッセージの末尾が
//!   `Z_SYNC_FLUSH` の印 (`00 00 FF FF`) になるまでためてから展開する
//!   (1 つのペイロードが複数のメッセージに分かれて届くことがある)。
//! - zstd-stream: 1 つの接続で 1 つの zstd の展開の状態を使い続ける。1 つのメッセージが
//!   ちょうど 1 つのペイロードになる。
//!
//! どちらも、接続ごとに新しい状態で始める ([`Inflater::new`] を接続ごとに呼ぶ)。
//! 展開に失敗したら、その接続の状態はもう使えないので、接続を捨てて繋ぎ直す。
//!
//! 展開して出てくるのはバイト列。それが JSON か ETF かは [`codec`](crate::codec) が決める。
//!
//! ペイロードの圧縮 (Identify の `compress: true`) には対応しない (使わないと決めている)。
//! transport compression と同時には使えず、圧縮されるのも一部のペイロードだけで、
//! ETF とも一緒に使えないので。

use std::borrow::Cow;

#[cfg(feature = "zlib-stream")]
use flate2::{Decompress, FlushDecompress, Status};

/// 1 つのペイロードの大きさの上限 (展開前にためる分と、展開後の分のそれぞれ)。
/// WebSocket の 1 メッセージの上限 (tungstenite の既定) と同じ。壊れたデータや
/// 圧縮爆弾でメモリを使い切らないため。ETF から作る JSON の大きさの上限にも使う。
#[cfg_attr(
    not(any(feature = "zlib-stream", feature = "zstd-stream", feature = "etf")),
    allow(dead_code, reason = "圧縮と ETF の feature をすべて外すと使わない")
)]
pub(crate) const MAX_PAYLOAD: usize = 64 << 20;

/// Gateway の通信の圧縮のしかた。既定は圧縮しない。
///
/// 圧縮すると受信の通信量が大きく減る (Discord から届くものだけが圧縮される。
/// こちらから送るものは圧縮しない)。そのぶん展開に CPU を使う。
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
#[non_exhaustive]
pub enum Compression {
    /// 圧縮しない。
    #[default]
    None,
    /// zlib-stream (`compress=zlib-stream`)。feature `zlib-stream` で使える。
    #[cfg(feature = "zlib-stream")]
    ZlibStream,
    /// zstd-stream (`compress=zstd-stream`)。feature `zstd-stream` で使える。
    #[cfg(feature = "zstd-stream")]
    ZstdStream,
}

impl Compression {
    /// 接続 URL の `compress` に付ける値。圧縮しないなら None。
    pub(crate) fn query(self) -> Option<&'static str> {
        match self {
            Self::None => None,
            #[cfg(feature = "zlib-stream")]
            Self::ZlibStream => Some("zlib-stream"),
            #[cfg(feature = "zstd-stream")]
            Self::ZstdStream => Some("zstd-stream"),
        }
    }
}

/// 展開に失敗した。その接続の展開の状態はもう使えない。
#[derive(Debug, thiserror::Error)]
// 圧縮の feature をすべて外すと、使わない種類が出る
#[cfg_attr(
    not(any(feature = "zlib-stream", feature = "zstd-stream")),
    allow(
        dead_code,
        reason = "圧縮の feature をすべて外すと、使わない種類が出る"
    )
)]
pub(crate) enum DecompressError {
    #[cfg(feature = "zlib-stream")]
    #[error("zlib-stream data is corrupt")]
    Zlib(#[from] flate2::DecompressError),

    #[cfg(feature = "zstd-stream")]
    #[error("zstd-stream data is corrupt")]
    Zstd(#[source] std::io::Error),

    /// zstd の展開の状態を作れなかった (データとは関係ない)。
    #[cfg(feature = "zstd-stream")]
    #[error("failed to create the zstd-stream decompressor")]
    ZstdInit(#[source] std::io::Error),

    /// 出力に空きがあるのに展開が進まない (データが足りないか壊れている)。
    #[error("decompression made no progress")]
    Stalled,

    #[error("payload exceeds {MAX_PAYLOAD} bytes")]
    TooLarge,
}

/// 1 つの接続の展開の状態。接続ごとに作り直す。
pub(crate) enum Inflater {
    None,
    #[cfg(feature = "zlib-stream")]
    Zlib(ZlibStream),
    #[cfg(feature = "zstd-stream")]
    Zstd(ZstdStream),
}

impl Inflater {
    /// 新しい接続のための、まっさらな状態を作る。
    pub fn new(compression: Compression) -> Result<Self, DecompressError> {
        Ok(match compression {
            Compression::None => Self::None,
            #[cfg(feature = "zlib-stream")]
            Compression::ZlibStream => Self::Zlib(ZlibStream::new()),
            #[cfg(feature = "zstd-stream")]
            Compression::ZstdStream => Self::Zstd(ZstdStream::new()?),
        })
    }

    /// 圧縮するか。
    pub fn is_compressed(&self) -> bool {
        !matches!(self, Self::None)
    }

    /// binary メッセージを 1 つ渡す。ペイロードがそろったら、展開したバイト列を返す。
    /// まだ途中なら None。圧縮しないなら、受け取ったものをそのまま返す。
    pub fn push<'a>(&mut self, data: &'a [u8]) -> Result<Option<Cow<'a, [u8]>>, DecompressError> {
        match self {
            Self::None => Ok(Some(Cow::Borrowed(data))),
            #[cfg(feature = "zlib-stream")]
            Self::Zlib(z) => Ok(z.push(data)?.map(Cow::Owned)),
            #[cfg(feature = "zstd-stream")]
            Self::Zstd(z) => Ok(Some(Cow::Owned(z.push(data)?))),
        }
    }
}

/// zlib-stream の展開。
#[cfg(feature = "zlib-stream")]
pub(crate) struct ZlibStream {
    inflate: Decompress,
    /// `Z_SYNC_FLUSH` の印が来るまでためておく分。
    buffer: Vec<u8>,
}

#[cfg(feature = "zlib-stream")]
impl ZlibStream {
    /// メッセージの終わりの印 (`Z_SYNC_FLUSH`)。
    const SUFFIX: [u8; 4] = [0x00, 0x00, 0xFF, 0xFF];

    fn new() -> Self {
        Self {
            // Discord のデータは zlib のヘッダーで始まる
            inflate: Decompress::new(true),
            buffer: Vec::new(),
        }
    }

    fn push(&mut self, data: &[u8]) -> Result<Option<Vec<u8>>, DecompressError> {
        if self.buffer.len() + data.len() > MAX_PAYLOAD {
            return Err(DecompressError::TooLarge);
        }
        self.buffer.extend_from_slice(data);
        if !self.buffer.ends_with(&Self::SUFFIX) {
            return Ok(None);
        }
        let input = std::mem::take(&mut self.buffer);
        self.inflate(&input).map(Some)
    }

    fn inflate(&mut self, input: &[u8]) -> Result<Vec<u8>, DecompressError> {
        let mut out = Vec::with_capacity(input.len().saturating_mul(4).max(1024));
        let mut pos = 0;
        loop {
            if out.len() == out.capacity() {
                if out.len() >= MAX_PAYLOAD {
                    return Err(DecompressError::TooLarge);
                }
                out.reserve(out.len());
            }
            let (before_in, before_out) = (self.inflate.total_in(), self.inflate.total_out());
            let status =
                self.inflate
                    .decompress_vec(&input[pos..], &mut out, FlushDecompress::Sync)?;
            // 1 回で読む量は input の長さを超えないので、usize に収まる
            let consumed = usize::try_from(self.inflate.total_in() - before_in)
                .expect("consumed bytes fit in usize");
            let produced = self.inflate.total_out() != before_out;
            pos += consumed;
            // 入力を読み切り、出力の空きも残っていれば、出せるものは出し切っている
            let drained = pos == input.len() && out.len() < out.capacity();
            if drained || status == Status::StreamEnd {
                return Ok(out);
            }
            // 空きがあるのに何も進まないなら、データが足りないか壊れている
            if consumed == 0 && !produced && out.len() < out.capacity() {
                return Err(DecompressError::Stalled);
            }
        }
    }
}

/// zstd-stream の展開。
#[cfg(feature = "zstd-stream")]
pub(crate) struct ZstdStream {
    decoder: zstd::stream::raw::Decoder<'static>,
}

#[cfg(feature = "zstd-stream")]
impl ZstdStream {
    /// 1 回の展開で使う出力の大きさ。
    const CHUNK: usize = 32 * 1024;

    fn new() -> Result<Self, DecompressError> {
        let decoder = zstd::stream::raw::Decoder::new().map_err(DecompressError::ZstdInit)?;
        Ok(Self { decoder })
    }

    /// 1 つのメッセージを展開する。メッセージはフレームを終えないので、入力を読み切り、
    /// 出力が出なくなるまで繰り返す (`ZSTD_decompressStream` は 0 を返すとは限らない)。
    fn push(&mut self, data: &[u8]) -> Result<Vec<u8>, DecompressError> {
        use zstd::stream::raw::{InBuffer, Operation, OutBuffer};

        let mut input = InBuffer::around(data);
        let mut out = Vec::with_capacity(data.len().saturating_mul(4));
        let mut chunk = vec![0; Self::CHUNK];
        loop {
            let before_in = input.pos();
            let mut output = OutBuffer::around(&mut chunk[..]);
            self.decoder
                .run(&mut input, &mut output)
                .map_err(DecompressError::Zstd)?;
            let written = output.pos();
            if out.len() + written > MAX_PAYLOAD {
                return Err(DecompressError::TooLarge);
            }
            out.extend_from_slice(&chunk[..written]);
            // 出力に空きが残れば、いま出せるものは出し切っている
            if input.pos() == data.len() && written < Self::CHUNK {
                return Ok(out);
            }
            if input.pos() == before_in && written == 0 {
                return Err(DecompressError::Stalled);
            }
        }
    }
}

#[cfg(test)]
pub(crate) mod testing {
    //! テストで Discord の役をして、ペイロードを圧縮する。

    /// zlib-stream の圧縮。1 つの接続で使い続ける。
    #[cfg(feature = "zlib-stream")]
    pub struct ZlibCompressor(flate2::Compress);

    #[cfg(feature = "zlib-stream")]
    impl ZlibCompressor {
        pub fn new() -> Self {
            Self(flate2::Compress::new(flate2::Compression::default(), true))
        }

        /// 1 つのペイロードを圧縮する。末尾は `00 00 FF FF` になる。
        pub fn compress(&mut self, payload: &[u8]) -> Vec<u8> {
            let mut out = Vec::with_capacity(payload.len() + 64);
            let mut pos = 0;
            loop {
                if out.len() == out.capacity() {
                    out.reserve(1024);
                }
                let before = self.0.total_in();
                self.0
                    .compress_vec(&payload[pos..], &mut out, flate2::FlushCompress::Sync)
                    .unwrap();
                pos += usize::try_from(self.0.total_in() - before).unwrap();
                if pos == payload.len() && out.len() < out.capacity() {
                    return out;
                }
            }
        }
    }

    /// zstd-stream の圧縮。1 つの接続で 1 つのフレームを使い続け、ペイロードごとに flush する。
    #[cfg(feature = "zstd-stream")]
    pub struct ZstdCompressor(zstd::stream::raw::Encoder<'static>);

    #[cfg(feature = "zstd-stream")]
    impl ZstdCompressor {
        pub fn new() -> Self {
            Self(zstd::stream::raw::Encoder::new(3).unwrap())
        }

        pub fn compress(&mut self, payload: &[u8]) -> Vec<u8> {
            use zstd::stream::raw::{InBuffer, Operation, OutBuffer};

            let mut out = Vec::new();
            let mut chunk = vec![0; 4096];
            let mut input = InBuffer::around(payload);
            while input.pos() < payload.len() {
                let mut output = OutBuffer::around(&mut chunk[..]);
                self.0.run(&mut input, &mut output).unwrap();
                let n = output.pos();
                out.extend_from_slice(&chunk[..n]);
            }
            loop {
                let mut output = OutBuffer::around(&mut chunk[..]);
                let remaining = self.0.flush(&mut output).unwrap();
                let n = output.pos();
                out.extend_from_slice(&chunk[..n]);
                if remaining == 0 {
                    return out;
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn query_values() {
        assert_eq!(Compression::default(), Compression::None);
        assert_eq!(Compression::None.query(), None);
        #[cfg(feature = "zlib-stream")]
        assert_eq!(Compression::ZlibStream.query(), Some("zlib-stream"));
        #[cfg(feature = "zstd-stream")]
        assert_eq!(Compression::ZstdStream.query(), Some("zstd-stream"));
    }

    #[test]
    fn passes_data_through_without_compression() {
        let mut inflater = Inflater::new(Compression::None).unwrap();
        assert!(!inflater.is_compressed());
        assert_eq!(inflater.push(b"abc").unwrap().as_deref(), Some(&b"abc"[..]));
    }

    /// 前のペイロードと同じ内容を含む、展開に前の状態が要るペイロード。
    /// 中身はそれ自体では縮みにくい (でたらめな) 文字列にする。
    #[cfg(any(feature = "zlib-stream", feature = "zstd-stream"))]
    fn payloads() -> Vec<String> {
        let mut x: u32 = 1;
        let noise: String = (0..2000)
            .map(|_| {
                x = x.wrapping_mul(1_103_515_245).wrapping_add(12_345);
                char::from(b'a' + u8::try_from((x >> 16) % 26).unwrap())
            })
            .collect();
        (0..5)
            .map(|i| {
                format!(
                    r#"{{"op":0,"t":"MESSAGE_CREATE","s":{i},"d":{{"content":"やっほ {noise}"}}}}"#
                )
            })
            .collect()
    }

    #[cfg(feature = "zlib-stream")]
    mod zlib {
        use super::super::testing::ZlibCompressor;
        use super::*;

        #[test]
        fn shares_context_across_messages() {
            let mut compressor = ZlibCompressor::new();
            let mut inflater = Inflater::new(Compression::ZlibStream).unwrap();
            let mut sizes = Vec::new();
            for payload in payloads() {
                let data = compressor.compress(payload.as_bytes());
                assert!(data.ends_with(&[0, 0, 0xFF, 0xFF]));
                sizes.push(data.len());
                assert_eq!(
                    inflater.push(&data).unwrap().as_deref(),
                    Some(payload.as_bytes())
                );
            }
            // 2 つ目からは前の内容を参照するので、ずっと小さい (状態を共有している証拠)
            assert!(sizes[1] * 4 < sizes[0], "{sizes:?}");
        }

        #[test]
        fn buffers_a_payload_split_across_messages() {
            let mut compressor = ZlibCompressor::new();
            let mut inflater = Inflater::new(Compression::ZlibStream).unwrap();
            for payload in payloads() {
                let data = compressor.compress(payload.as_bytes());
                let (rest, last) = data.split_at(data.len() - 2);
                for part in rest.chunks(rest.len().div_ceil(3)) {
                    assert_eq!(inflater.push(part).unwrap(), None);
                }
                assert_eq!(
                    inflater.push(last).unwrap().as_deref(),
                    Some(payload.as_bytes())
                );
            }
        }

        #[test]
        fn corrupt_data_is_an_error() {
            let mut compressor = ZlibCompressor::new();
            let mut inflater = Inflater::new(Compression::ZlibStream).unwrap();
            let mut data = compressor.compress(b"{\"op\":11}");
            data[0] ^= 0xFF;
            assert!(matches!(
                inflater.push(&data),
                Err(DecompressError::Zlib(_))
            ));
        }

        #[test]
        fn new_connection_needs_a_fresh_context() {
            let payloads = payloads();
            let mut first = ZlibCompressor::new();
            let mut old = Inflater::new(Compression::ZlibStream).unwrap();
            for payload in &payloads[..2] {
                old.push(&first.compress(payload.as_bytes())).unwrap();
            }

            // 新しい接続の最初のデータは zlib のヘッダーから始まる。新しい状態なら読める
            let mut second = ZlibCompressor::new();
            let data = second.compress(payloads[2].as_bytes());
            let mut fresh = Inflater::new(Compression::ZlibStream).unwrap();
            assert_eq!(
                fresh.push(&data).unwrap().as_deref(),
                Some(payloads[2].as_bytes())
            );
            // 前の接続の状態のままでは読めない
            assert!(old.push(&data).is_err());
        }

        #[test]
        fn rejects_endless_buffering() {
            let mut inflater = Inflater::new(Compression::ZlibStream).unwrap();
            let chunk = vec![0x11; 1 << 20];
            let result = (0..=64).try_for_each(|_| inflater.push(&chunk).map(drop));
            assert!(matches!(result, Err(DecompressError::TooLarge)));
        }
    }

    #[cfg(feature = "zstd-stream")]
    mod zstd {
        use super::super::testing::ZstdCompressor;
        use super::*;

        #[test]
        fn shares_context_across_messages() {
            let mut compressor = ZstdCompressor::new();
            let mut inflater = Inflater::new(Compression::ZstdStream).unwrap();
            let mut sizes = Vec::new();
            for payload in payloads() {
                let data = compressor.compress(payload.as_bytes());
                sizes.push(data.len());
                assert_eq!(
                    inflater.push(&data).unwrap().as_deref(),
                    Some(payload.as_bytes())
                );
            }
            assert!(sizes[1] * 4 < sizes[0], "{sizes:?}");
        }

        /// 展開の状態を作れなかったことを、データが壊れていたとは書かない。
        #[test]
        fn init_failure_is_not_reported_as_corrupt_data() {
            let err = DecompressError::ZstdInit(std::io::Error::other("no memory"));
            assert_eq!(
                err.to_string(),
                "failed to create the zstd-stream decompressor"
            );
        }

        #[test]
        fn decompresses_a_large_payload() {
            // 出力の 1 回分 (CHUNK) より大きいものも、1 つのメッセージで出し切る
            let mut compressor = ZstdCompressor::new();
            let mut inflater = Inflater::new(Compression::ZstdStream).unwrap();
            let payload: String = (0..20_000).map(|i| format!("{i},")).collect();
            let data = compressor.compress(payload.as_bytes());
            assert_eq!(
                inflater.push(&data).unwrap().as_deref(),
                Some(payload.as_bytes())
            );
        }

        #[test]
        fn corrupt_data_is_an_error() {
            let mut compressor = ZstdCompressor::new();
            let mut inflater = Inflater::new(Compression::ZstdStream).unwrap();
            let mut data = compressor.compress(b"{\"op\":11}");
            data[0] ^= 0xFF;
            assert!(matches!(
                inflater.push(&data),
                Err(DecompressError::Zstd(_))
            ));
        }

        #[test]
        fn new_connection_needs_a_fresh_context() {
            let payloads = payloads();
            let mut first = ZstdCompressor::new();
            let mut old = Inflater::new(Compression::ZstdStream).unwrap();
            for payload in &payloads[..2] {
                old.push(&first.compress(payload.as_bytes())).unwrap();
            }

            let mut second = ZstdCompressor::new();
            let data = second.compress(payloads[2].as_bytes());
            let mut fresh = Inflater::new(Compression::ZstdStream).unwrap();
            assert_eq!(
                fresh.push(&data).unwrap().as_deref(),
                Some(payloads[2].as_bytes())
            );
            // 前の接続の状態のままでは、フレームの途中に新しいフレームの頭が来て読めない
            assert!(old.push(&data).is_err());
        }
    }
}
