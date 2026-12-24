//! A running instance of an embedded activity (an app that runs inside Discord).
//!
//! Fields and values are from the `OpenAPI` spec and the official docs (Get Application Activity
//! Instance in developers/resources/application.mdx).

use serde::{Deserialize, Serialize};

use crate::{ApplicationId, ChannelId, GuildId, UserId};

/// An activity instance (`GET /applications/{id}/activity-instances/{instance_id}`).
///
/// Not the same as the `CallbackActivityInstance` returned in an interaction response.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EmbeddedActivityInstance {
    pub application_id: ApplicationId,
    /// The instance ID.
    pub instance_id: String,
    /// The ID of this launch (a snowflake in the official docs, a string in the `OpenAPI` spec).
    pub launch_id: String,
    /// Where it is running.
    pub location: ActivityLocation,
    /// The connected users.
    pub users: Vec<UserId>,
}

/// The location an activity is running in.
///
/// The `OpenAPI` spec has separate types for a guild channel (`GuildChannelLocation`) and a DM
/// (`PrivateChannelLocation`), but they differ only in whether `guild_id` is present, so this is one type.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ActivityLocation {
    /// The location ID.
    pub id: String,
    pub kind: ActivityLocationKind,
    pub channel_id: ChannelId,
    /// For a guild channel, its guild.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub guild_id: Option<GuildId>,
}

str_enum! {
    /// The kind of location an activity is running in.
    pub enum ActivityLocationKind {
        /// A guild channel.
        GuildChannel = "gc",
        /// A DM or group DM.
        PrivateChannel = "pc",
        /// A party (only in the `OpenAPI` spec).
        Party = "party",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decodes_documented_example() {
        // The Activity Instance example from the official docs (trailing commas removed)
        let instance: EmbeddedActivityInstance = serde_json::from_str(
            r#"{
              "application_id": "1215413995645968394",
              "instance_id": "i-1276580072400224306-gc-912952092627435520-912954213460484116",
              "launch_id": "1276580072400224306",
              "location": {
                "id": "gc-912952092627435520-912954213460484116",
                "kind": "gc",
                "channel_id": "912954213460484116",
                "guild_id": "912952092627435520"
              },
              "users": ["205519959982473217"]
            }"#,
        )
        .unwrap();
        assert_eq!(instance.location.kind, ActivityLocationKind::GuildChannel);
        assert_eq!(
            instance.location.guild_id,
            Some(GuildId::new(912_952_092_627_435_520))
        );
        assert_eq!(instance.users, vec![UserId::new(205_519_959_982_473_217)]);
    }

    #[test]
    fn decodes_private_channel_location() {
        let location: ActivityLocation =
            serde_json::from_str(r#"{"id": "pc-1", "kind": "pc", "channel_id": "1"}"#).unwrap();
        assert_eq!(location.kind, ActivityLocationKind::PrivateChannel);
        assert_eq!(location.guild_id, None);
    }
}
