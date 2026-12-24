//! Emojis.

use serde::{Deserialize, Serialize};

use crate::{EmojiId, Nullable, RoleId, User};

/// A custom emoji of a server or an application.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Emoji {
    pub id: EmojiId,
    pub name: String,
    /// Roles allowed to use this emoji. Empty means anyone can use it.
    #[serde(default)]
    pub roles: Vec<RoleId>,
    /// The user who created the emoji (only with the required permissions).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub user: Option<User>,
    /// Whether it must be wrapped in colons, like `:name:`.
    #[serde(default)]
    pub require_colons: bool,
    /// Whether it is managed by an integration.
    #[serde(default)]
    pub managed: bool,
    #[serde(default)]
    pub animated: bool,
    /// Whether it is usable (`false` when it becomes unusable because boosts were lost). `true` if omitted.
    #[serde(default = "crate::serde_helpers::default_true")]
    pub available: bool,
}

/// The minimal form that only points to an emoji (reactions, buttons, onboarding, and so on).
///
/// For a Unicode emoji, `id` is `None` and `name` holds the character.
/// When the name of a custom emoji is unknown, `name` is `None`.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct PartialEmoji {
    pub id: Option<EmojiId>,
    pub name: Option<String>,
    #[serde(default)]
    pub animated: bool,
}

/// A list of an application's emojis (`GET /applications/{id}/emojis`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ApplicationEmojis {
    pub items: Vec<Emoji>,
}

/// Creates a server emoji (`POST /guilds/{id}/emojis`).
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct CreateEmoji {
    /// The name (2-32 characters).
    pub name: String,
    /// The image (a data URI, up to 256 KiB).
    pub image: String,
    /// Roles allowed to use this emoji. If omitted, anyone can use it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub roles: Option<Vec<RoleId>>,
}

/// Edits a server emoji (`PATCH /guilds/{id}/emojis/{emoji_id}`). Only the fields sent are changed.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct EditEmoji {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Roles allowed to use this emoji. Null lets anyone use it.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub roles: Nullable<Vec<RoleId>>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decodes_documented_example() {
        // The Emoji example from the official docs
        let emoji: Emoji = serde_json::from_str(
            r#"{
              "id": "41771983429993937",
              "name": "LUL",
              "roles": ["41771983429993000", "41771983429993111"],
              "user": {
                "username": "Luigi",
                "discriminator": "0002",
                "id": "96008815106887111",
                "avatar": "5500909a3274e1812beb4e8de6631111",
                "public_flags": 131328
              },
              "require_colons": true,
              "managed": false,
              "animated": false
            }"#,
        )
        .unwrap();
        assert_eq!(emoji.roles.len(), 2);
        assert_eq!(emoji.user.unwrap().username, "Luigi");
        assert!(emoji.require_colons);
        assert!(emoji.available);
    }

    #[test]
    fn decodes_partial_emoji() {
        let unicode: PartialEmoji = serde_json::from_str(r#"{"id":null,"name":"🔥"}"#).unwrap();
        assert_eq!(unicode.id, None);
        assert_eq!(unicode.name.as_deref(), Some("🔥"));
        let custom: PartialEmoji =
            serde_json::from_str(r#"{"id":"41771983429993937","name":null}"#).unwrap();
        assert_eq!(custom.id, Some(EmojiId::new(41_771_983_429_993_937)));
        assert_eq!(custom.name, None);
    }
}
