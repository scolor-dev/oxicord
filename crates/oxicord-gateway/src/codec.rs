//! The Gateway payload format (`encoding`) and conversion to and from WebSocket messages.
//!
//! # Responsibilities
//! - Decompresses ([`Inflater`]) received binary messages and turns them into JSON strings
//!   ([`Decoder`]). ETF is converted to JSON.
//! - Turns outgoing payloads into WebSocket messages of the chosen format ([`message`]).
//!
//! Internally everything is handled as JSON strings. Even when received as ETF, payloads then take the same path as JSON
//! (`serde_json` and the oxicord-model types), so how events are read does not depend on the format.
//!
//! # Behavior
//! | `encoding` | Compression | Message received | Handling |
//! |---|---|---|---|
//! | json | none | text | JSON as is |
//! | json | yes | binary | decompressed into UTF-8 JSON |
//! | etf | none | binary | ETF converted to JSON |
//! | etf | yes | binary | decompressed, then ETF converted to JSON |
//!
//! - Text messages are read as JSON in every combination.
//! - If a binary message arrives with json and no compression, it is dropped unread (the connection is kept).
//! - If decompression fails ([`DecodeError::Decompress`]), the state is broken, so the connection is reestablished.
//!   If decompression succeeds but the contents cannot be read ([`DecodeError::Payload`]), only that payload is
//!   dropped, like unreadable JSON (reconnecting would make Resume deliver the same thing again, repeating forever).
//! - When sending, json produces text messages and etf produces binary messages. Nothing is compressed
//!   (Discord does not accept it).

use serde::Serialize;
use tokio_tungstenite::tungstenite::Message as WsMessage;

use crate::compression::{Compression, DecompressError, Inflater};
use crate::payload;

/// The Gateway payload format (`encoding` in the connection URL). The default is JSON.
///
/// Either way, how received events are read ([`Dispatch`](crate::Dispatch), etc.) does not
/// change. ETF is often smaller than JSON and faster to read. Discord recommends JSON
/// if in doubt.
///
/// Payloads received as ETF are converted to JSON internally before reading. Integers larger than 2^53 - 1
/// (snowflake IDs, etc.) become strings (the same shape as when received as JSON).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
#[non_exhaustive]
pub enum Encoding {
    /// JSON (`encoding=json`).
    #[default]
    Json,
    /// Erlang's External Term Format (`encoding=etf`). Available with the `etf` feature.
    #[cfg(feature = "etf")]
    Etf,
}

impl Encoding {
    /// Returns the value for `encoding` in the connection URL.
    pub(crate) fn query(self) -> &'static str {
        match self {
            Self::Json => "json",
            #[cfg(feature = "etf")]
            Self::Etf => "etf",
        }
    }
}

