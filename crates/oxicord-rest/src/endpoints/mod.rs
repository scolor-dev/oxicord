//! エンドポイントの定義。1 エンドポイント = 1 構造体。
//!
//! Discord の公式仕様 (rikka/spec/discord-openapi.json) のすべての操作を、ここに置くか、
//! 置かない理由を書くか、未着手として書く (`tests/endpoints` が確かめる)。
//! 仕様になく公式ドキュメント (rikka/spec/discord-docs/*.mdx) にだけあるエンドポイント
//! (`OAuth2` のトークンの URL など) も、同じように置くか未着手として書く。
//!
//! 仕様と公式ドキュメントが食い違うときは、公式ドキュメントに従う。そのときは、何が
//! 食い違っていてどちらに従ったかを構造体の doc に書き、`tests/endpoints` の確かめる側にも
//! 例外として書く (`SetGuildApplicationCommandPermissions` の認証など)。
//!
//! # 構造体の書き方
//! - 名前は仕様の `operationId` を Rust の書き方にしたもの (`get_guild` → `GetGuild`)。
//!   仕様にないものは、同じ形で名前を付ける (`ListSkus`、`CreateOauth2Token`)。
//! - doc comment は `` `METHOD /path`: 説明 ``。仕様にないものは
//!   「仕様 (`OpenAPI`) になく、公式ドキュメント (x.mdx) から作る。」、公式ドキュメントにないものは
//!   「(仕様にだけある)」と書く。ファイル全体に当てはまる注意は、ファイルの頭の `//!` に書く。
//! - 項目はすべて `pub` (直接書いても、書き換えてもよい)。
//!   - パスの値 (`guild_id` など) は仕様のパラメータと同じ名前。
//!   - 本文は oxicord-model の型をそのまま `body` に持つ (項目を写さない)。
//!     ただし、本文が任意の項目だけのもの (`DeleteApplicationIdentity`、`RevokeOauth2Token`) は
//!     `body` を持たず、項目を `Option` で持って `body` で組み立てる。
//!   - 任意のクエリは仕様と同じ名前の `Option` の項目。
//!   - 監査ログの理由は `reason`。
//!   - `OAuth2` のアクセストークンでしか呼べないものは `token`。
//!   - 送るファイルは、必須なら `new` で受け取る [`crate::File`]、任意で 1 つなら
//!     `Option<File>`、いくつでもよいなら `files: Vec<File>`。
//! - 必須のもの (パスの値・本文・必須のクエリ・必須のファイル・`token`) は `new` で受け取る。
//!   任意のもの (クエリ・本文の任意の項目・ファイル・監査ログの理由) は、項目と同じ名前の
//!   メソッドで足す (`optional_setters!`、`audit_log_reason!`。ファイルは手で書く)。
//!   受け取るものがなければ、項目のない構造体 (`GetMyUser`) にする。
//! - 作り方がいくつもあって `new` だけでは分かりにくいものは、`new` のほかに名前の付いた
//!   コンストラクタを置く (`CreateOauth2Token::authorization_code`、`CreateDm::to`)。
//! - コンストラクタとメソッドには、generic かどうかによらず `#[must_use]` を付ける。
//!
//! ```ignore
//! GetGuild::new(guild_id).with_counts(true)
//! UpdateGuildMember::new(guild_id, user_id, body).reason("荒らし")
//! ```
//!
//! oxicord-model に同じ名前の型 (本文の型など) があるときは、`use oxicord_model::{self as model}`
//! と書いて `model::EditGuild` のように区別する。
//!
//! # 足し方
//! 1. API のまとまりごとのファイル (`channels.rs` など) に構造体を書き、
//!    [`crate::Request`] を実装する。
//!    - `Response`: 成功したときに返ってくる型。本文がない (204) なら `()`、
//!      本文がないこともある (200 と 204) なら `Option<T>` (その理由は構造体の doc に書く)、
//!      JSON でない (ことがある) なら [`crate::RawResponse`]。本文が JSON でも中身を使わないなら
//!      [`serde::de::IgnoredAny`] で読み捨てる。
//!    - `route`: `route!` で、メソッドとパスの形 (template) を 1 回だけ書く。
//!      template は仕様のパスと同じ文字列にする。主要パラメータ (`{channel_id}` /
//!      `{guild_id}` / `{webhook_id}` / `{webhook_token}` / `{interaction_id}` /
//!      `{interaction_token}`) は template から自動で決まる。
//!    - `query`: クエリがあるときだけ。[`crate::Query::push`] に仕様と同じ名前で渡す。
//!    - `body`: 本文があるときだけ。[`crate::Body::json`]、ファイルも送れるものは
//!      [`crate::Body::json_with_files`]、JSON を使わない multipart は [`crate::Form`]、
//!      `application/x-www-form-urlencoded` は [`crate::UrlEncoded`]。
//!    - `auth`: URL の token で認証するもの (Webhook や interaction への返答) は
//!      [`crate::Auth::None`]、`OAuth2` だけのものは [`crate::Auth::Bearer`]。
//!      アプリがクライアントの ID と秘密で名乗るもの (トークンの URL) は [`crate::Auth::Basic`]。
//!      bot と `OAuth2` のどちらでも使えるものは既定 (bot) のまま
//!      (ユーザーとして呼ぶときは使う側が [`crate::Bearer`] で包む)。
//!    - `audit_log_reason`: 公式ドキュメントが `X-Audit-Log-Reason` に対応すると
//!      書いているものだけ。`audit_log_reason!` で `reason` メソッドも作る。
//! 2. ここで `pub use` する。
//! 3. `tests/endpoints/domains/<分野>.rs` に登録し、`tests/endpoints/pending/<分野>.txt`
//!    から消す。仕様にないものは `Registry::docs_only` で登録し、
//!    `tests/endpoints/docs_only_pending.txt` から消す。
//!
//! 送信・レート制限・エラー処理 ([`crate::Rest::send`]) には手を入れない。

