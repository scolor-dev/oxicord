//! 列挙とフラグを定義するマクロ。
//!
//! Discord は値の種類 (チャンネルの種類、監査ログの操作の種類など) をあとから足す。
//! 知らない値が届いてもデコードに失敗しないよう、列挙はすべて `Unknown` を持ち、
//! フラグは知らないビットも捨てずに持つ。

/// 値がこの crate の知っているものか。知らない値 (Discord が新しく足したもの) なら `false`。
pub trait Known {
    /// 知っている値なら `true`。フラグでは、知らないビットが 1 つもなければ `true`。
    fn is_known(&self) -> bool;
}

/// JSON では数値で表す列挙。知らない値は `Unknown(数値)` になる。
///
/// ```
/// oxicord_model::int_enum! {
///     /// 例の種類。
///     pub enum Example: u8 {
///         /// 1 つ目。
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
            /// まだ知らない値。受け取った値をそのまま持つ。
            Unknown($repr),
        }

        impl $name {
            /// この crate が知っている値の一覧 (`Unknown` は含まない)。
            #[allow(dead_code, reason = "使わない列挙もある (マクロの展開ごとに変わる)")]
            pub const VALUES: &'static [$repr] = &[ $( $value, )* ];

            /// JSON での値。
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

/// JSON では文字列で表す列挙。知らない値は `Unknown(文字列)` になる。
///
/// ```
/// oxicord_model::str_enum! {
///     /// 例の種類。
///     pub enum Example {
///         /// 1 つ目。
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
            /// まだ知らない値。受け取った値をそのまま持つ。
            Unknown(::std::string::String),
        }

        impl $name {
            /// この crate が知っている値の一覧 (`Unknown` は含まない)。
            #[allow(dead_code, reason = "使わない列挙もある (マクロの展開ごとに変わる)")]
            pub const VALUES: &'static [&'static str] = &[ $( $value, )* ];

            /// JSON での値。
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

/// ビットフラグ。知らないビットも捨てずに持つ。
///
/// JSON での形は 2 通り。権限のように文字列で届くものは `as string` を付ける
/// (書き出すときは文字列。読むときは数値も受け付ける)。
///
/// ```
/// oxicord_model::flags! {
///     /// 例のフラグ (JSON では数値)。
///     pub struct ExampleFlags: u64 {
///         const A = 1 << 0;
///         const B = 1 << 1;
///     }
/// }
/// oxicord_model::flags! {
///     /// 例のフラグ (JSON では文字列)。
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
            reason = "ビットの書き方と使う定数は、マクロの展開ごとに変わる"
        )]
        impl $name {
            $( $(#[$fmeta])* pub const $flag: Self = Self($value); )*

            const NAMES: &'static [(&'static str, $repr)] = &[ $( (stringify!($flag), $value), )* ];

            /// どのビットも立っていない。
            #[must_use]
            pub const fn empty() -> Self {
                Self(0)
            }

            /// 生のビット列から作る (知らないビットもそのまま持つ)。
            #[must_use]
            pub const fn from_bits(bits: $repr) -> Self {
                Self(bits)
            }

            /// 生のビット列 (知らないビットも含む)。
            #[must_use]
            pub const fn bits(self) -> $repr {
                self.0
            }

            /// `other` のビットがすべて立っているか。
            #[must_use]
            pub const fn contains(self, other: Self) -> bool {
                self.0 & other.0 == other.0
            }

            /// `other` のビットのどれかが立っているか。
            #[must_use]
            pub const fn intersects(self, other: Self) -> bool {
                self.0 & other.0 != 0
            }

            /// どのビットも立っていないか。
            #[must_use]
            pub const fn is_empty(self) -> bool {
                self.0 == 0
            }

            /// この crate が名前を知らないビット。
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

            /// `other` のビットを立てる。
            pub fn insert(&mut self, other: Self) {
                self.0 |= other.0;
            }

            /// `other` のビットを下ろす。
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

        // Discord は文字列で送るが、仕様ではリクエストの値を数値で書いているものもあるので、数値も読む
        impl<'de> ::serde::Deserialize<'de> for $name {
            fn deserialize<D: ::serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
                struct BitsVisitor;

                #[allow(
                    clippy::useless_conversion,
                    clippy::unnecessary_fallible_conversions,
                    reason = "`$repr` が u64 のときだけ変換が要らなくなる"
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

/// 秘密の文字列 (トークンなど) の newtype。
///
/// JSON ではただの文字列。ログに出さないよう Debug は伏せ字にし、Display は実装しない。
/// 中身が要るとき (送るときなど) だけ `expose` で取り出す。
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
            /// 中身の文字列から作る。
            #[must_use]
            pub fn new(value: impl Into<::std::string::String>) -> Self {
                Self(value.into())
            }

            /// 中身そのもの。送るときだけ使い、ログには出さない。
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
        // 数値でも読める (書き出すときは文字列)
        let n: StrBits = serde_json::from_str("1099511627776").unwrap();
        assert_eq!(n, f);
        assert!(serde_json::from_str::<StrBits>(r#""abc""#).is_err());
        assert!(serde_json::from_str::<StrBits>("-1").is_err());
    }
}
