//! Decompression of Gateway transport compression.
//!
//! When `compress=zlib-stream` or `compress=zstd-stream` is added to the connection URL, Discord
//! compresses every payload and sends it in WebSocket binary messages.
//!
//! - zlib-stream: one zlib decompression state is kept for the whole connection. Data is buffered until a message
//!   ends with the `Z_SYNC_FLUSH` marker (`00 00 FF FF`) and then decompressed
//!   (one payload may arrive split across multiple messages).
//! - zstd-stream: one zstd decompression state is kept for the whole connection. One message is
//!   exactly one payload.
//!
//! Both start with a fresh state per connection ([`Inflater::new`] is called per connection).
//! If decompression fails, the connection's state is no longer usable, so the connection is discarded and reestablished.
//!
//! Decompression yields bytes. Whether they are JSON or ETF is decided by [`codec`](crate::codec).
//!
//! Payload compression (`compress: true` in Identify) is not supported (a deliberate decision),
//! because it cannot be used together with transport compression, only compresses some payloads,
//! and does not work with ETF.

use std::borrow::Cow;

#[cfg(feature = "zlib-stream")]
use flate2::{Decompress, FlushDecompress, Status};

/// The size limit of a single payload (both the amount buffered before decompression and the decompressed amount).
/// The same as the limit of a single WebSocket message (tungstenite's default). This keeps broken data and
/// compression bombs from exhausting memory. Also used as the size limit of JSON built from ETF.
pub(crate) const MAX_PAYLOAD: usize = 64 << 20;

/// How the Gateway transport is compressed. The default is no compression.
///
/// Compression greatly reduces incoming traffic (only what Discord sends is compressed;
/// what we send is not). Decompression costs CPU in return.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
#[non_exhaustive]
pub enum Compression {
    /// No compression.
    #[default]
    None,
    /// zlib-stream (`compress=zlib-stream`). Available with the `zlib-stream` feature.
    #[cfg(feature = "zlib-stream")]
    ZlibStream,
    /// zstd-stream (`compress=zstd-stream`). Available with the `zstd-stream` feature.
    #[cfg(feature = "zstd-stream")]
    ZstdStream,
}

