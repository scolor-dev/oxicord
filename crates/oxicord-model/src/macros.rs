//! Macros that define enums and flags.
//!
//! Discord adds new kinds of values later (channel types, audit log action types, and so on).
//! So that decoding does not fail when an unknown value arrives, every enum has `Unknown`,
//! and flags keep unknown bits instead of discarding them.

/// Whether a value is known to this crate. `false` for an unknown value (one Discord added later).
pub trait Known {
    /// `true` for a known value. For flags, `true` if there are no unknown bits.
    fn is_known(&self) -> bool;
}

/// An enum represented as a number in JSON. Unknown values become `Unknown(number)`.
///
/// ```
/// oxicord_model::int_enum! {
///     /// An example kind.
///     pub enum Example: u8 {
///         /// The first one.
///         First = 0,
///         Second = 1,
///     }
/// }
/// ```
#[macro_export]
macro_rules! int_enum {
    (
        $(#[$meta:meta])*
        $vis:vis enum $name:ident: $repr:ty {
            $( $(#[$vmeta:meta])* $variant:ident = $value:literal ),* $(,)?
        }
    ) => {
        $(#[$meta])*
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
        #[non_exhaustive]
        $vis enum $name {
            $( $(#[$vmeta])* $variant, )*
            /// A value not known yet. Holds the received value as is.
            Unknown($repr),
        }

        impl $name {
            /// The values known to this crate (`Unknown` is not included).
            #[allow(dead_code, reason = "some enums do not use it (varies per macro expansion)")]
            pub const VALUES: &'static [$repr] = &[ $( $value, )* ];

            /// The value in JSON.
            #[must_use]
            pub const fn value(self) -> $repr {
                match self {
                    $( Self::$variant => $value, )*
                    Self::Unknown(other) => other,
                }
            }
        }

        impl ::core::convert::From<$repr> for $name {
            fn from(value: $repr) -> Self {
                match value {
                    $( $value => Self::$variant, )*
                    other => Self::Unknown(other),
                }
            }
        }

        impl ::core::convert::From<$name> for $repr {
            fn from(value: $name) -> Self {
                value.value()
            }
        }

        impl $crate::Known for $name {
            fn is_known(&self) -> bool {
                !matches!(self, Self::Unknown(_))
            }
        }

        impl ::serde::Serialize for $name {
            fn serialize<S: ::serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
                ::serde::Serialize::serialize(&self.value(), serializer)
            }
        }

        impl<'de> ::serde::Deserialize<'de> for $name {
            fn deserialize<D: ::serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
                <$repr as ::serde::Deserialize>::deserialize(deserializer).map(Self::from)
            }
        }
    };
}

/// An enum represented as a string in JSON. Unknown values become `Unknown(string)`.
///
/// ```
/// oxicord_model::str_enum! {
///     /// An example kind.
///     pub enum Example {
///         /// The first one.
///         First = "first",
///         Second = "second",
///     }
/// }
/// ```
#[macro_export]
macro_rules! str_enum {
    (
        $(#[$meta:meta])*
        $vis:vis enum $name:ident {
            $( $(#[$vmeta:meta])* $variant:ident = $value:literal ),* $(,)?
        }
    ) => {
        $(#[$meta])*
        #[derive(Debug, Clone, PartialEq, Eq, Hash)]
        #[non_exhaustive]
        $vis enum $name {
            $( $(#[$vmeta])* $variant, )*
            /// A value not known yet. Holds the received value as is.
            Unknown(::std::string::String),
        }

        impl $name {
            /// The values known to this crate (`Unknown` is not included).
            #[allow(dead_code, reason = "some enums do not use it (varies per macro expansion)")]
            pub const VALUES: &'static [&'static str] = &[ $( $value, )* ];

            /// The value in JSON.
            #[must_use]
            pub fn as_str(&self) -> &str {
                match self {
                    $( Self::$variant => $value, )*
                    Self::Unknown(other) => other,
                }
            }
        }

        impl ::core::convert::From<&str> for $name {
            fn from(value: &str) -> Self {
                match value {
                    $( $value => Self::$variant, )*
                    other => Self::Unknown(other.to_owned()),
                }
            }
        }

        impl $crate::Known for $name {
            fn is_known(&self) -> bool {
                !matches!(self, Self::Unknown(_))
            }
        }

        impl ::serde::Serialize for $name {
            fn serialize<S: ::serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
                serializer.serialize_str(self.as_str())
            }
        }

        impl<'de> ::serde::Deserialize<'de> for $name {
            fn deserialize<D: ::serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
                let value = <::std::borrow::Cow<'de, str> as ::serde::Deserialize>::deserialize(deserializer)?;
                Ok(Self::from(value.as_ref()))
            }
        }
    };
}

/// Bit flags. Unknown bits are kept instead of discarded.
///
/// There are two JSON forms. Flags that arrive as strings, like permissions, take `as string`
/// (written as a string; numbers are also accepted when read).
///
/// ```
/// oxicord_model::flags! {
///     /// Example flags (a number in JSON).
///     pub struct ExampleFlags: u64 {
///         const A = 1 << 0;
///         const B = 1 << 1;
///     }
/// }
/// oxicord_model::flags! {
///     /// Example flags (a string in JSON).
///     pub struct ExampleStringFlags: u64 as string {
///         const A = 1 << 0;
///     }
/// }
/// ```
#[macro_export]
macro_rules! flags {
    (
        $(#[$meta:meta])*
        $vis:vis struct $name:ident: $repr:ty $(as $string:ident)? {
            $( $(#[$fmeta:meta])* const $flag:ident = $value:expr; )*
        }
    ) => {
        $(#[$meta])*
        #[derive(Clone, Copy, PartialEq, Eq, Hash, Default)]
        $vis struct $name($repr);

        #[allow(
            clippy::unreadable_literal,
            dead_code,
            reason = "how bits are written and which constants are used vary per macro expansion"
        )]
        impl $name {
            $( $(#[$fmeta])* pub const $flag: Self = Self($value); )*

            const NAMES: &'static [(&'static str, $repr)] = &[ $( (stringify!($flag), $value), )* ];

            /// No bits set.
            #[must_use]
            pub const fn empty() -> Self {
                Self(0)
            }

            /// Creates flags from raw bits (unknown bits are kept as is).
            #[must_use]
            pub const fn from_bits(bits: $repr) -> Self {
                Self(bits)
            }

            /// The raw bits (including unknown bits).
            #[must_use]
            pub const fn bits(self) -> $repr {
                self.0
            }

            /// Whether all bits of `other` are set.
            #[must_use]
            pub const fn contains(self, other: Self) -> bool {
                self.0 & other.0 == other.0
            }

            /// Whether any bit of `other` is set.
            #[must_use]
            pub const fn intersects(self, other: Self) -> bool {
                self.0 & other.0 != 0
            }

            /// Whether no bits are set.
            #[must_use]
            pub const fn is_empty(self) -> bool {
                self.0 == 0
            }

            /// The bits whose names are not known to this crate.
            #[must_use]
            pub const fn unknown_bits(self) -> $repr {
                let mut known: $repr = 0;
                let mut i = 0;
                while i < Self::NAMES.len() {
                    known |= Self::NAMES[i].1;
                    i += 1;
                }
                self.0 & !known
            }

            /// Sets the bits of `other`.
            pub fn insert(&mut self, other: Self) {
                self.0 |= other.0;
            }

            /// Clears the bits of `other`.
            pub fn remove(&mut self, other: Self) {
                self.0 &= !other.0;
            }
        }

        impl $crate::Known for $name {
            fn is_known(&self) -> bool {
                self.unknown_bits() == 0
            }
        }

        impl ::core::ops::BitOr for $name {
            type Output = Self;
            fn bitor(self, rhs: Self) -> Self {
                Self(self.0 | rhs.0)
            }
        }

        impl ::core::ops::BitOrAssign for $name {
            fn bitor_assign(&mut self, rhs: Self) {
                self.0 |= rhs.0;
            }
        }

        impl ::core::ops::BitAnd for $name {
            type Output = Self;
            fn bitand(self, rhs: Self) -> Self {
                Self(self.0 & rhs.0)
            }
        }

        impl ::core::ops::Not for $name {
            type Output = Self;
            fn not(self) -> Self {
                Self(!self.0)
            }
        }

        impl ::core::fmt::Debug for $name {
            fn fmt(&self, f: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
                let mut set = f.debug_set();
                for (name, bit) in Self::NAMES {
                    if *bit != 0 && self.0 & bit == *bit {
                        set.entry(&format_args!("{name}"));
                    }
                }
                let unknown = self.unknown_bits();
                if unknown != 0 {
                    set.entry(&format_args!("{unknown:#x}"));
                }
                set.finish()
            }
        }

        $crate::flags!(@serde $name [$repr] $($string)?);
    };

    (@serde $name:ident [$repr:ty]) => {
        impl ::serde::Serialize for $name {
            fn serialize<S: ::serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
                ::serde::Serialize::serialize(&self.0, serializer)
            }
        }

        impl<'de> ::serde::Deserialize<'de> for $name {
            fn deserialize<D: ::serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
                <$repr as ::serde::Deserialize>::deserialize(deserializer).map(Self)
            }
        }
    };

    (@serde $name:ident [$repr:ty] string) => {
        impl ::serde::Serialize for $name {
            fn serialize<S: ::serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
                serializer.collect_str(&self.0)
            }
        }

        // Discord sends strings, but the spec writes some request values as numbers, so numbers are read too
        impl<'de> ::serde::Deserialize<'de> for $name {
            fn deserialize<D: ::serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
                struct BitsVisitor;

                #[allow(
                    clippy::useless_conversion,
                    clippy::unnecessary_fallible_conversions,
                    reason = "no conversion is needed only when `$repr` is u64"
                )]
                impl ::serde::de::Visitor<'_> for BitsVisitor {
                    type Value = $name;

                    fn expecting(&self, f: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
                        f.write_str("a bit set as a string or integer")
                    }

                    fn visit_str<E: ::serde::de::Error>(self, v: &str) -> Result<$name, E> {
                        v.parse::<$repr>().map($name).map_err(E::custom)
                    }

                    fn visit_u64<E: ::serde::de::Error>(self, v: u64) -> Result<$name, E> {
                        <$repr>::try_from(v).map($name).map_err(E::custom)
                    }

                    fn visit_i64<E: ::serde::de::Error>(self, v: i64) -> Result<$name, E> {
                        <$repr>::try_from(v).map($name).map_err(E::custom)
                    }
                }

                deserializer.deserialize_any(BitsVisitor)
            }
        }
    };
}

/// A newtype for a secret string (a token and so on).
///
/// A plain string in JSON. To keep it out of logs, Debug is redacted and Display is not implemented.
/// Use `expose` only when the contents are needed (such as when sending).
macro_rules! secret_string {
    (
        $(#[$meta:meta])*
        $vis:vis struct $name:ident;
    ) => {
        $(#[$meta])*
        #[derive(Clone, PartialEq, Eq, Hash, ::serde::Serialize, ::serde::Deserialize)]
        #[serde(transparent)]
        $vis struct $name(::std::string::String);

        impl $name {
            /// Creates it from the string contents.
            #[must_use]
            pub fn new(value: impl Into<::std::string::String>) -> Self {
                Self(value.into())
            }

            /// The contents themselves. Use only when sending; never log them.
            #[must_use]
            pub fn expose(&self) -> &str {
                &self.0
            }
        }

        impl ::core::fmt::Debug for $name {
            fn fmt(&self, f: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
                f.write_str(concat!(stringify!($name), "(<redacted>)"))
            }
        }

        impl ::core::convert::From<&str> for $name {
            fn from(value: &str) -> Self {
                Self::new(value)
            }
        }

        impl ::core::convert::From<::std::string::String> for $name {
            fn from(value: ::std::string::String) -> Self {
                Self::new(value)
            }
        }
    };
}

#[cfg(test)]
mod tests {
    use crate::Known;

    int_enum! {
        enum Kind: u8 {
            A = 0,
            B = 5,
        }
    }

    str_enum! {
        enum Word {
            Hello = "HELLO",
        }
    }

    flags! {
        struct Bits: u64 {
            const X = 1 << 0;
            const Y = 1 << 3;
        }
    }

    flags! {
        struct StrBits: u64 as string {
            const X = 1 << 40;
        }
    }

    #[test]
    fn round_trips_int_enum_and_keeps_unknown() {
        let b: Kind = serde_json::from_str("5").unwrap();
        assert_eq!(b, Kind::B);
        assert!(b.is_known());
        assert_eq!(serde_json::to_string(&b).unwrap(), "5");
        let u: Kind = serde_json::from_str("9").unwrap();
        assert_eq!(u, Kind::Unknown(9));
        assert!(!u.is_known());
        assert_eq!(serde_json::to_string(&u).unwrap(), "9");
    }

    #[test]
    fn round_trips_str_enum_and_keeps_unknown() {
        let w: Word = serde_json::from_str(r#""HELLO""#).unwrap();
        assert_eq!(w, Word::Hello);
        let u: Word = serde_json::from_str(r#""NEW_THING""#).unwrap();
        assert_eq!(u, Word::Unknown("NEW_THING".into()));
        assert_eq!(serde_json::to_string(&u).unwrap(), r#""NEW_THING""#);
    }

    #[test]
    fn keeps_unknown_flag_bits() {
        let f: Bits = serde_json::from_str("13").unwrap();
        assert!(f.contains(Bits::X | Bits::Y));
        assert_eq!(f.unknown_bits(), 4);
        assert!(!f.is_known());
        assert_eq!(format!("{f:?}"), "{X, Y, 0x4}");
        assert_eq!(serde_json::to_string(&f).unwrap(), "13");
    }

    #[test]
    fn encodes_string_flags_as_strings() {
        let f: StrBits = serde_json::from_str(r#""1099511627776""#).unwrap();
        assert!(f.contains(StrBits::X));
        assert_eq!(serde_json::to_string(&f).unwrap(), r#""1099511627776""#);
        // Numbers can be read too (written out as a string)
        let n: StrBits = serde_json::from_str("1099511627776").unwrap();
        assert_eq!(n, f);
        assert!(serde_json::from_str::<StrBits>(r#""abc""#).is_err());
        assert!(serde_json::from_str::<StrBits>("-1").is_err());
    }
}
