//! Server members.

use serde::{Deserialize, Serialize};

use crate::{
    AvatarDecorationData, BearerToken, ChannelId, Collectibles, GuildId, Nullable, Permissions,
    RoleId, Timestamp, User,
};

/// A server member.
///
/// Some fields are omitted depending on where it is sent from.
/// - `MESSAGE_CREATE` / `MESSAGE_UPDATE` and an interaction's `resolved` have no `user`.
/// - Events other than `GUILD_` ones have no `pending` (it becomes `false`).
/// - The Gateway's `GUILD_MEMBER_ADD` / `GUILD_MEMBER_UPDATE` include `guild_id`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Member {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub user: Option<User>,
    /// The nickname in the server.
    pub nick: Option<String>,
    /// The hash of the server avatar image.
    pub avatar: Option<String>,
    /// The hash of the server banner image.
    pub banner: Option<String>,
    pub roles: Vec<RoleId>,
    /// When the member joined. Null for members invited as guests (`VOICE_STATE_UPDATE`).
    pub joined_at: Option<Timestamp>,
    /// When the member started boosting.
    pub premium_since: Option<Timestamp>,
    /// Whether the member is deafened in the server.
    #[serde(default)]
    pub deaf: bool,
    /// Whether the member is muted in the server.
    #[serde(default)]
    pub mute: bool,
    #[serde(default)]
    pub flags: MemberFlags,
    /// Whether the member has not yet passed membership screening.
    #[serde(default)]
    pub pending: bool,
    /// Permissions in the channel (including overwrites). Only when delivered with an interaction, and for the bot's own member.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub permissions: Option<Permissions>,
    /// When the timeout ends. `None` if not timed out (may also be a time in the past).
    pub communication_disabled_until: Option<Timestamp>,
    /// The avatar decoration in the server.
    pub avatar_decoration_data: Option<AvatarDecorationData>,
    /// Collectibles in the server.
    pub collectibles: Option<Collectibles>,
    /// The server (only in the Gateway's `GUILD_MEMBER_ADD` / `GUILD_MEMBER_UPDATE`.
    /// Only in the official docs).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub guild_id: Option<GuildId>,
}

flags! {
    /// Member flags.
    ///
    /// Bits from the official docs (Guild Member Flags in developers/resources/guild.mdx).
    pub struct MemberFlags: u64 {
        /// Left and rejoined.
        const DID_REJOIN = 1 << 0;
        /// Completed onboarding.
        const COMPLETED_ONBOARDING = 1 << 1;
        /// Exempt from the server's verification level requirements (can be changed).
        const BYPASSES_VERIFICATION = 1 << 2;
        /// Started onboarding.
        const STARTED_ONBOARDING = 1 << 3;
        /// A guest (can join only the voice channel it was invited to).
        const IS_GUEST = 1 << 4;
        /// Started the server guide's new member actions.
        const STARTED_HOME_ACTIONS = 1 << 5;
        /// Completed the server guide's new member actions.
        const COMPLETED_HOME_ACTIONS = 1 << 6;
        /// The username, display name, or nickname is blocked by `AutoMod`.
        const AUTOMOD_QUARANTINED_USERNAME = 1 << 7;
        /// Dismissed the DM settings upsell.
        const DM_SETTINGS_UPSELL_ACKNOWLEDGED = 1 << 9;
        /// The server tag is blocked by `AutoMod`.
        const AUTOMOD_QUARANTINED_GUILD_TAG = 1 << 10;
    }
}

/// Adds a user to a server with an `OAuth2` access token
/// (`PUT /guilds/{id}/members/{user_id}`).
///
/// The token needs the `guilds.join` scope. Authenticate with the bot token of the same application.
/// Everything except `access_token` may be omitted (each needs the permission noted).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AddGuildMember {
    /// The access token of the user to add.
    pub access_token: BearerToken,
    /// The nickname (`MANAGE_NICKNAMES`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub nick: Option<String>,
    /// The roles (`MANAGE_ROLES`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub roles: Option<Vec<RoleId>>,
    /// Whether to mute in voice (`MUTE_MEMBERS`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mute: Option<bool>,
    /// Whether to deafen in voice (`DEAFEN_MEMBERS`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub deaf: Option<bool>,
    /// The flags (only in the `OpenAPI` spec).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub flags: Option<MemberFlags>,
}

