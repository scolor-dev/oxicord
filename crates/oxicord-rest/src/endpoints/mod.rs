//! Endpoint definitions. One endpoint = one struct.
//!
//! Every operation in Discord's official `OpenAPI` spec (spec/discord-openapi.json) is either
//! defined here, documented with a reason for not defining it, or listed as pending (checked by
//! `tests/endpoints`). Endpoints that are not in the spec and only appear in the official docs
//! (spec/discord-docs/*.mdx), such as the `OAuth2` token URL, are likewise defined or listed as
//! pending.
//!
//! When the spec and the official docs disagree, follow the official docs. In that case, the
//! struct's doc states what disagrees and which one was followed, and the checking side of
//! `tests/endpoints` lists it as an exception (for example, the authentication of
//! `SetGuildApplicationCommandPermissions`).
//!
//! # Writing a struct
//! - The name is the spec's `operationId` in Rust style (`get_guild` → `GetGuild`).
//!   Endpoints not in the spec are named the same way (`ListSkus`, `CreateOauth2Token`).
//! - The doc comment follows one template:
//!   - The summary line is `` `METHOD /path`: Summary. `` The summary is a third-person sentence
//!     ("Gets a guild.", "Lists ...", "Creates ...", "Updates ...", "Deletes ..."). Short notes go
//!     in parentheses after it, separated by `;`: required permissions as "requires `PERM`",
//!     and "only in the `OpenAPI` spec" for endpoints that the official docs do not have. If the
//!     path is too long, it goes alone on the first line and the summary on the next.
//!   - Endpoints not in the spec get the paragraph "Not in the `OpenAPI` spec; built from the
//!     official docs (x.mdx)."
//!   - Notes on the response go in their own paragraph starting with "Returns ..." (for example,
//!     when `None` is returned for 204).
//!   - Notes that apply to the whole file go in the `//!` at the top of the file.
//! - All fields are `pub` (they may be set directly or modified).
//!   - Path values (`guild_id` and so on) have the same names as the spec's parameters.
//!   - The body holds the oxicord-model type as is in `body` (fields are not copied).
//!     However, endpoints whose body has only optional fields (`DeleteApplicationIdentity`,
//!     `RevokeOauth2Token`) have no `body` field; they hold the fields as `Option` and build the
//!     body in `body`.
//!   - Optional query parameters are `Option` fields with the same names as in the spec.
//!   - The audit log reason is `reason`.
//!   - Endpoints that can only be called with an `OAuth2` access token have `token`.
//!   - Files to send: a required file is a [`crate::File`] taken by `new`, a single optional
//!     file is `Option<File>`, and any number of files is `files: Vec<File>`.
//! - Required values (path values, the body, required query parameters, required files,
//!   `token`) are taken by `new`. Optional values (query parameters, optional body fields, files,
//!   the audit log reason) are added with methods named after the fields (`optional_setters!`,
//!   `audit_log_reason!`; file methods are written by hand). If nothing is taken, the struct has
//!   no fields (`GetMyUser`).
//! - When there are several ways to build a request and `new` alone would be unclear, add
//!   named constructors besides `new` (`CreateOauth2Token::authorization_code`, `CreateDm::to`).
//! - Constructors and methods get `#[must_use]`, whether or not they are generic.
//!
//! ```ignore
//! GetGuild::new(guild_id).with_counts(true)
//! UpdateGuildMember::new(guild_id, user_id, body).reason("spam")
//! ```
//!
//! When oxicord-model has a type with the same name (such as a body type), write
//! `use oxicord_model::{self as model}` and refer to it as `model::EditGuild` to tell them apart.
//!
//! # Adding an endpoint
//! 1. Write the struct in the file for its API area (`channels.rs` and so on) and implement
//!    [`crate::Request`].
//!    - `Response`: the type returned on success. `()` if there is no body (204);
//!      `Option<T>` if there may be no body (200 and 204; the reason goes in the struct's doc);
//!      [`crate::RawResponse`] if the body is (sometimes) not JSON. If the body is JSON but its
//!      content is not used, discard it with [`serde::de::IgnoredAny`].
//!    - `route`: write the method and the path template once with `route!`.
//!      The template is the same string as the spec's path. The major parameters (`{channel_id}` /
//!      `{guild_id}` / `{webhook_id}` / `{webhook_token}` / `{interaction_id}` /
//!      `{interaction_token}`) are derived from the template automatically.
//!    - `query`: only when there are query parameters. Pass them to [`crate::Query::push`] with the
//!      same names as in the spec.
//!    - `body`: only when there is a body. [`crate::Body::json`]; [`crate::Body::json_with_files`]
//!      for endpoints that can also send files; [`crate::Form`] for multipart without JSON;
//!      [`crate::UrlEncoded`] for `application/x-www-form-urlencoded`.
//!    - `auth`: [`crate::Auth::None`] for endpoints authenticated by the token in the URL
//!      (webhooks and interaction responses); [`crate::Auth::Bearer`] for `OAuth2`-only
//!      endpoints; [`crate::Auth::Basic`] for endpoints where the application identifies itself
//!      with its client ID and secret (the token URL). Endpoints usable with both a bot and
//!      `OAuth2` keep the default (bot) (to call one as a user, the caller wraps it in
//!      [`crate::Bearer`]).
//!    - `audit_log_reason`: only for endpoints the official docs say support
//!      `X-Audit-Log-Reason`. Also generate the `reason` method with `audit_log_reason!`.
//! 2. `pub use` it here.
//! 3. Register it in `tests/endpoints/domains/<area>.rs` and remove it from
//!    `tests/endpoints/pending/<area>.txt`. Endpoints not in the spec are registered with
//!    `Registry::docs_only` and removed from `tests/endpoints/docs_only_pending.txt`.
//!
//! Do not modify sending, rate limiting, or error handling ([`crate::Rest::send`]).

/// Generates methods that set optional fields (query parameters and optional body fields)
/// (named after the field; they set the `Option` field).
///
/// Writing `name: into String` makes the method take `impl Into<String>` (use it for string
/// fields; do not use it for number fields, because the type of `limit(10)` could not be inferred).
///
/// Whether it fits on one line is left to rustfmt. When it spans several lines, end it with a
/// trailing comma.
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

/// Generates the method that adds the audit log reason (`reason`). The struct needs
/// `reason: Option<String>`.
macro_rules! audit_log_reason {
    ($($ty:ty),* $(,)?) => {$(
        impl $ty {
            /// Audit log reason (`X-Audit-Log-Reason`).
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
#[cfg(feature = "oauth2")]
pub use oauth2::{CreateOauth2Token, RevocableToken, RevokeOauth2Token, TokenGrant, TokenTypeHint};
pub use oauth2::{
    GetMyOauth2Application, GetMyOauth2Authorization, GetOpenidConnectUserinfo, GetPublicKeys,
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
