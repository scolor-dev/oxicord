//! Types for the JSON payloads (`d`) exchanged over the Voice Gateway.
//!
//! What is sent (implementing [`VoiceCommand`]) also implements `Deserialize`, so received JSON (tests and
//! recordings) can be read. What is received also implements `Serialize`, so a fake server for tests can send it.

use std::collections::BTreeMap;
use std::fmt;

use serde::de::{self, Deserializer};
use serde::ser::{SerializeMap, Serializer};
use serde::{Deserialize, Serialize};

use crate::{
    EncryptionMode, GuildId, SpeakingFlags, UserId, VoiceOpcode, VoiceSessionId, VoiceToken,
};

/// The type of `d` for what is sent to the Voice Gateway. Holds the opcode used when sending.
pub trait VoiceCommand: Serialize {
    /// The opcode used when sending.
    const OPCODE: VoiceOpcode;
}

/// op 0: starts a connection.
///
/// `server_id` / `session_id` / `token` come from the main Gateway's `VOICE_STATE_UPDATE`
/// (`session_id`) and `VOICE_SERVER_UPDATE` (`token`, `guild_id`).
/// `session_id` and `token` do not appear in Debug ([`VoiceSessionId`], [`VoiceToken`]).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct VoiceIdentify {
    /// The server (guild) ID.
    pub server_id: GuildId,
    /// The bot's own ID.
    pub user_id: UserId,
    pub session_id: VoiceSessionId,
    pub token: VoiceToken,
    /// The latest supported DAVE protocol version. Omitted or 0 means not supported.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_dave_protocol_version: Option<u16>,
}

impl VoiceCommand for VoiceIdentify {
    const OPCODE: VoiceOpcode = VoiceOpcode::Identify;
}

/// op 1: tells the UDP address and the encryption mode. Sent only once per session
/// (not resent after Resume either; sending it twice gets the connection closed with 4006).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SelectProtocol {
    /// The protocol (`udp`).
    pub protocol: String,
    pub data: SelectProtocolData,
}

impl SelectProtocol {
    /// Over UDP, tells the bot's externally visible IP and port found by IP Discovery.
    #[must_use]
    pub fn udp(address: impl Into<String>, port: u16, mode: EncryptionMode) -> Self {
        Self {
            protocol: "udp".to_owned(),
            data: SelectProtocolData {
                address: address.into(),
                port,
                mode,
            },
        }
    }
}

impl VoiceCommand for SelectProtocol {
    const OPCODE: VoiceOpcode = VoiceOpcode::SelectProtocol;
}

/// The `data` of Select Protocol.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SelectProtocolData {
    /// The bot's externally visible IP address.
    pub address: String,
    /// The bot's externally visible UDP port.
    pub port: u16,
    /// The encryption mode to use (one of Ready's `modes`).
    pub mode: EncryptionMode,
}

/// The payload of op 2 Ready. Arrives when Identify succeeds.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct VoiceReady {
    /// The SSRC of the bot's own audio (the RTP source identifier).
    pub ssrc: u32,
    /// The IP address of the UDP endpoint.
    pub ip: String,
    /// The port of the UDP endpoint.
    pub port: u16,
    /// The available encryption modes.
    pub modes: Vec<EncryptionMode>,
}

/// op 3: a heartbeat (the version 8 form).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct VoiceHeartbeat {
    /// A value for verification (normally the current time in milliseconds). Heartbeat ACK carries the same value.
    pub t: u64,
    /// The last received sequence number (`seq`). `None` if nothing has been received yet
    /// (-1 is also read as `None`).
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::serde_helpers::seq_ack"
    )]
    pub seq_ack: Option<u16>,
}

impl VoiceCommand for VoiceHeartbeat {
    const OPCODE: VoiceOpcode = VoiceOpcode::Heartbeat;
}

/// The payload of op 6 Heartbeat ACK (the version 8 form).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct VoiceHeartbeatAck {
    /// The `t` of the heartbeat that was sent.
    pub t: u64,
}

/// The payload of op 8 Hello. Arrives right after connecting.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct VoiceHello {
    /// The interval for sending heartbeats (in milliseconds; may arrive as a fraction).
    pub heartbeat_interval: f64,
    /// The Voice Gateway version in use.
    #[serde(rename = "v")]
    pub version: u8,
}

/// The payload of op 4 Session Description. Arrives when Select Protocol succeeds.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SessionDescription {
    /// The encryption mode to use.
    pub mode: EncryptionMode,
    /// The audio encryption key (32 bytes).
    pub secret_key: SecretKey,
    /// The initial DAVE protocol version (0 means no E2EE).
    #[serde(default)]
    pub dave_protocol_version: u16,
}

/// The audio encryption key (32 bytes). To keep it out of logs, Debug is redacted.
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct SecretKey([u8; 32]);

impl SecretKey {
    /// Creates it from the key bytes.
    #[must_use]
    pub const fn new(key: [u8; 32]) -> Self {
        Self(key)
    }