/// 任意の項目 (クエリや、本文の任意の項目) に値を入れるメソッドを作る
/// (項目と同じ名前。`Option` の項目に値を入れる)。
///
/// `name: into String` と書くと、`impl Into<String>` を受け取る (文字列の項目に使う。
/// 数の項目に使うと `limit(10)` の型が決まらなくなるので使わない)。
///
/// 1 行にするかどうかは rustfmt に任せる。複数行になるときは、終わりにカンマを付ける。
macro_rules! optional_setters {
    ($ty:ty { $($fields:tt)* }) => {
        impl $ty {
            optional_setters!(@fields $($fields)*);
        }
    };
    (@fields) => {};
    (@fields $field:ident: into $value:ty $(, $($rest:tt)*)?) => {
        #[must_use]
        pub fn $field(mut self, value: impl Into<$value>) -> Self {
            self.$field = Some(value.into());
            self
        }
        optional_setters!(@fields $($($rest)*)?);
    };
    (@fields $field:ident: $value:ty $(, $($rest:tt)*)?) => {
        #[must_use]
        pub fn $field(mut self, value: $value) -> Self {
            self.$field = Some(value);
            self
        }
        optional_setters!(@fields $($($rest)*)?);
    };
}

/// 監査ログの理由を足すメソッド (`reason`) を作る。構造体に `reason: Option<String>` が要る。
macro_rules! audit_log_reason {
    ($($ty:ty),* $(,)?) => {$(
        impl $ty {
            /// 監査ログに残す理由 (`X-Audit-Log-Reason`)。
            #[must_use]
            pub fn reason(mut self, reason: impl Into<String>) -> Self {
                self.reason = Some(reason.into());
                self
            }
        }
    )*};
}

// core
mod channels;
mod emojis;
mod gateway;
mod guilds;
mod members;
mod roles;
mod stickers;
mod users;
mod voice;

