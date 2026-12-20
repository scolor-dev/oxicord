//! Gateway でやり取りする JSON `{ op, d, s, t }`。

use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use serde_json::value::RawValue;

use crate::command::UpdatePresence;
use crate::config::Intents;

pub(crate) mod opcode {
    pub const DISPATCH: u8 = 0;
    pub const HEARTBEAT: u8 = 1;
    pub const IDENTIFY: u8 = 2;
    pub const PRESENCE_UPDATE: u8 = 3;
    pub const VOICE_STATE_UPDATE: u8 = 4;
    pub const RESUME: u8 = 6;
    pub const RECONNECT: u8 = 7;
    pub const REQUEST_GUILD_MEMBERS: u8 = 8;
    pub const INVALID_SESSION: u8 = 9;
    pub const HELLO: u8 = 10;
    pub const HEARTBEAT_ACK: u8 = 11;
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

#[derive(Debug, Deserialize)]
pub(crate) struct Hello {
    pub heartbeat_interval: u64,
}

/// READY のうち、Gateway が Resume に使う値だけ。公開用の Ready 型とは別に取り出すので、
/// Ready 型が合わなくなっても Resume はできる。
#[derive(Debug, Deserialize)]
pub(crate) struct ReadySession {
    pub session_id: String,
    pub resume_gateway_url: String,
}

#[derive(Serialize)]
pub(crate) struct Identify<'a> {
    pub token: &'a str,
    pub intents: u64,
    pub properties: Properties,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub presence: Option<&'a UpdatePresence>,
}

#[derive(Serialize)]
pub(crate) struct Properties {
    pub os: &'static str,
    pub browser: &'static str,
    pub device: &'static str,
}

impl<'a> Identify<'a> {
    pub fn new(token: &'a str, intents: Intents, presence: Option<&'a UpdatePresence>) -> Self {
        Self {
            token,
            intents: intents.0,
            properties: Properties {
                os: std::env::consts::OS,
                browser: "rikka",
                device: "rikka",
            },
            presence,
        }
    }
}

#[derive(Serialize)]
pub(crate) struct Resume<'a> {
    pub token: &'a str,
    pub session_id: &'a str,
    pub seq: u64,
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
        let text = encode(opcode::IDENTIFY, &Identify::new("t", Intents::GUILDS, None)).unwrap();
        assert!(text.starts_with(r#"{"op":2,"d":{"token":"t","intents":1,"properties":"#));
        assert!(!text.contains("presence"));
    }
}
