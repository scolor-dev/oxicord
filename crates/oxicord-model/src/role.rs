//! Roles.

use serde::{Deserialize, Serialize};

use crate::{IntegrationId, Nullable, Permissions, RoleId, SkuId, UserId};

/// A server role.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Role {
    pub id: RoleId,
    pub name: String,
    /// The color (0xRRGGBB, 0 means no color). Deprecated; the same value as `colors.primary_color`.
    pub color: u32,
    pub colors: RoleColors,
    /// Whether it is displayed separately in the member list.
    pub hoist: bool,
    /// The hash of the icon image.
    pub icon: Option<String>,
    /// A Unicode emoji used in place of an icon.
    pub unicode_emoji: Option<String>,
    /// The sort position (ties are ordered by ID).
    pub position: i32,
    pub permissions: Permissions,
    /// Whether it is managed by an integration (a bot and so on).
    pub managed: bool,
    /// Whether it is mentionable.
    pub mentionable: bool,
    pub tags: Option<RoleTags>,
    #[serde(default)]
    pub flags: RoleFlags,
}

/// The colors of a role.
///
/// When received, `primary_color` is always present (0 means no color).
/// When sent, setting `secondary_color` makes a gradient, and also setting `tertiary_color` makes it holographic.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct RoleColors {
    #[serde(default)]
    pub primary_color: u32,
    pub secondary_color: Option<u32>,
    pub tertiary_color: Option<u32>,
}

/// The origin of a role.
///
/// Discord represents booleans as "`true` if the field is present as null, `false` if absent"
/// (`premium_subscriber` and so on). Here they are bools.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct RoleTags {
    /// The role of this bot.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bot_id: Option<UserId>,
    /// The role of this integration.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub integration_id: Option<IntegrationId>,
    /// Whether this is the server booster role.
    #[serde(
        default,
        with = "crate::serde_helpers::null_flag",
        skip_serializing_if = "crate::serde_helpers::is_false"
    )]
    pub premium_subscriber: bool,
    /// The SKU (and listing) of the role subscription.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subscription_listing_id: Option<SkuId>,
    /// Whether the role is purchasable.
    #[serde(
        default,
        with = "crate::serde_helpers::null_flag",
        skip_serializing_if = "crate::serde_helpers::is_false"
    )]
    pub available_for_purchase: bool,
    /// Whether this is a linked role of the server.
    #[serde(
        default,
        with = "crate::serde_helpers::null_flag",
        skip_serializing_if = "crate::serde_helpers::is_false"
    )]
    pub guild_connections: bool,
}

flags! {
    /// Role flags.
    ///
    /// Bits from the official docs (Role Flags in developers/topics/permissions.mdx).
    pub struct RoleFlags: u64 {
        /// Members can select it in an onboarding prompt.
        const IN_PROMPT = 1 << 0;
    }
}

/// Creates or edits a role (`POST /guilds/{id}/roles` and `PATCH /guilds/{id}/roles/{id}`).
///
/// Fields not set take the default value when creating and stay unchanged when editing.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct EditRole {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub permissions: Option<Permissions>,
    /// The color (deprecated; use `colors`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub color: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub colors: Option<RoleColors>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hoist: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mentionable: Option<bool>,
    /// The icon image (a data URI). Null clears it.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub icon: Nullable<String>,
    /// A Unicode emoji used in place of an icon. Null clears it.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub unicode_emoji: Nullable<String>,
}

/// Changes the position of a role (an element of the array for `PATCH /guilds/{id}/roles`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct UpdateRolePosition {
    pub id: RoleId,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub position: Option<i32>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decodes_documented_example() {
        // The role example from the official docs
        let role: Role = serde_json::from_str(
            r#"{
              "id": "41771983423143936",
              "name": "WE DEM BOYZZ!!!!!!",
              "color": 3447003,
              "colors": {"primary_color": 3447003, "secondary_color": null, "tertiary_color": null},
              "hoist": true,
              "icon": "cf3ced8600b777c9486c6d8d84fb4327",
              "unicode_emoji": null,
              "position": 1,
              "permissions": "66321471",
              "managed": false,
              "mentionable": false,
              "flags": 0
            }"#,
        )
        .unwrap();
        assert_eq!(role.colors.primary_color, 3_447_003);
        assert_eq!(role.colors.secondary_color, None);
        assert!(role.permissions.contains(Permissions::ADMINISTRATOR));
        assert!(role.tags.is_none());
    }

    #[test]
    fn decodes_null_tags_as_true() {
        let tags: RoleTags =
            serde_json::from_str(r#"{"premium_subscriber":null,"integration_id":"5"}"#).unwrap();
        assert!(tags.premium_subscriber);
        assert!(!tags.available_for_purchase);
        assert_eq!(tags.integration_id, Some(IntegrationId::new(5)));
        assert_eq!(
            serde_json::to_string(&tags).unwrap(),
            r#"{"integration_id":"5","premium_subscriber":null}"#
        );
    }

    #[test]
    fn encodes_only_what_is_set_in_edit_role() {
        let edit = EditRole {
            name: Some("mod".into()),
            icon: Nullable::Null,
            ..EditRole::default()
        };
        assert_eq!(
            serde_json::to_string(&edit).unwrap(),
            r#"{"name":"mod","icon":null}"#
        );
    }
}
