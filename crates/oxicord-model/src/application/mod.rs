//! Application types.
//!
//! The application itself ([`Application`]) is in this file.
//!
//! - `activity`: running instances of embedded activities.
//! - `connection`: external accounts a user has connected.
//! - `entitlement`: entitlements.
//! - `identity`: Social SDK application identities and their profiles.
//! - `lobby`: lobbies (Social SDK).
//! - `oauth2`: `OAuth2` and `OpenID` Connect, and tokens for Social SDK provisional accounts.
//! - `role_connection`: role connections.
//! - `sku`: SKUs (paid products an app sells).
//! - `subscription`: subscriptions.
//! - `team`: developer teams.

mod activity;
mod connection;
mod entitlement;
mod identity;
mod lobby;
mod oauth2;
mod role_connection;
mod sku;
mod subscription;
mod team;

use std::collections::{BTreeMap, HashMap};

use serde::{Deserialize, Serialize};

pub use activity::{ActivityLocation, ActivityLocationKind, EmbeddedActivityInstance};
pub use connection::{
    Connection, ConnectionGuild, ConnectionIntegration, ConnectionService, ConnectionVisibility,
    IntegrationAccount, IntegrationType,
};
pub use entitlement::{
    CreateTestEntitlement, Entitlement, EntitlementFulfillmentStatus, EntitlementOwnerType,
    EntitlementType,
};
pub use identity::{
    ApplicationIdentities, ApplicationIdentity, ApplicationIdentityProfile,
    DeleteApplicationIdentity, DynamicField, DynamicFieldType, DynamicFieldValue,
    EditApplicationIdentityProfile, PrimaryProfileData, ProfileData, ProfileMedia,
};
pub use lobby::{
    CreateLobbyMessage, CreateOrJoinLobby, EditLobby, EditLobbyMember, LinkLobbyChannel, Lobby,
    LobbyInvite, LobbyMember, LobbyMemberFlags, LobbyMessage, LobbySecret,
};
pub use oauth2::{
    AccessToken, AuthorizationCode, BotProvisionalAccountToken, BotUnmergeProvisionalAccount,
    ClientSecret, CodeVerifier, CurrentAuthorization, ExternalAuthToken, ExternalAuthType, IdToken,
    OAuth2Key, OAuth2Keys, OpenIdUserInfo, ProvisionalAccountToken, RefreshToken,
};
pub use role_connection::{
    ApplicationRoleConnection, ApplicationRoleConnectionMetadata,
    ApplicationRoleConnectionMetadataType,
};
pub use sku::{Sku, SkuFlags, SkuType};
pub use subscription::{Subscription, SubscriptionStatus};
pub use team::{Team, TeamMember, TeamMemberRole, TeamMembershipState};

use crate::{
    ApplicationId, GenericId, GuildFeature, GuildId, Locale, Nullable, Permissions, SkuId, TeamId,
    User,
};