pub use channels::{
    AddGroupDmUser, BulkUpdateGuildChannels, CreateGuildChannel, DeleteChannel,
    DeleteChannelPermissionOverwrite, DeleteGroupDmUser, FollowChannel, GetChannel,
    GetChannelMemberPermissions, GetChannelRolePermissions, ListGuildChannels,
    SetChannelPermissionOverwrite, TriggerTypingIndicator, UpdateChannel, UpdateVoiceChannelStatus,
};
pub use emojis::{
    CreateGuildEmoji, DeleteGuildEmoji, GetGuildEmoji, ListGuildEmojis, UpdateGuildEmoji,
};
pub use gateway::{GetBotGateway, GetGateway};
pub use guilds::{
    GetGuild, GetGuildMemberPermissions, GetGuildPreview, GetGuildRolePermissions, UpdateGuild,
};
#[expect(
    deprecated,
    reason = "the deprecated endpoint is still exported for callers that need it"
)]
pub use members::UpdateMyGuildMemberNick;
pub use members::{
    AddGuildMember, AddGuildMemberRole, DeleteGuildMember, DeleteGuildMemberRole, GetGuildMember,
    ListGuildMembers, SearchGuildMembers, UpdateGuildMember, UpdateMyGuildMember,
};
pub use roles::{
    BulkUpdateGuildRoles, CreateGuildRole, DeleteGuildRole, GetGuildRole, GuildRoleMemberCounts,
    ListGuildRoles, UpdateGuildRole,
};
pub use stickers::{
    CreateGuildSticker, DeleteGuildSticker, GetGuildSticker, GetSticker, GetStickerPack,
    ListGuildStickers, ListStickerPacks, UpdateGuildSticker,
};
pub use users::{
    CreateDm, GetMyGuildMember, GetMyUser, GetUser, LeaveGuild, ListMyConnections, ListMyGuilds,
    UpdateMyUser,
};
pub use voice::{
    GetSelfVoiceState, GetVoiceState, ListGuildVoiceRegions, ListVoiceRegions,
    UpdateSelfVoiceState, UpdateVoiceState,
};

// message
mod messages;
mod polls;
mod reactions;
mod threads;
pub use messages::{
    BulkDeleteMessages, CreateMessage, CreatePin, CrosspostMessage, DeleteMessage, DeletePin,
    DeprecatedCreatePin, DeprecatedDeletePin, DeprecatedListPins, GetMessage, GuildSearch,
    ListMessages, ListPins, UpdateMessage,
};
pub use polls::{GetAnswerVoters, PollExpire};
pub use reactions::{
    AddMyMessageReaction, DeleteAllMessageReactions, DeleteAllMessageReactionsByEmoji,
    DeleteMyMessageReaction, DeleteUserMessageReaction, ListMessageReactionsByEmoji, ReactionEmoji,
};
pub use threads::{
    AddThreadMember, CreateThread, CreateThreadFromMessage, DeleteThreadMember,
    GetActiveGuildThreads, GetThreadMember, JoinThread, LeaveThread, ListMyPrivateArchivedThreads,
    ListPrivateArchivedThreads, ListPublicArchivedThreads, ListThreadMembers, ThreadSearch,
};

// interaction
mod commands;
mod interactions;
mod webhooks;
pub use commands::{
    BulkSetApplicationCommands, BulkSetGuildApplicationCommands, CreateApplicationCommand,
    CreateGuildApplicationCommand, DeleteApplicationCommand, DeleteGuildApplicationCommand,
    GetApplicationCommand, GetGuildApplicationCommand, GetGuildApplicationCommandPermissions,
    ListApplicationCommands, ListGuildApplicationCommandPermissions, ListGuildApplicationCommands,
    SetGuildApplicationCommandPermissions, UpdateApplicationCommand, UpdateGuildApplicationCommand,
};
pub use interactions::CreateInteractionResponse;
pub use webhooks::{
    CreateWebhook, DeleteOriginalWebhookMessage, DeleteWebhook, DeleteWebhookByToken,
    DeleteWebhookMessage, ExecuteGithubCompatibleWebhook, ExecuteSlackCompatibleWebhook,
    ExecuteWebhook, GetGuildWebhooks, GetOriginalWebhookMessage, GetWebhook, GetWebhookByToken,
    GetWebhookMessage, ListChannelWebhooks, UpdateOriginalWebhookMessage, UpdateWebhook,
    UpdateWebhookByToken, UpdateWebhookMessage,
};