impl AddGuildMember {
    /// Creates it with only the access token (other fields are `None`).
    #[must_use]
    pub fn new(access_token: impl Into<BearerToken>) -> Self {
        Self {
            access_token: access_token.into(),
            nick: None,
            roles: None,
            mute: None,
            deaf: None,
            flags: None,
        }
    }
}

/// Edits a member (`PATCH /guilds/{id}/members/{user_id}`).
///
/// Only the fields sent are changed. Each field needs the permission noted.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct EditMember {
    /// The nickname (`MANAGE_NICKNAMES`). Null clears it.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub nick: Nullable<String>,
    /// The roles (`MANAGE_ROLES`). Replaced with exactly those listed here.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub roles: Option<Vec<RoleId>>,
    /// Whether to mute in voice (`MUTE_MEMBERS`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mute: Option<bool>,
    /// Whether to deafen in voice (`DEAFEN_MEMBERS`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub deaf: Option<bool>,
    /// The voice channel to move to (`MOVE_MEMBERS`). Null disconnects from voice.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub channel_id: Nullable<ChannelId>,
    /// When the timeout ends (`MODERATE_MEMBERS`; up to 28 days ahead). Null removes it.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub communication_disabled_until: Nullable<Timestamp>,
    /// The flags (needs `MANAGE_GUILD` or similar; only `BYPASSES_VERIFICATION` can be changed).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub flags: Option<MemberFlags>,
}

/// Edits the bot's own member (`PATCH /guilds/{id}/members/@me`).
///
/// Only the fields sent are changed. Null clears a field.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct EditCurrentMember {
    /// The nickname (`CHANGE_NICKNAME`).
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub nick: Nullable<String>,
    /// The server avatar (a data URI).
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub avatar: Nullable<String>,
    /// The server banner (a data URI).
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub banner: Nullable<String>,
    /// The bio in the server.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub bio: Nullable<String>,
}

/// Changes the bot's own nickname (`PATCH /guilds/{id}/members/@me/nick`; deprecated.
/// Use [`EditCurrentMember`] instead).
///
/// A successful response is also read in the same shape (the nickname after the change).
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct EditCurrentUserNick {
    /// The nickname (`CHANGE_NICKNAME`). Null clears it.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub nick: Nullable<String>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decodes_documented_example() {
        // The Guild Member example from the official docs (with the user contents filled in)
        let member: Member = serde_json::from_str(
            r#"{
              "user": {"id": "1", "username": "nelly", "discriminator": "0", "avatar": null, "global_name": null},
              "nick": "NOT API SUPPORT",
              "avatar": null,
              "banner": null,
              "roles": [],
              "joined_at": "2015-04-26T06:26:56.936000+00:00",
              "deaf": false,
              "mute": false
            }"#,
        )
        .unwrap();
        assert_eq!(member.nick.as_deref(), Some("NOT API SUPPORT"));
        assert!(member.joined_at.is_some());
        assert!(member.flags.is_empty());
        assert!(!member.pending);
        assert_eq!(member.user.unwrap().username, "nelly");
    }

    #[test]
    fn decodes_member_without_user() {
        // The member in MESSAGE_CREATE has no user
        let member: Member = serde_json::from_str(
            r#"{"roles":["2"],"premium_since":null,"pending":false,"nick":null,"mute":false,
                "joined_at":"2020-01-01T00:00:00+00:00","flags":3,"deaf":false,
                "communication_disabled_until":null,"banner":null,"avatar":null}"#,
        )
        .unwrap();
        assert!(member.user.is_none());
        assert_eq!(member.roles, vec![RoleId::new(2)]);
        assert!(
            member
                .flags
                .contains(MemberFlags::DID_REJOIN | MemberFlags::COMPLETED_ONBOARDING)
        );
    }

    #[test]
    fn hides_the_access_token_of_add_guild_member() {
        let member = AddGuildMember::new("secret-access");
        assert!(!format!("{member:?}").contains("secret-"), "{member:?}");
        assert_eq!(
            serde_json::to_value(&member).unwrap(),
            serde_json::json!({"access_token": "secret-access"})
        );
    }
}
