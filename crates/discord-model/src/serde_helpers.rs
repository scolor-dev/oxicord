//! `#[serde(...)]` の `default` / `skip_serializing_if` / `with` / `deserialize_with` に渡す補助。
//!
//! crate の中だけで使う。どこからも `crate::serde_helpers::x` の形で参照する。

use std::fmt;
use std::marker::PhantomData;

use serde::de::{self, SeqAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize, Serializer};

use crate::id::Id;

/// `#[serde(default = "crate::serde_helpers::default_true")]` 用。省かれたら `true` とみなす項目に使う。
pub(crate) const fn default_true() -> bool {
    true
}

/// `skip_serializing_if` 用。`false` なら項目ごと省く。
#[expect(
    clippy::trivially_copy_pass_by_ref,
    reason = "serde の skip_serializing_if は &T を渡す"
)]
pub(crate) const fn is_false(value: &bool) -> bool {
    !*value
}

/// 配列の中の null を読み飛ばす (仕様で要素に null を許す配列に使う)。
pub(crate) fn skip_nulls<'de, D, T>(deserializer: D) -> Result<Vec<T>, D::Error>
where
    D: Deserializer<'de>,
    T: Deserialize<'de>,
{
    let items: Option<Vec<Option<T>>> = Deserialize::deserialize(deserializer)?;
    Ok(items.unwrap_or_default().into_iter().flatten().collect())
}

/// null を既定の値 (空など) として読む。仕様で null がありうる辞書・配列に使う。
pub(crate) fn null_as_default<'de, D, T>(deserializer: D) -> Result<T, D::Error>
where
    D: Deserializer<'de>,
    T: Deserialize<'de> + Default,
{
    Option::<T>::deserialize(deserializer).map(Option::unwrap_or_default)
}

/// Voice Gateway の `seq_ack` を読む。負の値 (-1 は「まだ受け取っていない」) は `None`。
pub(crate) fn seq_ack<'de, D: Deserializer<'de>>(deserializer: D) -> Result<Option<u16>, D::Error> {
    match Option::<i64>::deserialize(deserializer)? {
        None => Ok(None),
        Some(n) if n < 0 => Ok(None),
        Some(n) => u16::try_from(n)
            .map(Some)
            .map_err(|_| de::Error::custom(format!("seq_ack out of range: {n}"))),
    }
}

/// 「null で入っていれば `true`」の項目。項目がないときは `default` で `false` になる。
///
/// `#[serde(default, with = "crate::serde_helpers::null_flag")]` で使う。
pub(crate) mod null_flag {
    use serde::{Deserialize, Deserializer, Serializer};

    pub fn deserialize<'de, D: Deserializer<'de>>(deserializer: D) -> Result<bool, D::Error> {
        // 値は null。項目があること自体が `true`
        Option::<()>::deserialize(deserializer).map(|_| true)
    }

    #[expect(
        clippy::trivially_copy_pass_by_ref,
        reason = "serde の with は &T を渡す"
    )]
    pub fn serialize<S: Serializer>(_: &bool, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_none()
    }
}

/// ID の一覧を、配列とカンマ区切りの文字列のどちらでも読む。
///
/// 仕様では `include_roles` (メンバーの一括削除) や `role_ids` (招待) が、ID の配列のほかに
/// カンマ区切りの文字列 (`multipart/form-data` で送るとき) も取る。書き出すときは配列にする。
/// `#[serde(default, with = "crate::serde_helpers::id_list")]` で使う。
pub(crate) mod id_list {
    use super::{
        Deserializer, Id, PhantomData, SeqAccess, Serialize, Serializer, Visitor, de, fmt,
    };

    #[expect(clippy::ref_option, reason = "serde の with は &T を渡す")]
    pub fn serialize<S: Serializer, T>(
        value: &Option<Vec<Id<T>>>,
        serializer: S,
    ) -> Result<S::Ok, S::Error> {
        value.serialize(serializer)
    }

    pub fn deserialize<'de, D: Deserializer<'de>, T>(
        deserializer: D,
    ) -> Result<Option<Vec<Id<T>>>, D::Error> {
        struct IdsVisitor<T>(PhantomData<fn() -> T>);

        impl<'de, T> Visitor<'de> for IdsVisitor<T> {
            type Value = Option<Vec<Id<T>>>;

            fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str("an array of snowflakes or a comma-separated string")
            }

            fn visit_none<E: de::Error>(self) -> Result<Self::Value, E> {
                Ok(None)
            }

            fn visit_unit<E: de::Error>(self) -> Result<Self::Value, E> {
                Ok(None)
            }

            fn visit_str<E: de::Error>(self, v: &str) -> Result<Self::Value, E> {
                v.split(',')
                    .map(str::trim)
                    .filter(|s| !s.is_empty())
                    .map(|s| s.parse().map_err(E::custom))
                    .collect::<Result<Vec<_>, _>>()
                    .map(Some)
            }

            fn visit_seq<A: SeqAccess<'de>>(self, mut seq: A) -> Result<Self::Value, A::Error> {
                let mut out = Vec::new();
                while let Some(id) = seq.next_element()? {
                    out.push(id);
                }
                Ok(Some(out))
            }
        }

        deserializer.deserialize_any(IdsVisitor(PhantomData))
    }
}
