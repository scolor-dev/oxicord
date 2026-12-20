//! Discord の Snowflake ID。
//!
//! 何の ID かを型で区別する ([`GuildId`], [`ChannelId`], [`UserId`] など)。
//! `guild_id` に `channel_id` を渡すような取り違えは、コンパイルの時点で分かる。
//!
//! ```compile_fail
//! use discord_model::{ChannelId, GuildId};
//!
//! fn leave(guild: GuildId) {}
//! leave(ChannelId::new(1)); // 型が違うのでコンパイルできない
//! ```
//!
//! ID の種類を足すときは、[`marker`] に目印の型を 1 つ足し、下に別名を 1 行足す。

use std::cmp::Ordering;
use std::fmt;
use std::hash::{Hash, Hasher};
use std::marker::PhantomData;
use std::num::ParseIntError;
use std::str::FromStr;

use serde::de::{self, Visitor};
use serde::{Deserialize, Deserializer, Serialize, Serializer};

/// ID の種類を表す目印。値は持たない。
pub mod marker {
    /// 目印の型が持つ名前 (Debug に出す)。
    pub trait Marker {
        const NAME: &'static str;
    }

    macro_rules! markers {
        ($($name:ident => $label:literal),* $(,)?) => {$(
            #[doc = concat!("[`", $label, "`](crate::", $label, ") の目印。")]
            #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
            pub enum $name {}

            impl Marker for $name {
                const NAME: &'static str = $label;
            }
        )*};
    }

    markers! {
        Application => "ApplicationId",
        Channel => "ChannelId",
        Guild => "GuildId",
        Message => "MessageId",
        User => "UserId",
    }
}

pub type ApplicationId = Id<marker::Application>;
pub type ChannelId = Id<marker::Channel>;
pub type GuildId = Id<marker::Guild>;
pub type MessageId = Id<marker::Message>;
pub type UserId = Id<marker::User>;

/// Snowflake ID。`T` は何の ID かを表す目印 ([`marker`])。
///
/// JSON では文字列で届くが、内部では u64 で持つ。数値で届いても読める。
pub struct Id<T> {
    value: u64,
    // fn() -> T にしておくと、T によって Send / Sync などが変わらない
    _marker: PhantomData<fn() -> T>,
}

impl<T> Id<T> {
    #[must_use]
    pub const fn new(value: u64) -> Self {
        Self {
            value,
            _marker: PhantomData,
        }
    }

    #[must_use]
    pub const fn get(self) -> u64 {
        self.value
    }

    /// 別の種類の ID として扱う。
    ///
    /// Discord には同じ値を別の意味で使うものがある (サーバーの ID と、その
    /// サーバーの @everyone ロールの ID など)。そういうときだけ明示的に使う。
    #[must_use]
    pub const fn cast<U>(self) -> Id<U> {
        Id::new(self.value)
    }
}

// derive は T にも Clone などを求めてしまうので、手で書く (中身は u64 だけ)

impl<T> Clone for Id<T> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<T> Copy for Id<T> {}

impl<T> PartialEq for Id<T> {
    fn eq(&self, other: &Self) -> bool {
        self.value == other.value
    }
}

impl<T> Eq for Id<T> {}

impl<T> PartialOrd for Id<T> {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl<T> Ord for Id<T> {
    fn cmp(&self, other: &Self) -> Ordering {
        self.value.cmp(&other.value)
    }
}

impl<T> Hash for Id<T> {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.value.hash(state);
    }
}

impl<T> fmt::Display for Id<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.value.fmt(f)
    }
}

impl<T: marker::Marker> fmt::Debug for Id<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}({})", T::NAME, self.value)
    }
}

impl<T> FromStr for Id<T> {
    type Err = ParseIntError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        s.parse().map(Self::new)
    }
}

impl<T> Serialize for Id<T> {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.collect_str(&self.value)
    }
}

impl<'de, T> Deserialize<'de> for Id<T> {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct IdVisitor<T>(PhantomData<fn() -> T>);

        impl<T> Visitor<'_> for IdVisitor<T> {
            type Value = Id<T>;

            fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str("a snowflake as a string or integer")
            }

            fn visit_str<E: de::Error>(self, v: &str) -> Result<Id<T>, E> {
                v.parse().map_err(E::custom)
            }

            fn visit_u64<E: de::Error>(self, v: u64) -> Result<Id<T>, E> {
                Ok(Id::new(v))
            }
        }

        deserializer.deserialize_any(IdVisitor(PhantomData))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn deserializes_string_and_number() {
        let a: GuildId = serde_json::from_str(r#""175928847299117063""#).unwrap();
        let b: GuildId = serde_json::from_str("175928847299117063").unwrap();
        assert_eq!(a, GuildId::new(175928847299117063));
        assert_eq!(a, b);
        assert!(serde_json::from_str::<GuildId>(r#""abc""#).is_err());
    }

    #[test]
    fn serializes_as_string() {
        assert_eq!(serde_json::to_string(&UserId::new(42)).unwrap(), r#""42""#);
    }

    #[test]
    fn shows_its_kind_in_debug_only() {
        assert_eq!(format!("{:?}", ChannelId::new(7)), "ChannelId(7)");
        assert_eq!(ChannelId::new(7).to_string(), "7");
    }

    #[test]
    fn parses_and_casts() {
        let guild: GuildId = "99".parse().unwrap();
        assert_eq!(guild.get(), 99);
        let as_channel: ChannelId = guild.cast();
        assert_eq!(as_channel.get(), 99);
    }
}
