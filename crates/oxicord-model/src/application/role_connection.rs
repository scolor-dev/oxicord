//! Role connections (let an app use info about a user's external account as role requirements).
//!
//! Fields and values are from the `OpenAPI` spec and the official docs
//! (developers/resources/application-role-connection-metadata.mdx and
//! Application Role Connection in developers/resources/user.mdx).

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::Localizations;

/// Definition of a value used as a role connection requirement (`GET` / `PUT /applications/{id}/role-connections/metadata`).
///
/// The same type is used when sending (the `PUT` body; up to 5 per app).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ApplicationRoleConnectionMetadata {
    /// How the value is compared.
    #[serde(rename = "type")]
    pub kind: ApplicationRoleConnectionMetadataType,
    /// The value's key (1-50 characters of `a-z`, `0-9`, `_`).
    pub key: String,
    /// The name (1-100 characters).
    pub name: String,
    /// Names per locale.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name_localizations: Option<Localizations>,
    /// The description (1-200 characters).
    pub description: String,
    /// Descriptions per locale.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description_localizations: Option<Localizations>,
}

int_enum! {
    /// How a role connection value is compared (the user's value against the value the guild set).
    pub enum ApplicationRoleConnectionMetadataType: u8 {
        /// The integer is less than or equal to the guild's value.
        IntegerLessThanOrEqual = 1,
        /// The integer is greater than or equal to the guild's value.
        IntegerGreaterThanOrEqual = 2,
        /// The integer is equal to the guild's value.
        IntegerEqual = 3,
        /// The integer is not equal to the guild's value.
        IntegerNotEqual = 4,
        /// The datetime (ISO 8601) is on or before the guild's value (a number of days before today).
        DatetimeLessThanOrEqual = 5,
        /// The datetime (ISO 8601) is on or after the guild's value (a number of days before today).
        DatetimeGreaterThanOrEqual = 6,
        /// The boolean (an integer) is equal to the guild's value (1).
        BooleanEqual = 7,
        /// The boolean (an integer) is not equal to the guild's value (1).
        BooleanNotEqual = 8,
    }
}

/// The role connection attached to a user
/// (`GET` / `PUT /users/@me/applications/{id}/role-connection`).
///
/// The same type is used when sending (the `PUT` body).
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct ApplicationRoleConnection {
    /// The name of the connected service (up to 50 characters).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub platform_name: Option<String>,
    /// The username on the connected service (up to 100 characters).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub platform_username: Option<String>,
    /// Values per definition key (as strings; up to 100 characters).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub metadata: Option<BTreeMap<String, String>>,
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Locale;

    #[test]
    fn decodes_metadata_records() {
        let records: Vec<ApplicationRoleConnectionMetadata> = serde_json::from_str(
            r#"[
              {
                "type": 2,
                "key": "matches_won",
                "name": "Matches Won",
                "name_localizations": {"ja": "勝った試合"},
                "description": "Number of matches won",
                "description_localizations": null
              },
              {
                "type": 7,
                "key": "verified",
                "name": "Verified",
                "description": "Has a verified account"
              }
            ]"#,
        )
        .unwrap();
        assert_eq!(
            records[0].kind,
            ApplicationRoleConnectionMetadataType::IntegerGreaterThanOrEqual
        );
        assert_eq!(
            records[0].name_localizations.as_ref().unwrap()[&Locale::Japanese],
            "勝った試合"
        );
        assert_eq!(records[0].description_localizations, None);
        assert_eq!(
            records[1].kind,
            ApplicationRoleConnectionMetadataType::BooleanEqual
        );
    }

    #[test]
    fn round_trips_user_role_connection() {
        let connection = ApplicationRoleConnection {
            platform_name: Some("Example Game".into()),
            platform_username: None,
            metadata: Some(BTreeMap::from([("matches_won".into(), "12".into())])),
        };
        let json = serde_json::to_value(&connection).unwrap();
        assert_eq!(
            json,
            serde_json::json!({"platform_name": "Example Game", "metadata": {"matches_won": "12"}})
        );
        let back: ApplicationRoleConnection = serde_json::from_value(json).unwrap();
        assert_eq!(back, connection);
    }
}