/// An application.
///
/// Arrives from `GET /applications/@me` / `GET /oauth2/applications/@me` (your own app; also includes
/// fields such as `owner` and `team`), as `application` in `GET /oauth2/@me`, as a message's
/// `application` (partial), and as an attachment's (clip's) `application`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Application {
    pub id: ApplicationId,
    pub name: String,
    /// The icon image hash.
    pub icon: Option<String>,
    pub description: String,
    #[serde(rename = "type", skip_serializing_if = "Option::is_none")]
    pub kind: Option<ApplicationType>,
    /// The hash of the image shown in Rich Presence invites.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cover_image: Option<String>,
    /// For a game sold on Discord, its SKU.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub primary_sku_id: Option<SkuId>,
    /// The public flags (up to 31 bits; higher bits are only in `flags_new`).
    #[serde(default)]
    pub flags: ApplicationFlags,
    /// All flags as a numeric string. Read with [`Application::all_flags`].
    #[serde(skip_serializing_if = "Option::is_none")]
    pub flags_new: Option<String>,
    /// The application's bot.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bot: Option<User>,
    /// For a game sold on Discord, the URL slug of its store page.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub slug: Option<String>,
    /// Not in the official docs.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub conjure_project_id: Option<GenericId>,
    /// Not in the official docs.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub vibegrations_project_id: Option<GenericId>,
    /// The linked guild (such as a support server).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub guild_id: Option<GuildId>,
    /// RPC origin URLs (when using RPC).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub rpc_origins: Vec<String>,
    /// If `false`, only the owner can add it to guilds.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bot_public: Option<bool>,
    /// If `true`, the bot joins a guild only after the full `OAuth2` authorization code flow.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bot_require_code_grant: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub terms_of_service_url: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub privacy_policy_url: Option<String>,
    /// A custom install URL.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub custom_install_url: Option<String>,
    /// Settings for the in-app install link.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub install_params: Option<InstallParams>,
    /// Default scopes and permissions per installation context (guild, user).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub integration_types_config: Option<IntegrationTypesConfig>,
    /// The public key (hex) for verifying interaction signatures.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub verify_key: Option<String>,
    /// The maximum number of participants in an activity (may be -1 in the `OpenAPI` spec).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_participants: Option<i32>,
    /// Tags describing the app's content (up to 5).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub tags: Vec<String>,
    /// `OAuth2` redirect URIs.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub redirect_uris: Vec<String>,
    /// The URL that receives interactions over HTTP.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub interactions_endpoint_url: Option<String>,
    /// The URL used for role connection verification.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub role_connections_verification_url: Option<String>,
    /// The owner (partial).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub owner: Option<User>,
    /// If the app belongs to a team, that team.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub team: Option<Team>,
    /// The linked guild (partial; only in the official docs).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub guild: Option<ApplicationGuild>,
    /// The approximate number of guilds it is in.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub approximate_guild_count: Option<u32>,
    /// The approximate number of users who installed it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub approximate_user_install_count: Option<u32>,
    /// The approximate number of users who authorized it via `OAuth2`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub approximate_user_authorization_count: Option<u32>,
    /// The URL that receives webhook events.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub event_webhooks_url: Option<String>,
    /// Whether webhook events are enabled.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub event_webhooks_status: Option<ApplicationEventWebhookStatus>,
    /// The webhook event types to receive.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub event_webhooks_types: Vec<WebhookEventType>,
    /// Whether interaction contents are inspected (not in the official docs).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub explicit_content_filter: Option<ApplicationExplicitContentFilter>,
    /// The `OAuth2` scopes this app may request (not in the official docs).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub eligible_oauth2_scopes: Vec<OAuth2Scope>,
    /// A field only in the `GET /oauth2/@me` example in the official docs (its meaning is not documented).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hook: Option<bool>,
}

/// A guild linked to an app (partial).
///
/// The official docs only say "a partial guild" and do not say which fields are included.
/// Only fields present in every guild shape are read.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ApplicationGuild {
    pub id: GuildId,
    pub name: String,
    /// The icon image hash.
    pub icon: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// The invite splash image hash.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub splash: Option<String>,
    /// The banner image hash.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub banner: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub features: Vec<GuildFeature>,
}

int_enum! {
    /// Whether webhook events are enabled.
    pub enum ApplicationEventWebhookStatus: u8 {
        /// Disabled by the developer (default).
        Disabled = 1,
        /// Enabled by the developer.
        Enabled = 2,
        /// Disabled by Discord (for example, when unused).
        DisabledByDiscord = 3,
    }
}

int_enum! {
    /// Whether interaction contents are inspected (not in the official docs).
    pub enum ApplicationExplicitContentFilter: u8 {
        /// Follows the guild's settings.
        Inherit = 0,
        /// Always inspected.
        Always = 1,
    }
}

