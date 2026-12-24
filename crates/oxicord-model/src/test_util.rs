//! Helper functions shared by tests.

use serde::de::DeserializeOwned;
use serde_json::Value;

/// Parses a JSON value. Fails the test if it cannot be parsed.
pub(crate) fn decode<T: DeserializeOwned>(value: Value) -> T {
    serde_json::from_value(value).unwrap()
}
