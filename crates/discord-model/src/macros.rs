//! 列挙を定義するマクロ。
//!
//! Discord は値の種類 (チャンネルの種類、監査ログの操作の種類など) をあとから足す。
//! 知らない値が届いてもデコードに失敗しないよう、列挙はすべて `Unknown` を持つ。

/// 値がこの crate の知っているものか。知らない値 (Discord が新しく足したもの) なら false。
pub trait Known {
    fn is_known(&self) -> bool;
}

/// JSON では数値で表す列挙。知らない値は `Unknown(数値)` になる。
///
/// ```
/// discord_model::int_enum! {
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
        $vis enum $name {
            $( $(#[$vmeta])* $variant, )*
            /// まだ知らない値。受け取った値をそのまま持つ。
            Unknown($repr),
        }

        impl $name {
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

#[cfg(test)]
mod tests {
    use crate::Known;

    int_enum! {
        enum Kind: u8 {
            A = 0,
            B = 5,
        }
    }

    #[test]
    fn int_enum_round_trips_and_keeps_unknown() {
        let b: Kind = serde_json::from_str("5").unwrap();
        assert_eq!(b, Kind::B);
        assert!(b.is_known());
        assert_eq!(serde_json::to_string(&b).unwrap(), "5");
        let u: Kind = serde_json::from_str("9").unwrap();
        assert_eq!(u, Kind::Unknown(9));
        assert!(!u.is_known());
        assert_eq!(serde_json::to_string(&u).unwrap(), "9");
    }
}
