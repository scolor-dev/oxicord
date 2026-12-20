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

use crate::Timestamp;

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
        Attachment => "AttachmentId",
        AuditLogEntry => "AuditLogEntryId",
        AutoModerationRule => "AutoModerationRuleId",
        Channel => "ChannelId",
        Command => "CommandId",
        CommandPermission => "CommandPermissionId",
        Emoji => "EmojiId",
        Entitlement => "EntitlementId",
        ForumTag => "ForumTagId",
        Generic => "GenericId",
        Guild => "GuildId",
        Integration => "IntegrationId",
        Interaction => "InteractionId",
        JoinRequest => "JoinRequestId",
        Lobby => "LobbyId",
        Message => "MessageId",
        OAuth2Application => "OAuth2ApplicationId",
        OnboardingPrompt => "OnboardingPromptId",
        OnboardingPromptOption => "OnboardingPromptOptionId",
        Role => "RoleId",
        ScheduledEvent => "ScheduledEventId",
        ScheduledEventException => "ScheduledEventExceptionId",
        Sku => "SkuId",
        SoundboardSound => "SoundboardSoundId",
        StageInstance => "StageInstanceId",
        Sticker => "StickerId",
        StickerPack => "StickerPackId",
        Subscription => "SubscriptionId",
        Team => "TeamId",
        User => "UserId",
        Webhook => "WebhookId",
    }
}

pub type ApplicationId = Id<marker::Application>;
pub type AttachmentId = Id<marker::Attachment>;
pub type AuditLogEntryId = Id<marker::AuditLogEntry>;
pub type AutoModerationRuleId = Id<marker::AutoModerationRule>;
pub type ChannelId = Id<marker::Channel>;
pub type CommandId = Id<marker::Command>;
/// コマンドの権限の対象 (ロール・ユーザー・チャンネルのどれか、またはサーバー全体)。
pub type CommandPermissionId = Id<marker::CommandPermission>;
pub type EmojiId = Id<marker::Emoji>;
pub type EntitlementId = Id<marker::Entitlement>;
/// フォーラム・メディアチャンネルのタグ。
pub type ForumTagId = Id<marker::ForumTag>;
/// 何の ID かが文脈で変わるもの (権限の上書きの対象、監査ログの対象など)。
/// 使うときに [`Id::cast`] で決まった種類にする。
pub type GenericId = Id<marker::Generic>;
pub type GuildId = Id<marker::Guild>;
pub type IntegrationId = Id<marker::Integration>;
pub type InteractionId = Id<marker::Interaction>;
/// サーバーへの参加申請。
pub type JoinRequestId = Id<marker::JoinRequest>;
pub type LobbyId = Id<marker::Lobby>;
pub type MessageId = Id<marker::Message>;
pub type OAuth2ApplicationId = Id<marker::OAuth2Application>;
/// オンボーディングの質問。
pub type OnboardingPromptId = Id<marker::OnboardingPrompt>;
/// オンボーディングの質問の選択肢。
pub type OnboardingPromptOptionId = Id<marker::OnboardingPromptOption>;
pub type RoleId = Id<marker::Role>;
pub type ScheduledEventId = Id<marker::ScheduledEvent>;
pub type ScheduledEventExceptionId = Id<marker::ScheduledEventException>;
pub type SkuId = Id<marker::Sku>;
pub type SoundboardSoundId = Id<marker::SoundboardSound>;
pub type StageInstanceId = Id<marker::StageInstance>;
pub type StickerId = Id<marker::Sticker>;
pub type StickerPackId = Id<marker::StickerPack>;
pub type SubscriptionId = Id<marker::Subscription>;
pub type TeamId = Id<marker::Team>;
pub type UserId = Id<marker::User>;
pub type WebhookId = Id<marker::Webhook>;

/// Discord の紀元 (2015-01-01T00:00:00Z) の Unix 時刻 (ミリ秒)。
pub const DISCORD_EPOCH_MILLIS: u64 = 1_420_070_400_000;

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

    /// 作られた時刻 (Unix 時刻のミリ秒)。Snowflake の上位 42 ビットは Discord の紀元 (2015 年) からのミリ秒。
    #[must_use]
    pub const fn created_at_millis(self) -> u64 {
        (self.value >> 22) + DISCORD_EPOCH_MILLIS
    }

    /// 作られた時刻。
    #[must_use]
    pub fn created_at(self) -> Timestamp {
        // 上位 42 ビット + 紀元なので i64 に必ず収まり、時刻の範囲にも収まる
        let millis = i64::try_from(self.created_at_millis()).unwrap_or(i64::MAX);
        Timestamp::from_unix_millis(millis).expect("snowflake time is always in range")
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
    fn knows_when_it_was_made() {
        // 公式ドキュメントの例 (175928847299117063 は 2016-04-30T11:18:25.796Z)
        let id = UserId::new(175928847299117063);
        assert_eq!(id.created_at_millis(), 1_462_015_105_796);
        assert_eq!(id.created_at().unix_millis(), 1_462_015_105_796);
    }

    #[test]
    fn parses_and_casts() {
        let guild: GuildId = "99".parse().unwrap();
        assert_eq!(guild.get(), 99);
        let as_channel: ChannelId = guild.cast();
        assert_eq!(as_channel.get(), 99);
    }
}
