//! Voice regions (Voice Region in developers/resources/voice.mdx).

use serde::{Deserialize, Serialize};

/// A voice region (`GET /voice/regions`, `GET /guilds/{id}/regions`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct VoiceRegion {
    pub id: String,
    pub name: String,
    /// Whether it is the closest server to the bot (only one is `true`).
    pub optimal: bool,
    /// Whether it is deprecated (do not switch to it).
    pub deprecated: bool,
    /// Whether it is a special region for events and the like.
    pub custom: bool,
}
