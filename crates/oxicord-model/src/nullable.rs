//! A value that distinguishes "field absent" from "null".

use serde::{Deserialize, Deserializer, Serialize, Serializer};

/// Distinguishes three cases: "field absent", "null", and "has a value".
///
/// In change requests (PATCH), Discord distinguishes "leave unchanged (do not send the field)"
/// from "clear (send null)". Some received fields also distinguish "omitted" from "null".
/// Use this only for such fields; use `Option` everywhere else.
///
/// Put the following on struct fields:
///
/// ```text
/// #[serde(default, skip_serializing_if = "Nullable::is_absent")]
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Hash, Default)]
pub enum Nullable<T> {
    /// The field is absent (omitted entirely when sending).
    #[default]
    Absent,
    /// Null.
    Null,
    Value(T),
}

impl<T> Nullable<T> {
    #[must_use]
    pub const fn is_absent(&self) -> bool {
        matches!(self, Self::Absent)
    }

    /// `Some` if there is a value. `None` when absent and when null.
    #[must_use]
    pub const fn as_option(&self) -> Option<&T> {
        match self {
            Self::Value(v) => Some(v),
            _ => None,
        }
    }

    #[must_use]
    pub fn into_option(self) -> Option<T> {
        match self {
            Self::Value(v) => Some(v),
            _ => None,
        }
    }
}

impl<T> From<Option<T>> for Nullable<T> {
    /// `None` becomes null (use [`Nullable::Absent`] to omit the field entirely).
    fn from(value: Option<T>) -> Self {
        value.map_or(Self::Null, Self::Value)
    }
}

impl<T: Serialize> Serialize for Nullable<T> {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            // Omitting the field entirely is skip_serializing_if's job. If we get here, write null
            Self::Absent | Self::Null => serializer.serialize_none(),
            Self::Value(v) => v.serialize(serializer),
        }
    }
}

impl<'de, T: Deserialize<'de>> Deserialize<'de> for Nullable<T> {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        Option::<T>::deserialize(deserializer).map(Self::from)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Debug, Serialize, Deserialize, PartialEq)]
    struct Patch {
        #[serde(default, skip_serializing_if = "Nullable::is_absent")]
        topic: Nullable<String>,
    }

    #[test]
    fn tells_absent_null_and_value_apart() {
        let absent: Patch = serde_json::from_str("{}").unwrap();
        let null: Patch = serde_json::from_str(r#"{"topic":null}"#).unwrap();
        let value: Patch = serde_json::from_str(r#"{"topic":"hi"}"#).unwrap();
        assert_eq!(absent.topic, Nullable::Absent);
        assert_eq!(null.topic, Nullable::Null);
        assert_eq!(value.topic, Nullable::Value("hi".into()));
        assert_eq!(serde_json::to_string(&absent).unwrap(), "{}");
        assert_eq!(serde_json::to_string(&null).unwrap(), r#"{"topic":null}"#);
        assert_eq!(serde_json::to_string(&value).unwrap(), r#"{"topic":"hi"}"#);
    }
}
