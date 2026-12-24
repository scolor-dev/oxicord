//! Gateway のペイロードの形 (`encoding`) と、WebSocket のメッセージとの変換。
//!
//! # 責務
//! - 受け取った binary メッセージを、展開 ([`Inflater`]) してから JSON の文字列にする
//!   ([`Decoder`])。ETF なら JSON に直す。
//! - 送るペイロードを、選んだ形の WebSocket のメッセージにする ([`message`])。
//!
//! 中ではいつも JSON の文字列で扱う。ETF で受け取っても、そのあとは JSON と同じ道
//! (`serde_json` と discord-model の型) を通るので、イベントの読み方は形によらない。
//!
//! # 動き
//! | `encoding` | 圧縮 | 届くメッセージ | 扱い |
//! |---|---|---|---|
//! | json | なし | text | そのまま JSON |
//! | json | あり | binary | 展開して UTF-8 の JSON |
//! | etf | なし | binary | ETF を JSON に直す |
//! | etf | あり | binary | 展開して ETF を JSON に直す |
//!
//! - text メッセージは、どの組み合わせでも JSON として読む。
//! - json で圧縮しないのに binary が届いたら、読まずに捨てる (接続は保つ)。
//! - 展開に失敗したら ([`DecodeError::Decompress`]) 状態が壊れているので繋ぎ直す。
//!   展開はできたが中身を読めないとき ([`DecodeError::Payload`]) は、読めない JSON と
//!   同じくそのペイロードだけを捨てる (繋ぎ直すと、Resume で同じものがまた届いて繰り返す)。
//! - 送るときは、json なら text、etf なら binary のメッセージにする。圧縮はしない
//!   (Discord は受け付けない)。

use serde::Serialize;
use tokio_tungstenite::tungstenite::Message as WsMessage;

use crate::compression::{Compression, DecompressError, Inflater};
use crate::payload;

/// Gateway のペイロードの形 (接続 URL の `encoding`)。既定は JSON。
///
/// どちらを選んでも、受け取ったイベントの読み方 ([`Dispatch`](crate::Dispatch) など) は
/// 変わらない。ETF は JSON より小さく、読むのも速いことが多い。Discord は、迷うなら
/// JSON を勧めている。
///
/// ETF で受け取ったものは、中で JSON に直してから読む。そのとき 2^53 - 1 より大きい整数
/// (snowflake の ID など) は文字列にする (JSON で受け取ったときと同じ形)。
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
#[non_exhaustive]
pub enum Encoding {
    /// JSON (`encoding=json`)。
    #[default]
    Json,
    /// Erlang の External Term Format (`encoding=etf`)。feature `etf` で使える。
    #[cfg(feature = "etf")]
    Etf,
}

impl Encoding {
    /// 接続 URL の `encoding` に付ける値。
    pub(crate) fn query(self) -> &'static str {
        match self {
            Encoding::Json => "json",
            #[cfg(feature = "etf")]
            Encoding::Etf => "etf",
        }
    }
}

/// 受け取ったものを読めなかった。
#[derive(Debug, thiserror::Error)]
pub(crate) enum DecodeError {
    /// 展開できなかった。その接続の展開の状態はもう使えないので、繋ぎ直す。
    #[error(transparent)]
    Decompress(#[from] DecompressError),
    /// 展開はできたが、中身を読めなかった。そのペイロードだけを捨てられる。
    #[error(transparent)]
    Payload(#[from] PayloadError),
}

/// 1 つのペイロードの中身を読めなかった。
#[derive(Debug, thiserror::Error)]
pub(crate) enum PayloadError {
    #[error("payload is not UTF-8")]
    Utf8(#[from] std::str::Utf8Error),

    #[cfg(feature = "etf")]
    #[error("invalid ETF payload")]
    Etf(#[from] crate::etf::EtfError),
}

/// 送るペイロードを、選んだ形にできなかった。
///
/// 受け取ったものを読めなかったとき ([`DecodeError`]、`ConnectionError::Json`) とは分ける。
#[derive(Debug, thiserror::Error)]
pub(crate) enum EncodeError {
    #[error("failed to serialize payload")]
    Json(#[from] serde_json::Error),

    #[cfg(feature = "etf")]
    #[error("failed to convert payload to ETF")]
    Etf(#[from] crate::etf::EtfError),
}

/// 1 つの接続の受け取りの状態。接続ごとに作り直す (展開の状態を持つため)。
pub(crate) struct Decoder {
    inflater: Inflater,
    encoding: Encoding,
}

impl Decoder {
    /// 新しい接続のための、まっさらな状態を作る。展開の状態を作れなければ
    /// [`DecodeError::Decompress`] (受信中の展開の失敗と同じ道で返す)。
    pub fn new(compression: Compression, encoding: Encoding) -> Result<Self, DecodeError> {
        Ok(Self {
            inflater: Inflater::new(compression)?,
            encoding,
        })
    }

    /// binary メッセージを 1 つ渡す。ペイロードがそろったら、その JSON を返す。
    /// まだ途中なら None。読まずに捨てたときも None。
    pub fn binary(&mut self, data: &[u8]) -> Result<Option<String>, DecodeError> {
        // JSON で圧縮しないなら binary は届かないはず。頼んでいないものは読まずに捨てる
        if self.encoding == Encoding::Json && !self.inflater.is_compressed() {
            tracing::warn!("unexpected binary frame (json without compression)");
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

/// 送るペイロード (`{ op, d }`) を、選んだ形の WebSocket のメッセージにする。
pub(crate) fn message<T: Serialize>(
    encoding: Encoding,
    op: u8,
    d: &T,
) -> Result<WsMessage, EncodeError> {
    match encoding {
        Encoding::Json => Ok(WsMessage::text(payload::encode(op, d)?)),
        #[cfg(feature = "etf")]
        Encoding::Etf => {
            // 送るのはこちらで作った小さなペイロードだけなので、一度 JSON の値にしてから直す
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

    /// 展開の失敗は、展開の状態を作るときも受信中も、同じ道 (`ConnectionError::Decode`) で
    /// 届く (以前は作るときだけ `ConnectionError::Decompress` という別の道だった)。
    #[cfg(feature = "zstd-stream")]
    #[test]
    fn decompress_failures_take_one_path() {
        use crate::error::ConnectionError;

        // 作るときの失敗も DecodeError で返る (型で決まる)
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
            // 次のものは読める (状態は壊れていない)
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

        /// ETF にできなかったという送りの失敗は、受け取ったものを読めなかったとき
        /// (`invalid payload`) とは別のエラーになる (以前は同じ `ConnectionError::Json` だった)。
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