str_enum! {
    /// The kind of event received via webhook.
    ///
    /// Values are from the `OpenAPI` spec and the official docs (Event Types in developers/events/webhook-events.mdx).
    pub enum WebhookEventType {
        /// The app was authorized.
        ApplicationAuthorized = "APPLICATION_AUTHORIZED",
        /// The app's authorization was revoked.
        ApplicationDeauthorized = "APPLICATION_DEAUTHORIZED",
        /// An entitlement was created.
        EntitlementCreate = "ENTITLEMENT_CREATE",
        /// An entitlement was updated.
        EntitlementUpdate = "ENTITLEMENT_UPDATE",
        /// An entitlement was deleted.
        EntitlementDelete = "ENTITLEMENT_DELETE",
        /// A user enrolled in a quest (currently unavailable).
        QuestUserEnrollment = "QUEST_USER_ENROLLMENT",
        /// A message was sent in a lobby.
        LobbyMessageCreate = "LOBBY_MESSAGE_CREATE",
        /// A lobby message was updated.
        LobbyMessageUpdate = "LOBBY_MESSAGE_UPDATE",
        /// A lobby message was deleted.
        LobbyMessageDelete = "LOBBY_MESSAGE_DELETE",
        /// A DM was sent while using the Social SDK.
        GameDirectMessageCreate = "GAME_DIRECT_MESSAGE_CREATE",
        /// A DM was updated while using the Social SDK.
        GameDirectMessageUpdate = "GAME_DIRECT_MESSAGE_UPDATE",
        /// A DM was deleted while using the Social SDK.
        GameDirectMessageDelete = "GAME_DIRECT_MESSAGE_DELETE",
    }
}

/// Edits the app's settings (`PATCH /applications/@me`).
///
/// Only the fields sent are changed.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct EditApplication {
    /// The description.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<EditApplicationDescription>,
    /// The icon (a data URI; null removes it).
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub icon: Nullable<String>,
    /// The image shown in Rich Presence invites (a data URI; null removes it).
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub cover_image: Nullable<String>,
    /// The team that owns the app (not in the official docs).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub team_id: Option<TeamId>,
    /// Flags (only `GATEWAY_PRESENCE_LIMITED`, `GATEWAY_GUILD_MEMBERS_LIMITED`, and
    /// `GATEWAY_MESSAGE_CONTENT_LIMITED` can be changed).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub flags: Option<ApplicationFlags>,
    /// The URL that receives interactions over HTTP.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub interactions_endpoint_url: Nullable<String>,
    /// Whether interaction contents are inspected (not in the official docs).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub explicit_content_filter: Option<ApplicationExplicitContentFilter>,
    /// The maximum number of participants in an activity (not in the official docs; may be -1).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_participants: Option<i32>,
    /// The type (not in the official docs).
    #[serde(rename = "type", skip_serializing_if = "Option::is_none")]
    pub kind: Option<ApplicationType>,
    /// Tags describing the app's content (up to 20 characters each, up to 5).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tags: Option<Vec<String>>,
    /// A custom install URL.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub custom_install_url: Nullable<String>,
    /// Settings for the in-app install link.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub install_params: Nullable<InstallParams>,
    /// The URL used for role connection verification.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub role_connections_verification_url: Nullable<String>,
    /// Default scopes and permissions per installation context.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub integration_types_config: Option<IntegrationTypesConfig>,
    /// Whether to enable webhook events (only `Disabled` or `Enabled`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub event_webhooks_status: Option<ApplicationEventWebhookStatus>,
    /// The URL that receives webhook events.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub event_webhooks_url: Nullable<String>,
    /// The webhook event types to receive.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub event_webhooks_types: Option<Vec<WebhookEventType>>,
}

/// An app description (when editing).
///
/// A string in the official docs, an object with per-locale translations in the `OpenAPI` spec. Either can be sent.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(untagged)]
#[non_exhaustive]
pub enum EditApplicationDescription {
    /// A plain string.
    Plain(String),
    /// With per-locale translations (a shape only in the `OpenAPI` spec).
    Localized {
        /// The default description (up to 400 characters).
        default: String,
        /// Descriptions per locale.
        #[serde(skip_serializing_if = "Option::is_none")]
        localizations: Option<HashMap<Locale, String>>,
    },
}

