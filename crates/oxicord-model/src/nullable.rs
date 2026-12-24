//! 「項目がない」と「null」を区別する値。

use serde::{Deserialize, Deserializer, Serialize, Serializer};

/// 「項目がない」「null」「値がある」の 3 通りを区別する。
///
/// Discord は、変更リクエスト (PATCH) で「触らない (項目を送らない)」と
/// 「消す (null を送る)」を区別する。受け取る側でも、「省かれた」と「null」を
/// 区別する項目がある。そういう項目にだけ使い、ほかは `Option` を使う。
///
/// 構造体の項目には次の 2 つを付ける。
///
/// ```text
/// #[serde(default, skip_serializing_if = "Nullable::is_absent")]
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Hash, Default)]
pub enum Nullable<T> {
    /// 項目がない (送るときは項目ごと省く)。
    #[default]
    Absent,
    /// null。
    Null,
    Value(T),
}

impl<T> Nullable<T> {
    #[must_use]
    pub const fn is_absent(&self) -> bool {
        matches!(self, Self::Absent)
    }

    /// 値があれば `Some`。ないときと null のときは `None`。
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
    /// `None` は null になる (項目ごと省くなら [`Nullable::Absent`] を使う)。
    fn from(value: Option<T>) -> Self {
        value.map_or(Self::Null, Self::Value)
    }
}

impl<T: Serialize> Serialize for Nullable<T> {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            // 項目ごと省くのは skip_serializing_if の役目。ここに来たら null にする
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