// application
mod applications;
mod entitlements;
mod identities;
mod lobbies;
mod oauth2;
mod partner_sdk;
mod role_connections;
mod skus;
mod subscriptions;
pub use applications::{
    ApplicationsGetActivityInstance, CreateApplicationEmoji, DeleteApplicationEmoji,
    GetApplication, GetApplicationEmoji, GetMyApplication, ListApplicationEmojis,
    UpdateApplication, UpdateApplicationEmoji, UpdateMyApplication, UploadApplicationAttachment,
};
pub use entitlements::{
    ConsumeEntitlement, CreateEntitlement, DeleteEntitlement,
    GetCurrentUserApplicationEntitlements, GetEntitlement, GetEntitlements,
};
pub use identities::{
    DeleteApplicationIdentity, GetApplicationIdentitiesByExternalId,
    GetApplicationIdentitiesByUserId, GetApplicationIdentityProfile,
    UpdateApplicationIdentityProfile,
};
pub use lobbies::{
    AddLobbyMember, BulkUpdateLobbyMembers, CreateLobby, CreateLobbyMessage, CreateOrJoinLobby,
    DeleteLobby, DeleteLobbyMember, EditLobby, EditLobbyChannelLink, GetLobby, GetLobbyMessages,
    LeaveLobby, UpdateLobbyMessageExternalModerationMetadata,
};
pub use oauth2::{
    CreateOauth2Token, GetMyOauth2Application, GetMyOauth2Authorization, GetOpenidConnectUserinfo,
    GetPublicKeys, RevocableToken, RevokeOauth2Token, TokenGrant, TokenTypeHint,
};
pub use partner_sdk::{
    BotPartnerSdkToken, BotPartnerSdkUnmergeProvisionalAccount, PartnerSdkToken,
    PartnerSdkUnmergeProvisionalAccount, UpdateUserMessageExternalModerationMetadata,
};
pub use role_connections::{
    DeleteApplicationUserRoleConnection, GetApplicationRoleConnectionsMetadata,
    GetApplicationUserRoleConnection, UpdateApplicationRoleConnectionsMetadata,
    UpdateApplicationUserRoleConnection,
};
pub use skus::ListSkus;
pub use subscriptions::{GetSkuSubscription, GetSkuSubscriptions};

// guild_admin
mod audit_log;
mod auto_moderation;
mod bans;
mod integrations;
mod join_requests;
mod onboarding;
mod prune;
mod templates;
mod welcome;
mod widget;
pub use audit_log::ListGuildAuditLogEntries;
pub use auto_moderation::{
    CreateAutoModerationRule, DeleteAutoModerationRule, GetAutoModerationRule,
    ListAutoModerationRules, UpdateAutoModerationRule,
};
pub use bans::{
    BanUserFromGuild, BulkBanUsersFromGuild, GetGuildBan, ListGuildBans, UnbanUserFromGuild,
    UpdateGuildIncidentActions,
};
pub use integrations::{DeleteGuildIntegration, ListGuildIntegrations};
pub use join_requests::{ActionGuildJoinRequest, GetGuildJoinRequests};
pub use onboarding::{GetGuildsOnboarding, PutGuildsOnboarding};
pub use prune::{PreviewPruneGuild, PruneGuild};
pub use templates::{
    CreateGuildTemplate, DeleteGuildTemplate, GetGuildTemplate, ListGuildTemplates,
    SyncGuildTemplate, UpdateGuildTemplate,
};
pub use welcome::{
    GetGuildNewMemberWelcome, GetGuildVanityUrl, GetGuildWelcomeScreen, UpdateGuildWelcomeScreen,
};
pub use widget::{
    GetGuildWidget, GetGuildWidgetPng, GetGuildWidgetSettings, UpdateGuildWidgetSettings,
};

// guild_event
mod invites;
mod scheduled_events;
mod soundboard;
mod stage_instances;
pub use invites::{
    AddInviteTargetUser, BulkAddInviteTargetUsers, BulkRemoveInviteTargetUsers,
    CreateChannelInvite, CreateLinkedLobbyGuildInviteForSelf, CreateLinkedLobbyGuildInviteForUser,
    GetInviteTargetUsers, GetInviteTargetUsersJobStatus, InviteResolve, InviteRevoke,
    ListChannelInvites, ListGuildInvites, RemoveInviteTargetUser, UpdateInviteTargetUsers,
};
pub use scheduled_events::{
    CountGuildScheduledEventUsers, CreateGuildScheduledEvent, CreateGuildScheduledEventException,
    DeleteGuildScheduledEvent, DeleteGuildScheduledEventException, GetGuildScheduledEvent,
    ListGuildScheduledEventExceptionUsers, ListGuildScheduledEventUsers, ListGuildScheduledEvents,
    UpdateGuildScheduledEvent, UpdateGuildScheduledEventException,
};
pub use soundboard::{
    CreateGuildSoundboardSound, DeleteGuildSoundboardSound, GetGuildSoundboardSound,
    GetSoundboardDefaultSounds, ListGuildSoundboardSounds, SendSoundboardSound,
    UpdateGuildSoundboardSound,
};
pub use stage_instances::{
    CreateStageInstance, DeleteStageInstance, GetStageInstance, UpdateStageInstance,
};