impl Application {
    /// Returns all flags: `flags_new` if present, otherwise `flags`.
    #[must_use]
    pub fn all_flags(&self) -> ApplicationFlags {
        self.flags_new
            .as_deref()
            .and_then(|s| s.parse().ok())
            .map_or(self.flags, ApplicationFlags::from_bits)
    }
}

int_enum! {
    /// The type of an application.
    pub enum ApplicationType: u8 {
        /// A guild role subscription.
        GuildRoleSubscriptions = 4,
    }
}

flags! {
    /// Application flags.
    ///
    /// Bits are from the official docs (Application Flags in developers/resources/application.mdx).
    pub struct ApplicationFlags: u64 {
        /// Uses the auto moderation API.
        const APPLICATION_AUTO_MODERATION_RULE_CREATE_BADGE = 1 << 6;
        /// The presence intent (100 or more guilds).
        const GATEWAY_PRESENCE = 1 << 12;
        /// The presence intent (fewer than 100 guilds).
        const GATEWAY_PRESENCE_LIMITED = 1 << 13;
        /// The guild members intent (100 or more guilds).
        const GATEWAY_GUILD_MEMBERS = 1 << 14;
        /// The guild members intent (fewer than 100 guilds).
        const GATEWAY_GUILD_MEMBERS_LIMITED = 1 << 15;
        /// Verification is paused due to unusually rapid growth.
        const VERIFICATION_PENDING_GUILD_LIMIT = 1 << 16;
        /// An app embedded in Discord.
        const EMBEDDED = 1 << 17;
        /// The message content intent (100 or more guilds).
        const GATEWAY_MESSAGE_CONTENT = 1 << 18;
        /// The message content intent (fewer than 100 guilds).
        const GATEWAY_MESSAGE_CONTENT_LIMITED = 1 << 19;
        /// Has registered global commands.
        const APPLICATION_COMMAND_BADGE = 1 << 23;
    }
}

/// Settings for the in-app install link.
///
/// The same type is used when sending (in the `OpenAPI` spec, both fields may be omitted).
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct InstallParams {
    /// Scopes for adding it to a guild (when sending, only `applications.commands` and `bot`).
    #[serde(default)]
    pub scopes: Vec<OAuth2Scope>,
    /// The permissions requested for the bot's role.
    #[serde(default)]
    pub permissions: Permissions,
}

int_enum! {
    /// Where an app is installed.
    pub enum ApplicationIntegrationType: u8 {
        /// A guild.
        GuildInstall = 0,
        /// A user.
        UserInstall = 1,
    }
}

/// Settings per installation context (in JSON, a map keyed by the installation context value `"0"` / `"1"`).
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct IntegrationTypesConfig {
    /// Guild installation (`"0"`).
    #[serde(rename = "0", skip_serializing_if = "Option::is_none")]
    pub guild_install: Option<IntegrationTypeConfig>,
    /// User installation (`"1"`).
    #[serde(rename = "1", skip_serializing_if = "Option::is_none")]
    pub user_install: Option<IntegrationTypeConfig>,
    /// Installation contexts not known yet.
    #[serde(flatten)]
    pub other: BTreeMap<String, IntegrationTypeConfig>,
}

/// Settings for one installation context.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct IntegrationTypeConfig {
    /// Settings for the in-app install link.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub oauth2_install_params: Option<InstallParams>,
}