    /// The key itself. Take it out only when encrypting; never log it.
    #[must_use]
    pub const fn expose(&self) -> &[u8; 32] {
        &self.0
    }
}

impl fmt::Debug for SecretKey {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("SecretKey(<redacted>)")
    }
}

/// op 5 Speaking (sent and received).
///
/// When sending: `speaking`, `delay` (0 for bots), and `ssrc` (the bot's own SSRC). Send it at least once
/// before sending audio (otherwise the connection is closed for an invalid SSRC).
/// When receiving: maps another user's `user_id` to `ssrc`. This identifies the sender of received audio.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Speaking {
    pub speaking: SpeakingFlags,
    pub ssrc: u32,
    /// The delay (0 for bots).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub delay: Option<u32>,
    /// The speaking user (only when received).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub user_id: Option<UserId>,
}

impl Speaking {
    /// The form used when sending (`delay` is 0).
    #[must_use]
    pub const fn new(speaking: SpeakingFlags, ssrc: u32) -> Self {
        Self {
            speaking,
            ssrc,
            delay: Some(0),
            user_id: None,
        }
    }
}

impl VoiceCommand for Speaking {
    const OPCODE: VoiceOpcode = VoiceOpcode::Speaking;
}

/// op 7: resumes a dropped session (the version 8 form).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct VoiceResume {
    /// The server (guild) ID.
    pub server_id: GuildId,
    pub session_id: VoiceSessionId,
    pub token: VoiceToken,
    /// The last received sequence number (`seq`). `None` if nothing has been received yet
    /// (-1 is also read as `None`).
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::serde_helpers::seq_ack"
    )]
    pub seq_ack: Option<u16>,
}

impl VoiceCommand for VoiceResume {
    const OPCODE: VoiceOpcode = VoiceOpcode::Resume;
}

/// The payload of op 9 Resumed (null).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct VoiceResumed;

/// The payload of op 11 Clients Connect. Other users joined the channel.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ClientsConnect {
    pub user_ids: Vec<UserId>,
}

/// The payload of op 13 Client Disconnect. Another user left the channel.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct ClientDisconnect {
    pub user_id: UserId,
}

/// op 15 Media Sink Wants (sent and received): whose audio the client wants to receive.
///
/// 0-100 per SSRC (0 means do not receive, 100 means receive; values in between are for video quality).
/// `any` is the value for every SSRC not listed. Each send replaces the previous one.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct MediaSinkWants {
    /// The value for SSRCs not listed.
    pub any: Option<u8>,
    /// The value per SSRC.
    pub ssrcs: BTreeMap<u32, u8>,
}

impl VoiceCommand for MediaSinkWants {
    const OPCODE: VoiceOpcode = VoiceOpcode::MediaSinkWants;
}

impl Serialize for MediaSinkWants {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let mut map = serializer.serialize_map(None)?;
        if let Some(any) = self.any {
            map.serialize_entry("any", &any)?;
        }
        for (ssrc, value) in &self.ssrcs {
            map.serialize_entry(&ssrc.to_string(), value)?;
        }
        map.end()
    }
}

impl<'de> Deserialize<'de> for MediaSinkWants {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let raw = BTreeMap::<String, u8>::deserialize(deserializer)?;
        let mut out = Self::default();
        for (key, value) in raw {
            if key == "any" {
                out.any = Some(value);
            } else {
                let ssrc = key
                    .parse()
                    .map_err(|_| de::Error::custom(format!("not an SSRC: {key:?}")))?;
                out.ssrcs.insert(ssrc, value);
            }
        }
        Ok(out)
    }
}

/// The payload of op 21 DAVE Prepare Transition: a transition that stops DAVE (to version 0) is coming.
///
/// A `transition_id` of 0 means (re)initialization, which may be executed immediately.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct DavePrepareTransition {
    pub protocol_version: u16,
    pub transition_id: u16,
}

/// The payload of op 22 DAVE Execute Transition: executes the announced transition.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct DaveExecuteTransition {
    pub transition_id: u16,
}

/// op 23: ready for the announced transition.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct DaveTransitionReady {
    pub transition_id: u16,
}

impl VoiceCommand for DaveTransitionReady {
    const OPCODE: VoiceOpcode = VoiceOpcode::DaveTransitionReady;
}

/// The payload of op 24 DAVE Prepare Epoch: a change of the DAVE version or group is coming.
///
/// An `epoch` of 1 means creating a new MLS group (sending a key package).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct DavePrepareEpoch {
    pub protocol_version: u16,
    pub epoch: u64,
}

/// op 31: an unprocessable commit or welcome was received; asks to be re-added to the group.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct DaveMlsInvalidCommitWelcome {
    /// The ID of the transition for which the commit or welcome was received.
    pub transition_id: u16,
}

impl VoiceCommand for DaveMlsInvalidCommitWelcome {
    const OPCODE: VoiceOpcode = VoiceOpcode::DaveMlsInvalidCommitWelcome;
}
