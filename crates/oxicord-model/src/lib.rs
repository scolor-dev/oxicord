//! Discord API types.
//!
//! # Responsibilities
//! - Types shared by the Gateway and REST (Snowflake, User, Guild, Channel, Message,
//!   Interaction, `ApplicationCommand`, `VoiceState`, presence, and so on) and their (de)serialization.
//! - Types for the JSON payload (`d`) exchanged over the Gateway: what is sent (Identify and so on),
//!   received events ([`DispatchEvent`]), opcodes, close codes, and Intents.
//! - Types for the payloads exchanged over the Voice Gateway (sent, received, and DAVE binary
//!   messages), opcodes, close codes, and encryption modes.
//! - Types for the payloads of Webhook Events (events Discord delivers over HTTP) ([`WebhookEvent`]).
//! - Values that need the same handling on both sides (normalizing and redacting tokens and secret
//!   strings. `Token` / `BearerToken` are stored normalized; other secret strings keep the value as is).
//!
//! # Out of scope
//! - Communication. This crate does no I/O at all.
//! - Holding state or caching.
//! - Transport envelopes (the Gateway's `{ op, d, s, t }`, the Voice Gateway's `{ op, d, seq }`,
//!   REST error bodies, and so on). Those belong to oxicord-gateway / oxicord-voice / oxicord-rest respectively.
//! - Verifying signatures of what arrives over HTTP (the job of oxicord-webhook-server).
//!
//! # How optional fields are written
//! Distinguishes, as the official tables do, between "may be omitted (`?` on the name)" and
//! "may be null (`?` on the type)".
//!
//! Received types (what Discord sends):
//! - Do not put `#[serde(default)]` on an `Option`. serde makes it `None` both when the field is
//!   missing and when it is null.
//! - Put `skip_serializing_if = "Option::is_none"` on the `Option` of a field that may be omitted (`?`).
//!   Do not put it on a field that is always present and may only be null (`None` is written as null).
//!   This lets what was read be written back in the official shape (checked by tests/coverage).
//! - Put `#[serde(default)]` on bools and numbers that Discord sometimes omits entirely
//!   (they become `false` / 0). Without it, decoding fails when the field is omitted.
//!   For fields treated as `true` when omitted (such as an emoji's `available`), use
//!   `#[serde(default = "crate::serde_helpers::default_true")]`.
//! - Arrays that Discord sometimes omits become empty via `#[serde(default)]`.
//! - Bools and arrays marked `?` in the official tables additionally get `skip_serializing_if`
//!   (`crate::serde_helpers::is_false` / `Vec::is_empty`). Always-present fields only get `default`.
//!
//! Sent types (request bodies: `Create*` / `Edit*` and so on):
//! - Every field that may be left out is an `Option` (arrays too, as `Option<Vec<_>>`) with
//!   `skip_serializing_if = "Option::is_none"`, so fields not set are not sent. Fields that are
//!   always sent are not `Option` (such as `AddGuildMember::access_token`. Such types cannot
//!   implement `Default`, so they provide a `new` that takes the always-sent fields).
//! - Fields that distinguish "leave unchanged (do not send)" from "clear (null)" use [`Nullable`].
//!   As an exception, some fields are always sent and send `None` as null
//!   (`EditVoiceChannelStatus::status`. It is never omitted, so it is not [`Nullable`]).
//!
//! Other conventions:
//! - Helper functions passed to serde live in `serde_helpers` and are referenced as `crate::serde_helpers::x`.
//! - The catch-all for unknown fields (`#[serde(flatten)]`) is named `other`. When kept as JSON,
//!   its type is `Map<String, Value>`.
//! - When a Gateway event adds fields to a REST type, add them to the original type as fields that
//!   may be omitted, instead of creating a wrapper type with `#[serde(flatten)]`. Wrapping would
//!   make it impossible to detect fields that were missed while reading.

#![doc(
    html_logo_url = "https://raw.githubusercontent.com/scolor-dev/oxicord/main/assets/oxicord.svg",
    html_favicon_url = "https://raw.githubusercontent.com/scolor-dev/oxicord/main/assets/oxicord.svg"
)]

// Compiles the examples in the README files as doctests.
#[cfg(doctest)]
#[doc = include_str!("../README.md")]
#[doc = include_str!("../README.ja.md")]
struct ReadmeDoctests;

#[macro_use]
mod macros;

mod admin;
mod application;
mod channel;
mod emoji;
mod gateway;
mod guild;
mod id;
mod interaction;
mod locale;
mod member;
mod message;
mod nullable;
mod permissions;
mod role;
mod search;
mod select;
mod serde_helpers;
mod sticker;
mod timestamp;
mod token;
mod user;
mod voice;
mod voice_gateway;
mod webhook_event;

#[cfg(test)]
mod test_util;

pub use admin::*;
pub use application::*;
pub use channel::{
    AddGroupDmRecipient, AutoArchiveDuration, Channel, ChannelFlags, ChannelPosition, ChannelType,
    CreateGuildChannel, CreatePrivateChannel, CreateThread, DefaultReaction, EditChannel,
    EditChannelPermissions, EditVoiceChannelStatus, ForumLayout, ForumSortOrder, ForumTag,
    PermissionOverwrite, PermissionOverwriteType, ThreadMember, ThreadMetadata,
    ThreadSearchTagSetting, VideoQualityMode,
};
pub use emoji::{ApplicationEmojis, CreateEmoji, EditEmoji, Emoji, PartialEmoji};
pub use gateway::*;
pub use guild::{
    AfkTimeout, CurrentUserGuild, DefaultMessageNotificationLevel, EditGuild,
    ExplicitContentFilterLevel, Guild, GuildFeature, GuildPreview, IncidentsData, MfaLevel,
    NsfwLevel, PremiumTier, SystemChannelFlags, VerificationLevel,
};
pub use id::*;
pub use interaction::*;
pub use locale::Locale;
pub use macros::Known;
pub use member::{
    AddGuildMember, EditCurrentMember, EditCurrentUserNick, EditMember, Member, MemberFlags,
};
pub use message::*;
pub use nullable::Nullable;
pub use permissions::{ComputedPermissions, Permissions};
pub use role::{EditRole, Role, RoleColors, RoleFlags, RoleTags, UpdateRolePosition};
pub use search::{SortingMode, SortingOrder, ThreadSortingMode};
pub use select::{SelectDefaultValue, SelectDefaultValueType};
pub use sticker::{
    CreateSticker, EditSticker, Sticker, StickerFormatType, StickerPack, StickerPacks, StickerType,
};
pub use timestamp::Timestamp;
pub use token::{BearerToken, Token, VoiceSessionId, VoiceToken};
pub use user::{
    AvatarDecorationData, Collectibles, EditCurrentUser, Nameplate, NameplatePalette, PremiumType,
    PrimaryGuild, User, UserFlags,
};
pub use voice::{EditVoiceState, VoiceState};
pub use voice_gateway::*;
pub use webhook_event::{
    ApplicationAuthorized, ApplicationDeauthorized, GameDirectMessage, LobbyMessageDelete,
    WebhookEvent, WebhookEventBody, WebhookEventPayload, WebhookPayloadType,
};