str_enum! {
    /// An `OAuth2` scope.
    ///
    /// Values are from the `OpenAPI` spec and the official docs (`OAuth2` Scopes in developers/topics/oauth2.mdx)
    /// (`identify.premium` and `sdk.*` are only in the docs).
    pub enum OAuth2Scope {
        /// Reads "recently played".
        ActivitiesRead = "activities.read",
        /// Updates activities.
        ActivitiesWrite = "activities.write",
        /// Sends activity invites.
        ActivitiesInvitesWrite = "activities.invites.write",
        /// Reads app builds.
        ApplicationsBuildsRead = "applications.builds.read",
        /// Uploads app builds.
        ApplicationsBuildsUpload = "applications.builds.upload",
        /// Uses commands in guilds.
        ApplicationsCommands = "applications.commands",
        /// Updates command permissions.
        ApplicationsCommandsPermissionsUpdate = "applications.commands.permissions.update",
        /// Updates commands with a Bearer token (client credentials only).
        ApplicationsCommandsUpdate = "applications.commands.update",
        /// Reads entitlements.
        ApplicationsEntitlements = "applications.entitlements",
        /// Reads and updates store data.
        ApplicationsStoreUpdate = "applications.store.update",
        /// Adds a bot to a guild.
        Bot = "bot",
        /// Reads connected accounts.
        Connections = "connections",
        /// Reads DM and group DM info.
        DmChannelsRead = "dm_channels.read",
        /// Reads the email address.
        Email = "email",
        /// Joins group DMs.
        GdmJoin = "gdm.join",
        /// Reads the guilds the user is in.
        Guilds = "guilds",
        /// Joins guilds.
        GuildsJoin = "guilds.join",
        /// Reads guild member info.
        GuildsMembersRead = "guilds.members.read",
        /// Reads `/users/@me` (excluding the email address).
        Identify = "identify",
        /// Reads the Nitro type.
        IdentifyPremium = "identify.premium",
        /// Reads all messages over local RPC.
        MessagesRead = "messages.read",
        /// `OpenID` Connect.
        Openid = "openid",
        /// Reads relationships such as friends.
        RelationshipsRead = "relationships.read",
        /// Writes role connection info.
        RoleConnectionsWrite = "role_connections.write",
        /// Controls the client over local RPC.
        Rpc = "rpc",
        /// Updates activities over local RPC.
        RpcActivitiesWrite = "rpc.activities.write",
        /// Receives notifications over local RPC.
        RpcNotificationsRead = "rpc.notifications.read",
        /// Reads screen share status over local RPC.
        RpcScreenshareRead = "rpc.screenshare.read",
        /// Updates screen share settings over local RPC.
        RpcScreenshareWrite = "rpc.screenshare.write",
        /// Reads camera status over local RPC.
        RpcVideoRead = "rpc.video.read",
        /// Updates camera settings over local RPC.
        RpcVideoWrite = "rpc.video.write",
        /// Reads voice settings over local RPC.
        RpcVoiceRead = "rpc.voice.read",
        /// Updates voice settings over local RPC.
        RpcVoiceWrite = "rpc.voice.write",
        /// Connects to voice on the user's behalf.
        Voice = "voice",
        /// Creates a webhook (returned in the token response).
        WebhookIncoming = "webhook.incoming",
        /// Social SDK presence and friends features (only in the Social SDK part of the official docs,
        /// developers/discord-social-sdk/core-concepts/oauth2-scopes.mdx).
        SdkSocialLayerPresence = "sdk.social_layer_presence",
        /// Social SDK communication features (lobbies, messages, and so on; includes `sdk.social_layer_presence`;
        /// only in the Social SDK part of the official docs).
        SdkSocialLayer = "sdk.social_layer",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decodes_integration_types_config() {
        // Part of the Application example from the official docs
        let config: IntegrationTypesConfig = serde_json::from_str(
            r#"{
              "0": {"oauth2_install_params": {"scopes": ["applications.commands", "bot"], "permissions": "2048"}},
              "1": {"oauth2_install_params": {"scopes": ["applications.commands"], "permissions": "0"}}
            }"#,
        )
        .unwrap();
        let guild = config.guild_install.unwrap().oauth2_install_params.unwrap();
        assert_eq!(
            guild.scopes,
            vec![OAuth2Scope::ApplicationsCommands, OAuth2Scope::Bot]
        );
        assert!(guild.permissions.contains(Permissions::SEND_MESSAGES));
        assert!(config.user_install.is_some());
        assert!(config.other.is_empty());
    }

    #[test]
    fn decodes_documented_full_application() {
        // The Application example from the official docs (`install_params` and the team members' `role` added)
        let app: Application = serde_json::from_str(
            r#"{
              "bot_public": true,
              "bot_require_code_grant": false,
              "cover_image": "31deabb7e45b6c8ecfef77d2f99c81a5",
              "description": "Test",
              "flags": 8192,
              "flags_new": "8192",
              "guild_id": "290926798626357260",
              "icon": null,
              "id": "172150183260323840",
              "install_params": {"scopes": ["applications.commands", "bot"], "permissions": "2048"},
              "integration_types_config": {
                "0": {"oauth2_install_params": {"scopes": ["applications.commands", "bot"], "permissions": "2048"}},
                "1": {"oauth2_install_params": {"scopes": ["applications.commands"], "permissions": "0"}}
              },
              "name": "Baba O-Riley",
              "interactions_endpoint_url": null,
              "role_connections_verification_url": null,
              "event_webhooks_url": null,
              "event_webhooks_status": 1,
              "owner": {
                "avatar": null,
                "discriminator": "1738",
                "flags": 1024,
                "id": "172150183260323840",
                "username": "i own a bot"
              },
              "primary_sku_id": "172150183260323840",
              "slug": "test",
              "team": {
                "name": "A team",
                "icon": "dd9b7dcfdf5351b9c3de0fe167bacbe1",
                "id": "531992624043786253",
                "owner_user_id": "511972282709709995",
                "members": [
                  {
                    "membership_state": 2,
                    "permissions": ["*"],
                    "team_id": "531992624043786253",
                    "role": "admin",
                    "user": {
                      "avatar": "d9e261cd35999608eb7e3de1fae3688b",
                      "discriminator": "0001",
                      "id": "511972282709709995",
                      "username": "Mr Owner"
                    }
                  }
                ]
              },
              "verify_key": "1e0a356058d627ca38a5c8c9648818061d49e49bd9da9e3ab17d98ad4d6bg2u8"
            }"#,
        )
        .unwrap();
        assert_eq!(app.id, ApplicationId::new(172_150_183_260_323_840));
        assert_eq!(app.owner.as_ref().unwrap().username, "i own a bot");
        let team = app.team.as_ref().unwrap();
        assert_eq!(team.id, TeamId::new(531_992_624_043_786_253));
        assert_eq!(team.members[0].role, Some(TeamMemberRole::Admin));
        let install = app.install_params.as_ref().unwrap();
        assert_eq!(
            install.scopes,
            vec![OAuth2Scope::ApplicationsCommands, OAuth2Scope::Bot]
        );
        assert_eq!(install.permissions, Permissions::SEND_MESSAGES);
        assert_eq!(
            app.event_webhooks_status,
            Some(ApplicationEventWebhookStatus::Disabled)
        );
        assert_eq!(app.interactions_endpoint_url, None);
        assert_eq!(app.all_flags(), ApplicationFlags::GATEWAY_PRESENCE_LIMITED);
        assert_eq!(
            app.primary_sku_id,
            Some(SkuId::new(172_150_183_260_323_840))
        );
    }

    #[test]
    fn encodes_edit_application() {
        let edit = EditApplication {
            description: Some(EditApplicationDescription::Plain("hello".into())),
            icon: Nullable::Null,
            flags: Some(ApplicationFlags::GATEWAY_MESSAGE_CONTENT_LIMITED),
            event_webhooks_types: Some(vec![WebhookEventType::EntitlementCreate]),
            ..EditApplication::default()
        };
        assert_eq!(
            serde_json::to_value(&edit).unwrap(),
            serde_json::json!({
                "description": "hello",
                "icon": null,
                "flags": 524_288,
                "event_webhooks_types": ["ENTITLEMENT_CREATE"]
            })
        );
        let localized: EditApplicationDescription =
            serde_json::from_str(r#"{"default": "hi", "localizations": {"ja": "やあ"}}"#).unwrap();
        assert!(matches!(
            localized,
            EditApplicationDescription::Localized { .. }
        ));
    }

    #[test]
    fn decodes_flags_new() {
        let app: Application = serde_json::from_str(
            r#"{"id":"1","name":"a","icon":null,"description":"","type":null,
                "flags":8192,"flags_new":"8192"}"#,
        )
        .unwrap();
        assert_eq!(app.all_flags(), ApplicationFlags::GATEWAY_PRESENCE_LIMITED);
    }
}