impl Compression {
    /// Returns the value for `compress` in the connection URL, or `None` without compression.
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

/// Decompression failed. The connection's decompression state is no longer usable.
#[derive(Debug, thiserror::Error)]
#[cfg_attr(
    not(any(feature = "zlib-stream", feature = "zstd-stream")),
    expect(
        dead_code,
        reason = "some variants are unused when every compression feature is off"
    )
)]
pub(crate) enum DecompressError {
    #[cfg(feature = "zlib-stream")]
    #[error("zlib-stream data is corrupt")]
    Zlib(#[from] flate2::DecompressError),

    #[cfg(feature = "zstd-stream")]
    #[error("zstd-stream data is corrupt")]
    Zstd(#[source] std::io::Error),

    /// The zstd decompression state could not be created (unrelated to the data).
    #[cfg(feature = "zstd-stream")]
    #[error("failed to create the zstd-stream decompressor")]
    ZstdInit(#[source] std::io::Error),

    /// Decompression made no progress despite free output space (the data is incomplete or broken).
    #[error("decompression made no progress")]
    Stalled,

    #[error("payload exceeds {MAX_PAYLOAD} bytes")]
    TooLarge,
}

/// The decompression state of a single connection. Recreated per connection.
pub(crate) enum Inflater {
    None,
    #[cfg(feature = "zlib-stream")]
    Zlib(ZlibStream),
    #[cfg(feature = "zstd-stream")]
    Zstd(ZstdStream),
}

impl Inflater {
    /// Creates a fresh state for a new connection.
    pub fn new(compression: Compression) -> Result<Self, DecompressError> {
        Ok(match compression {
            Compression::None => Self::None,
            #[cfg(feature = "zlib-stream")]
            Compression::ZlibStream => Self::Zlib(ZlibStream::new()),
            #[cfg(feature = "zstd-stream")]
            Compression::ZstdStream => Self::Zstd(ZstdStream::new()?),
        })
    }

    /// Returns whether compression is used.
    pub fn is_compressed(&self) -> bool {
        !matches!(self, Self::None)
    }

    /// Feeds one binary message. Once a payload is complete, returns the decompressed bytes.
    /// Returns `None` while still incomplete. Without compression, returns the input as is.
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

/// zlib-stream decompression.
#[cfg(feature = "zlib-stream")]
pub(crate) struct ZlibStream {
    inflate: Decompress,
    /// Data buffered until the `Z_SYNC_FLUSH` marker arrives.
    buffer: Vec<u8>,
}

#[cfg(feature = "zlib-stream")]
impl ZlibStream {
    /// The end-of-message marker (`Z_SYNC_FLUSH`).
    const SUFFIX: [u8; 4] = [0x00, 0x00, 0xFF, 0xFF];

    fn new() -> Self {
        Self {
            // Discord's data starts with a zlib header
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
            // A single read never exceeds the input length, so it fits in a usize
            let consumed = usize::try_from(self.inflate.total_in() - before_in)
                .expect("consumed bytes fit in usize");
            let produced = self.inflate.total_out() != before_out;
            pos += consumed;
            // If the input is fully read and output space remains, everything available has been produced
            let drained = pos == input.len() && out.len() < out.capacity();
            if drained || status == Status::StreamEnd {
                return Ok(out);
            }
            // No progress despite free space means the data is incomplete or broken
            if consumed == 0 && !produced && out.len() < out.capacity() {
                return Err(DecompressError::Stalled);
            }
        }
    }
}

/// zstd-stream decompression.
#[cfg(feature = "zstd-stream")]
pub(crate) struct ZstdStream {
    decoder: zstd::stream::raw::Decoder<'static>,
}

#[cfg(feature = "zstd-stream")]
impl ZstdStream {
    /// The output size used per decompression step.
    const CHUNK: usize = 32 * 1024;

    fn new() -> Result<Self, DecompressError> {
        let decoder = zstd::stream::raw::Decoder::new().map_err(DecompressError::ZstdInit)?;
        Ok(Self { decoder })
    }

    /// Decompresses one message. Messages do not end the frame, so this repeats until the input is fully read
    /// and no more output comes (`ZSTD_decompressStream` does not necessarily return 0).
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
            // If output space remains, everything available now has been produced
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
    //! Plays Discord's role in tests and compresses payloads.

    /// zlib-stream compression. Kept for the whole connection.
    #[cfg(feature = "zlib-stream")]
    pub struct ZlibCompressor(flate2::Compress);

    #[cfg(feature = "zlib-stream")]
    impl ZlibCompressor {
        pub fn new() -> Self {
            Self(flate2::Compress::new(flate2::Compression::default(), true))
        }

        /// Compresses one payload. It ends with `00 00 FF FF`.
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

    /// zstd-stream compression. Keeps one frame for the whole connection and flushes per payload.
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

    /// Payloads containing the same content as the previous one, which need the previous state to decompress.
    /// The content is a string that barely compresses on its own (random).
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
            // From the second one on, they refer to earlier content, so they are much smaller (proof the state is shared)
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

            // The first data of a new connection starts with a zlib header. A fresh state can read it
            let mut second = ZlibCompressor::new();
            let data = second.compress(payloads[2].as_bytes());
            let mut fresh = Inflater::new(Compression::ZlibStream).unwrap();
            assert_eq!(
                fresh.push(&data).unwrap().as_deref(),
                Some(payloads[2].as_bytes())
            );
            // It cannot be read with the previous connection's state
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

        /// Failing to create the decompression state is not reported as broken data.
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
            // Even something larger than one output step (CHUNK) is fully produced from one message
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
            // With the previous connection's state, a new frame header arrives mid-frame and cannot be read
            assert!(old.push(&data).is_err());
        }
    }
}
