//! Helpers passed to `default` / `skip_serializing_if` / `with` / `deserialize_with` in `#[serde(...)]`.
//!
//! Used only inside this crate. Always referenced as `crate::serde_helpers::x`.

use serde::de;
use serde::{Deserialize, Deserializer};

/// For `#[serde(default = "crate::serde_helpers::default_true")]`. Used for fields treated as `true` when omitted.
pub(crate) const fn default_true() -> bool {
    true
}

/// For `skip_serializing_if`. Omits the field entirely when `false`.
#[expect(
    clippy::trivially_copy_pass_by_ref,
    reason = "serde's skip_serializing_if passes &T"
)]
pub(crate) const fn is_false(value: &bool) -> bool {
    !*value
}

/// Skips nulls inside an array (for arrays whose elements may be null in the spec).
pub(crate) fn skip_nulls<'de, D, T>(deserializer: D) -> Result<Vec<T>, D::Error>
where
    D: Deserializer<'de>,
    T: Deserialize<'de>,
{
    let items: Option<Vec<Option<T>>> = Deserialize::deserialize(deserializer)?;
    Ok(items.unwrap_or_default().into_iter().flatten().collect())
}

/// Reads null as the default value (such as empty). Used for maps and arrays that may be null in the spec.
pub(crate) fn null_as_default<'de, D, T>(deserializer: D) -> Result<T, D::Error>
where
    D: Deserializer<'de>,
    T: Deserialize<'de> + Default,
{
    Option::<T>::deserialize(deserializer).map(Option::unwrap_or_default)
}

/// Reads the Voice Gateway's `seq_ack`. Negative values (-1 means "nothing received yet") become `None`.
pub(crate) fn seq_ack<'de, D: Deserializer<'de>>(deserializer: D) -> Result<Option<u16>, D::Error> {
    match Option::<i64>::deserialize(deserializer)? {
        None => Ok(None),
        Some(n) if n < 0 => Ok(None),
        Some(n) => u16::try_from(n)
            .map(Some)
            .map_err(|_| de::Error::custom(format!("seq_ack out of range: {n}"))),
    }
}

/// A field that is `true` "if present as null". When the field is absent, `default` makes it `false`.
///
/// Used as `#[serde(default, with = "crate::serde_helpers::null_flag")]`.
pub(crate) mod null_flag {
    use serde::{Deserialize, Deserializer, Serializer};

    pub fn deserialize<'de, D: Deserializer<'de>>(deserializer: D) -> Result<bool, D::Error> {
        // The value is null. The presence of the field itself means `true`
        Option::<()>::deserialize(deserializer).map(|_| true)
    }

    #[expect(clippy::trivially_copy_pass_by_ref, reason = "serde's with passes &T")]
    pub fn serialize<S: Serializer>(_: &bool, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_none()
    }
}

/// Reads a list of IDs from either an array or a comma-separated string.
///
/// In the spec, `include_roles` (guild prune) and `role_ids` (invites) accept, besides an array of IDs,
/// a comma-separated string (when sent as `multipart/form-data`). Written out as an array.
/// Used as `#[serde(default, with = "crate::serde_helpers::id_list")]`.
pub(crate) mod id_list {
    use std::fmt;
    use std::marker::PhantomData;

    use serde::de::{self, SeqAccess, Visitor};
    use serde::{Deserializer, Serialize, Serializer};

    use crate::id::Id;

    #[expect(clippy::ref_option, reason = "serde's with passes &T")]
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
