//! The JSON `{ op, d, s, t }` exchanged over the Gateway.
//!
//! Payloads received as ETF are also converted to JSON before being read here ([`codec`](crate::codec)).

use oxicord_model::{ConnectionProperties, Identify, Intents, Token, UpdatePresence};
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use serde_json::value::RawValue;

use crate::shard::ShardId;

pub(crate) use oxicord_model::{Hello, Resume};

/// Opcodes. The values come from oxicord-model's [`Opcode`](oxicord_model::Opcode).
pub(crate) mod opcode {
    use oxicord_model::Opcode;

    pub const DISPATCH: u8 = Opcode::Dispatch.value();
    pub const HEARTBEAT: u8 = Opcode::Heartbeat.value();
    pub const IDENTIFY: u8 = Opcode::Identify.value();
    // Command opcodes use oxicord-model's GatewayCommand::OPCODE (this one is for tests)
    #[cfg(test)]
    pub const VOICE_STATE_UPDATE: u8 = Opcode::VoiceStateUpdate.value();
    pub const RESUME: u8 = Opcode::Resume.value();
    pub const RECONNECT: u8 = Opcode::Reconnect.value();
    pub const INVALID_SESSION: u8 = Opcode::InvalidSession.value();
    pub const HELLO: u8 = Opcode::Hello.value();
    pub const HEARTBEAT_ACK: u8 = Opcode::HeartbeatAck.value();
}

/// A received payload. `d` is not parsed until needed.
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
    /// Deserializes `d` into a type.
    pub fn data<T: DeserializeOwned>(&self) -> serde_json::Result<T> {
        serde_json::from_str(self.d.as_deref().map_or("null", RawValue::get))
    }
}

/// A payload to send.
#[derive(Serialize)]
struct Outgoing<'a, T> {
    op: u8,
    d: &'a T,
}

pub(crate) fn encode<T: Serialize>(op: u8, d: &T) -> serde_json::Result<String> {
    serde_json::to_string(&Outgoing { op, d })
}

/// Converts an outgoing payload into a JSON value (the form before converting to ETF).
#[cfg(feature = "etf")]
pub(crate) fn to_value<T: Serialize>(op: u8, d: &T) -> serde_json::Result<serde_json::Value> {
    serde_json::to_value(Outgoing { op, d })
}

/// Only the values from READY that the Gateway uses for Resume. Extracted separately from the public Ready type,
/// so Resume still works even if the Ready type stops matching.
#[derive(Debug, Deserialize)]
pub(crate) struct ReadySession {
    pub session_id: String,
    pub resume_gateway_url: String,
}

/// The Identify contents. The connection properties are the OS and the library name (oxicord).
///
/// The shard is included only when the count is 2 or more (`[0, 1]` is the same as omitting it).
///
/// `compress` (payload compression) is never set (`None`). Payload compression is deliberately not
/// supported (it works with neither transport compression nor ETF).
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
        // Payload compression is not used (not supported)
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
        // Payload compression is not requested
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
        // [0, 1] is the same as omitting it, so it is not sent
        assert!(!with(ShardId::new(0, 1).unwrap()).contains("shard"));
    }
}
