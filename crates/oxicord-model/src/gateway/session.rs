//! Connection-related payloads received (Hello, Ready, Rate Limited).

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::{ApplicationFlags, ApplicationId, GuildId, Opcode, UnavailableGuild, User};

/// The contents of op 10 Hello. Arrives right after connecting.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Hello {
    /// The heartbeat interval (milliseconds).
    pub heartbeat_interval: u64,
}

/// `READY`. Arrives when Identify succeeds.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Ready {
    /// The API version.
    #[serde(rename = "v")]
    pub version: u8,
    /// The current user (the bot). Also includes the email address and so on.
    pub user: User,
    /// The guilds the bot is in (only this shard's, when sharding).
    /// They have no contents at this point; they arrive one by one via `GUILD_CREATE`.
    pub guilds: Vec<UnavailableGuild>,
    /// The session ID used for Resume.
    pub session_id: String,
    /// The URL to connect to when resuming.
    pub resume_gateway_url: String,
    /// The shard sent in Identify ([shard ID, number of shards]).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub shard: Option<[u32; 2]>,
    pub application: PartialApplication,
}

/// The `application` of `READY` (only the application's `id`, `flags`, and `flags_new`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PartialApplication {
    pub id: ApplicationId,
    /// The public flags (up to 31 bits).
    #[serde(default)]
    pub flags: ApplicationFlags,
    /// All flags as a numeric string. Read with [`PartialApplication::all_flags`].
    #[serde(skip_serializing_if = "Option::is_none")]
    pub flags_new: Option<String>,
}

impl PartialApplication {
    /// Returns all flags: `flags_new` if present, otherwise `flags`.
    #[must_use]
    pub fn all_flags(&self) -> ApplicationFlags {
        self.flags_new
            .as_deref()
            .and_then(|s| s.parse().ok())
            .map_or(self.flags, ApplicationFlags::from_bits)
    }
}

/// `RATE_LIMITED`. Something sent (an op) hit the rate limit.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(try_from = "RawRateLimited")]
pub struct RateLimited {
    /// The op code that was rate limited.
    pub opcode: Opcode,
    /// Seconds until it can be sent again.
    pub retry_after: f64,
    /// Info about what was rate limited (its shape depends on the op code).
    pub meta: RateLimitMetadata,
}

/// The `meta` of [`RateLimited`].
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(untagged)]
#[non_exhaustive]
pub enum RateLimitMetadata {
    /// For op 8 Request Guild Members.
    RequestGuildMembers(RequestGuildMembersRateLimit),
    /// For op codes not known yet. Holds the received JSON as-is.
    Unknown(Value),
}

/// The `meta` when op 8 Request Guild Members is rate limited.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RequestGuildMembersRateLimit {
    pub guild_id: GuildId,
    /// The `nonce` attached to the request.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub nonce: Option<String>,
}

/// Read as raw JSON first, since the shape of `meta` is decided by `opcode`.
#[derive(Deserialize)]
struct RawRateLimited {
    opcode: Opcode,
    retry_after: f64,
    meta: Value,
}

impl TryFrom<RawRateLimited> for RateLimited {
    type Error = serde_json::Error;

    fn try_from(raw: RawRateLimited) -> Result<Self, Self::Error> {
        let meta = match raw.opcode {
            Opcode::RequestGuildMembers => {
                RateLimitMetadata::RequestGuildMembers(serde_json::from_value(raw.meta)?)
            }
            _ => RateLimitMetadata::Unknown(raw.meta),
        };
        Ok(Self {
            opcode: raw.opcode,
            retry_after: raw.retry_after,
            meta,
        })
    }
}
