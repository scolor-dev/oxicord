//! Social SDK application identities (Application Identity) and their profiles (game stats).
//!
//! These are not in the `OpenAPI` spec, so fields and values are from the official docs
//! (developers/resources/application-identity-profile.mdx).
//! Profiles are used for the Game Stats Widgets shown on Discord user profiles.

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::UserId;

/// An application identity: the link between an external account (the game-side user) and a Discord user.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ApplicationIdentity {
    pub user_id: UserId,
    /// The kind of external account provider (`NONE` for profile-only ones).
    pub provider_type: String,
    /// An ID that distinguishes providers of the same kind (omitted if absent or empty).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub provider_id: Option<String>,
    /// The user's ID in the external system.
    pub provider_issued_user_id: String,
}

/// A list of application identities (`{"identities": [...]}`).
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct ApplicationIdentities {
    pub identities: Vec<ApplicationIdentity>,
}

/// An application identity profile.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct ApplicationIdentityProfile {
    /// The username in the external system.
    pub username: Option<String>,
    /// Data for the game's own use (not used by Discord).
    pub metadata: Option<Value>,
    /// Game stats.
    pub data: Option<ProfileData>,
}

/// Game stats.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct ProfileData {
    /// Fixed fields common to many games.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub primary: Option<PrimaryProfileData>,
    /// Per-game fields (up to 30).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dynamic: Option<Vec<DynamicField>>,
}

/// Fixed fields common to many games (all optional).
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct PrimaryProfileData {
    /// The name of the current season (such as `Season 3`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub season: Option<String>,
    /// The name of the current rank.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rank_name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rank_image: Option<ProfileMedia>,
    /// The highest rank so far.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub highest_rank: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub highest_rank_image: Option<ProfileMedia>,
    /// The name of the most-played character.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub featured_played_character: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub featured_played_character_image: Option<ProfileMedia>,
    /// Time played (in hours; fractions allowed).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub playtime_hours: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub total_wins: Option<u64>,
    /// Wins in the current period (such as a season).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub current_period_wins: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub total_games: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub current_period_games: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub total_kills: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub current_period_kills: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub total_assists: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub current_period_assists: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub total_deaths: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub current_period_deaths: Option<u64>,
}

/// An image (a URL reachable from the public internet).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProfileMedia {
    pub url: String,
}

/// A per-game field. `name` is the key used in the widget editor (not visible to players).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DynamicField {
    #[serde(rename = "type")]
    pub kind: DynamicFieldType,
    pub name: String,
    pub value: DynamicFieldValue,
}

impl DynamicField {
    /// A text field.
    #[must_use]
    pub fn string(name: impl Into<String>, value: impl Into<String>) -> Self {
        Self {
            kind: DynamicFieldType::String,
            name: name.into(),
            value: DynamicFieldValue::String(value.into()),
        }
    }

    /// A number field.
    #[must_use]
    pub fn number(name: impl Into<String>, value: f64) -> Self {
        Self {
            kind: DynamicFieldType::Number,
            name: name.into(),
            value: DynamicFieldValue::Number(value),
        }
    }

    /// An image field.
    #[must_use]
    pub fn media(name: impl Into<String>, url: impl Into<String>) -> Self {
        Self {
            kind: DynamicFieldType::Media,
            name: name.into(),
            value: DynamicFieldValue::Media(ProfileMedia { url: url.into() }),
        }
    }
}

int_enum! {
    /// The type of a per-game field.
    pub enum DynamicFieldType: u8 {
        /// Text.
        String = 1,
        /// Number.
        Number = 2,
        /// Image.
        Media = 3,
    }
}

/// The value of a per-game field (its shape depends on the type).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
#[non_exhaustive]
pub enum DynamicFieldValue {
    String(String),
    Number(f64),
    Media(ProfileMedia),
    /// A shape not known yet.
    Unknown(Value),
}

/// Updates a profile (`PATCH /applications/{application.id}/users/{user.id}/identities/{provider_issued_user_id}/profile`).
///
/// If `data` is set, it replaces the previous `data` entirely (omitted fields are removed).
/// If `data` is omitted, the previous one is kept.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct EditApplicationIdentityProfile {
    /// The username in the external system (up to 1024 characters).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub username: Option<String>,
    /// Game stats (up to 10 KB as JSON).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<ProfileData>,
}

/// The body for deleting an application identity (optional; `delete` of `POST /users/{user.id}/application-identities/...`).
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct DeleteApplicationIdentity {
    /// An ID that distinguishes providers of the same kind.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub provider_id: Option<String>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decodes_the_documented_profile() {
        // The Example Application Identity Profile Object from the official docs (partial)
        let profile: ApplicationIdentityProfile = serde_json::from_str(
            r#"{
              "username": "johndoe123",
              "metadata": null,
              "data": {
                "primary": {"season": "Season 3", "playtime_hours": 69.41, "total_wins": 57,
                            "rank_image": {"url": "https://example.com/silver.png"}},
                "dynamic": [
                  {"type": 1, "name": "my_string", "value": "hello"},
                  {"type": 2, "name": "my_number", "value": 123.45},
                  {"type": 3, "name": "my_media", "value": {"url": "https://example.com/some-media.png"}}
                ]
              }
            }"#,
        )
        .unwrap();
        let data = profile.data.unwrap();
        let primary = data.primary.unwrap();
        assert_eq!(primary.playtime_hours, Some(69.41));
        assert_eq!(primary.total_wins, Some(57));
        assert_eq!(
            data.dynamic.unwrap(),
            vec![
                DynamicField::string("my_string", "hello"),
                DynamicField::number("my_number", 123.45),
                DynamicField::media("my_media", "https://example.com/some-media.png"),
            ]
        );
    }

    #[test]
    fn encodes_only_given_fields() {
        let body = EditApplicationIdentityProfile {
            username: Some("a".into()),
            data: None,
        };
        assert_eq!(serde_json::to_string(&body).unwrap(), r#"{"username":"a"}"#);
        assert_eq!(
            serde_json::to_string(&DeleteApplicationIdentity::default()).unwrap(),
            "{}"
        );
    }
}
