//! テストで共通に使う補助の関数。

use serde::de::DeserializeOwned;
use serde_json::Value;

/// JSON の値を読む。読めなければテストを落とす。
pub(crate) fn decode<T: DeserializeOwned>(value: Value) -> T {
    serde_json::from_value(value).unwrap()
}