/// What was received could not be read.
#[derive(Debug, thiserror::Error)]
pub(crate) enum DecodeError {
    /// Decompression failed. The connection's decompression state is no longer usable, so reconnect.
    #[error(transparent)]
    Decompress(#[from] DecompressError),
    /// Decompression succeeded, but the contents could not be read. Only that payload can be dropped.
    #[error(transparent)]
    Payload(#[from] PayloadError),
}

/// The contents of a single payload could not be read.
#[derive(Debug, thiserror::Error)]
pub(crate) enum PayloadError {
    #[error("payload is not UTF-8")]
    Utf8(#[from] std::str::Utf8Error),

    #[cfg(feature = "etf")]
    #[error("invalid ETF payload")]
    Etf(#[from] crate::etf::EtfError),
}

/// An outgoing payload could not be encoded in the chosen format.
///
/// Kept separate from failing to read what was received ([`DecodeError`], `ConnectionError::Json`).
#[derive(Debug, thiserror::Error)]
pub(crate) enum EncodeError {
    #[error("failed to serialize payload")]
    Json(#[from] serde_json::Error),

    #[cfg(feature = "etf")]
    #[error("failed to convert payload to ETF")]
    Etf(#[from] crate::etf::EtfError),
}

/// The receive state of a single connection. Recreated per connection (it holds the decompression state).
pub(crate) struct Decoder {
    inflater: Inflater,
    encoding: Encoding,
}

impl Decoder {
    /// Creates a fresh state for a new connection. If the decompression state cannot be created, returns
    /// [`DecodeError::Decompress`] (through the same path as a decompression failure while receiving).
    pub fn new(compression: Compression, encoding: Encoding) -> Result<Self, DecodeError> {
        Ok(Self {
            inflater: Inflater::new(compression)?,
            encoding,
        })
    }

    /// Feeds one binary message. Once a payload is complete, returns its JSON.
    /// Returns `None` while still incomplete, and also when the message was dropped unread.
    pub fn binary(&mut self, data: &[u8]) -> Result<Option<String>, DecodeError> {
        // With JSON and no compression, binary messages should not arrive. Unrequested ones are dropped unread
        if self.encoding == Encoding::Json && !self.inflater.is_compressed() {
            tracing::warn!("unexpected binary frame (JSON without compression)");
            return Ok(None);
        }
        let Some(bytes) = self.inflater.push(data)? else {
            return Ok(None);
        };
        let text = match self.encoding {
            Encoding::Json => std::str::from_utf8(&bytes)
                .map_err(PayloadError::from)?
                .to_owned(),
            #[cfg(feature = "etf")]
            Encoding::Etf => crate::etf::to_json(&bytes).map_err(PayloadError::from)?,
        };
        Ok(Some(text))
    }
}

/// Turns an outgoing payload (`{ op, d }`) into a WebSocket message of the chosen format.
pub(crate) fn message<T: Serialize>(
    encoding: Encoding,
    op: u8,
    d: &T,
) -> Result<WsMessage, EncodeError> {
    match encoding {
        Encoding::Json => Ok(WsMessage::text(payload::encode(op, d)?)),
        #[cfg(feature = "etf")]
        Encoding::Etf => {
            // Only small payloads we build ourselves are sent, so convert them to a JSON value first and then to ETF
            let value = payload::to_value(op, d)?;
            let data = crate::etf::from_json(&value)?;
            Ok(WsMessage::binary(data))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn query_values() {
        assert_eq!(Encoding::default(), Encoding::Json);
        assert_eq!(Encoding::Json.query(), "json");
        #[cfg(feature = "etf")]
        assert_eq!(Encoding::Etf.query(), "etf");
    }

    #[test]
    fn json_ignores_binary_without_compression() {
        let mut decoder = Decoder::new(Compression::None, Encoding::Json).unwrap();
        assert_eq!(decoder.binary(b"{\"op\":11}").unwrap(), None);
    }

    #[test]
    fn json_is_sent_as_text() {
        let m = message(Encoding::Json, 1, &None::<u64>).unwrap();
        assert_eq!(m, WsMessage::text(r#"{"op":1,"d":null}"#));
    }

    /// Decompression failures arrive through the same path (`ConnectionError::Decode`) both when creating the
    /// decompression state and while receiving (previously, creation alone took a separate path, `ConnectionError::Decompress`).
    #[cfg(feature = "zstd-stream")]
    #[test]
    fn decompress_failures_take_one_path() {
        use crate::error::ConnectionError;

        // Failures on creation are also returned as DecodeError (enforced by the type)
        let new: fn(Compression, Encoding) -> Result<Decoder, DecodeError> = Decoder::new;
        let mut decoder = new(Compression::ZstdStream, Encoding::Json).unwrap();
        let err = ConnectionError::from(decoder.binary(&[0xFF; 16]).unwrap_err());
        assert!(matches!(
            err,
            ConnectionError::Decode(DecodeError::Decompress(_))
        ));
    }

    #[cfg(feature = "etf")]
    mod etf {
        use serde_json::{Value, json};

        use super::*;
        use crate::error::ConnectionError;
        use crate::etf::testing::discord_etf;

        #[test]
        fn decodes_etf_without_compression() {
            let mut decoder = Decoder::new(Compression::None, Encoding::Etf).unwrap();
            let payload = json!({"op": 10, "d": {"heartbeat_interval": 41250}});
            let text = decoder.binary(&discord_etf(&payload)).unwrap().unwrap();
            assert_eq!(serde_json::from_str::<Value>(&text).unwrap(), payload);
        }

        #[test]
        fn unreadable_etf_is_a_payload_error() {
            let mut decoder = Decoder::new(Compression::None, Encoding::Etf).unwrap();
            assert!(matches!(
                decoder.binary(&[131, 255]),
                Err(DecodeError::Payload(_))
            ));
            // The next one can be read (the state is not broken)
            assert!(decoder.binary(&discord_etf(&json!({"op": 11}))).is_ok());
        }

        #[cfg(feature = "zlib-stream")]
        #[test]
        fn decodes_compressed_etf() {
            use crate::compression::testing::ZlibCompressor;

            let mut compressor = ZlibCompressor::new();
            let mut decoder = Decoder::new(Compression::ZlibStream, Encoding::Etf).unwrap();
            for seq in 1..4 {
                let payload =
                    json!({"op": 0, "t": "X", "s": seq, "d": {"id": "1100000000000000001"}});
                let data = compressor.compress(&discord_etf(&payload));
                let text = decoder.binary(&data).unwrap().unwrap();
                assert_eq!(serde_json::from_str::<Value>(&text).unwrap(), payload);
            }
        }

        #[cfg(feature = "zstd-stream")]
        #[test]
        fn corrupt_compressed_etf_is_a_decompress_error() {
            let mut decoder = Decoder::new(Compression::ZstdStream, Encoding::Etf).unwrap();
            assert!(matches!(
                decoder.binary(&[0xFF; 16]),
                Err(DecodeError::Decompress(_))
            ));
        }

        /// A send failure from being unable to encode as ETF is a different error from being unable to read
        /// what was received (`invalid payload`) (previously both were `ConnectionError::Json`).
        #[test]
        fn etf_encode_failure_is_not_reported_as_invalid_payload() {
            let mut deep = Value::Null;
            for _ in 0..crate::etf::MAX_DEPTH {
                deep = Value::Array(vec![deep]);
            }
            let err = message(Encoding::Etf, 1, &deep).unwrap_err();
            assert!(matches!(err, EncodeError::Etf(_)));
            let err = ConnectionError::from(err);
            assert!(matches!(err, ConnectionError::Encode(_)));
            assert_eq!(err.to_string(), "failed to encode payload");
        }

        #[test]
        fn etf_is_sent_as_binary() {
            let m = message(Encoding::Etf, 1, &None::<u64>).unwrap();
            let WsMessage::Binary(data) = m else {
                panic!("not binary: {m:?}")
            };
            let back: Value = serde_json::from_str(&crate::etf::to_json(&data).unwrap()).unwrap();
            assert_eq!(back, json!({"op": 1, "d": null}));
        }
    }
}
