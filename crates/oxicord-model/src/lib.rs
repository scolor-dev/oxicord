//! Discord API の型。
//!
//! # 責務
//! - Gateway と REST で共通に使う型 (Snowflake, User, Guild, Channel, Message,
//!   Interaction, `ApplicationCommand`, `VoiceState`, プレゼンスなど) と、その (デ)シリアライズ。
//! - Gateway でやり取りする JSON の中身 (`d`) の型: 送るもの (Identify など)、受け取る
//!   イベント ([`DispatchEvent`])、op コード・close code・Intents。
//! - Voice Gateway でやり取りする中身の型 (送るもの・受け取るもの・DAVE のバイナリの
//!   メッセージ)、op コード・close code・暗号化モード。
//! - Webhook Events (Discord から HTTP で届くイベント) の中身の型 ([`WebhookEvent`])。
//! - 両方で同じ扱いが要る値 (トークンと秘密の文字列の整え方と伏せ字。`Token` / `BearerToken`
//!   は整えて持ち、ほかの秘密の文字列は値をそのまま持つ)。
//!
//! # 責務でないもの
//! - 通信。この crate は I/O を一切しない。
//! - 状態の保持やキャッシュ。
//! - 通信路の封筒 (Gateway の `{ op, d, s, t }`、Voice Gateway の `{ op, d, seq }`、
//!   REST のエラー本文など)。それは oxicord-gateway / oxicord-voice / oxicord-rest がそれぞれ持つ。
//! - HTTP で届くものの署名の確かめ (oxicord-webhook-server の役目)。
//!
//! # 省かれうる項目の書き方
//! 公式の表の「省かれうる (`?`)」と「null になりうる (`?` が型の側)」を区別して書く。
//!
//! 受け取る型 (Discord から届くもの):
//! - `Option` には `#[serde(default)]` を付けない。serde は項目がないときも
//!   null のときも `None` にする。
//! - 省かれうる項目 (`?`) の `Option` には `skip_serializing_if = "Option::is_none"` を付ける。
//!   必ずあって null になりうるだけの項目には付けない (`None` を null として書き出す)。
//!   読んだものを公式の形どおりに書き戻せるようにするため (tests/coverage で確かめる)。
//! - bool や数値で Discord が項目ごと省くことがあるものには `#[serde(default)]` を
//!   付ける (`false` / 0 になる)。付けないと、省かれたときにデコードが失敗する。
//!   省かれたら `true` とみなすもの (絵文字の `available` など) は
//!   `#[serde(default = "crate::serde_helpers::default_true")]` にする。
//! - 配列で Discord が省くことがあるものは `#[serde(default)]` で空にする。
//! - 公式の表で `?` の bool と配列は、さらに `skip_serializing_if` (`crate::serde_helpers::is_false`
//!   / `Vec::is_empty`) を付ける。必ずある項目に付けるのは `default` だけ。
//!
//! 送る型 (リクエストの本文。`Create*` / `Edit*` など):
//! - 省ける項目はすべて `Option` (配列も `Option<Vec<_>>`) にし、`skip_serializing_if = "Option::is_none"`
//!   を付けて、入れなかった項目を送らない。必ず送る項目は `Option` にしない
//!   (`AddGuildMember::access_token` など。そういう型は `Default` を持てないので、必ず送る
//!   項目を受け取る `new` を置く)。
//! - 「触らない (送らない)」と「消す (null)」を区別する項目は [`Nullable`] にする。
//!   例外として、いつも送り `None` を null として送る項目もある
//!   (`EditVoiceChannelStatus::status`。省くことがないので [`Nullable`] にしない)。
//!
//! そのほか:
//! - serde に渡す補助の関数は `serde_helpers` にまとめ、`crate::serde_helpers::x` で参照する。
//! - 知らない項目の受け皿 (`#[serde(flatten)]`) の名前は `other` にする。JSON のまま持つときの
//!   型は `Map<String, Value>`。
//! - Gateway のイベントで REST の型に項目が足されるときは、包む型を作って `#[serde(flatten)]`
//!   するのではなく、元の型に省かれうる項目として足す。包むと読み落とした項目を
//!   見つけられなくなるため。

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
