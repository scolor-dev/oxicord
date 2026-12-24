//! Gateway でやり取りする JSON `{ op, d, s, t }`。
//!
//! ETF で受け取ったものも、JSON に直してからここで読む ([`codec`](crate::codec))。

use oxicord_model::{ConnectionProperties, Identify, Intents, Token, UpdatePresence};
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use serde_json::value::RawValue;

use crate::shard::ShardId;

pub(crate) use oxicord_model::{Hello, Resume};

/// op コード。値は oxicord-model の [`Opcode`](oxicord_model::Opcode) から。
pub(crate) mod opcode {
    use oxicord_model::Opcode;

    pub const DISPATCH: u8 = Opcode::Dispatch.value();
    pub const HEARTBEAT: u8 = Opcode::Heartbeat.value();
    pub const IDENTIFY: u8 = Opcode::Identify.value();
    // コマンドの op コードは oxicord-model の GatewayCommand::OPCODE を使う (これはテスト用)
    #[cfg(test)]
    pub const VOICE_STATE_UPDATE: u8 = Opcode::VoiceStateUpdate.value();
    pub const RESUME: u8 = Opcode::Resume.value();
    pub const RECONNECT: u8 = Opcode::Reconnect.value();
    pub const INVALID_SESSION: u8 = Opcode::InvalidSession.value();
    pub const HELLO: u8 = Opcode::Hello.value();
    pub const HEARTBEAT_ACK: u8 = Opcode::HeartbeatAck.value();
}

/// 受信したペイロード。`d` は必要になるまで解析しない。
#[derive(Debug, Deserialize)]
pub(crate) struct Incoming {
    pub op: u8,
    #[serde(default)]
    pub d: Option<Box<RawValue>>,
    #[serde(default)]
    pub s: Option<u64>,
    #[serde(default)]
    pub t: Option<String>,
}

impl Incoming {
    /// `d` を型にする。
    pub fn data<T: DeserializeOwned>(&self) -> serde_json::Result<T> {
        serde_json::from_str(self.d.as_deref().map_or("null", RawValue::get))
    }
}

/// 送信するペイロード。
#[derive(Serialize)]
struct Outgoing<'a, T> {
    op: u8,
    d: &'a T,
}

pub(crate) fn encode<T: Serialize>(op: u8, d: &T) -> serde_json::Result<String> {
    serde_json::to_string(&Outgoing { op, d })
}

/// 送るペイロードを JSON の値にする (ETF にする前の形)。
#[cfg(feature = "etf")]
pub(crate) fn to_value<T: Serialize>(op: u8, d: &T) -> serde_json::Result<serde_json::Value> {
    serde_json::to_value(Outgoing { op, d })
}

/// READY のうち、Gateway が Resume に使う値だけ。公開用の Ready 型とは別に取り出すので、
/// Ready 型が合わなくなっても Resume はできる。
#[derive(Debug, Deserialize)]
pub(crate) struct ReadySession {
    pub session_id: String,
    pub resume_gateway_url: String,
}

/// Identify の中身。接続元の情報は OS と、ライブラリの名前 (oxicord)。
///
/// シャードは数が 2 以上のときだけ入れる (`[0, 1]` は付けないのと同じ)。
///
/// `compress` (ペイロードの圧縮) はいつも付けない (`None`)。ペイロードの圧縮には対応しない
/// と決めている (transport compression と ETF のどちらとも一緒に使えないため)。
pub(crate) fn identify(
    token: &Token,
    intents: Intents,
    presence: Option<&UpdatePresence>,
    shard: Option<ShardId>,
) -> Identify {
    let properties = ConnectionProperties {
        os: std::env::consts::OS.to_owned(),
        browser: "oxicord".to_owned(),
        device: "oxicord".to_owned(),
    };
    Identify {
        presence: presence.cloned(),
        shard: shard.filter(|s| s.total() > 1).map(|s| [s.id(), s.total()]),
        // ペイロードの圧縮は使わない (対応しない)
        compress: None,
        ..Identify::new(token.clone(), intents, properties)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decodes_hello() {
        let p: Incoming =
            serde_json::from_str(r#"{"op":10,"d":{"heartbeat_interval":41250},"s":null,"t":null}"#)
                .unwrap();
        assert_eq!(p.op, opcode::HELLO);
        let hello: Hello = p.data().unwrap();
        assert_eq!(hello.heartbeat_interval, 41250);
    }

    #[test]
    fn decodes_payload_without_d() {
        let p: Incoming = serde_json::from_str(r#"{"op":11}"#).unwrap();
        assert_eq!(p.op, opcode::HEARTBEAT_ACK);
        assert!(p.data::<Option<u64>>().unwrap().is_none());
    }

    #[test]
    fn encodes_heartbeat_with_null_seq() {
        assert_eq!(
            encode(opcode::HEARTBEAT, &None::<u64>).unwrap(),
            r#"{"op":1,"d":null}"#
        );
    }

    #[test]
    fn identify_omits_missing_presence() {
        let text = encode(
            opcode::IDENTIFY,
            &identify(&Token::new("t"), Intents::GUILDS, None, None),
        )
        .unwrap();
        assert!(text.starts_with(r#"{"op":2,"d":{"token":"t","intents":1,"properties":"#));
        assert!(!text.contains("presence"));
        assert!(!text.contains("shard"));
        // ペイロードの圧縮は頼まない
        assert!(!text.contains("compress"));
    }

    #[test]
    fn identify_has_shard_only_when_sharded() {
        let with = |shard| {
            encode(
                opcode::IDENTIFY,
                &identify(&Token::new("t"), Intents::GUILDS, None, Some(shard)),
            )
            .unwrap()
        };
        assert!(with(ShardId::new(1, 2).unwrap()).contains(r#""shard":[1,2]"#));
        // [0, 1] は付けないのと同じなので送らない
        assert!(!with(ShardId::new(0, 1).unwrap()).contains("shard"));
    }
}
