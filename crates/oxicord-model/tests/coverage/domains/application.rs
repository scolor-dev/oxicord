//! Domain: application

use oxicord_model::*;

use crate::registry::Registry;

pub fn register(r: &mut Registry) {
    // Applications (the partial one in messages and the full one for your own app in one type;
    // created earlier in the message domain because `application` in messages and attachments
    // uses it)
    r.object::<Application>("ApplicationResponse");
    r.object::<Application>("BasicApplicationResponseWithBot");
    r.object::<Application>("PrivateApplicationResponse");
    r.enumeration::<ApplicationType>("ApplicationTypes");
    r.enumeration::<ApplicationEventWebhookStatus>("ApplicationEventWebhooksStatus");
    r.enumeration::<ApplicationExplicitContentFilter>("ApplicationExplicitContentFilterTypes");
    r.object::<EditApplication>("ApplicationUpdateFormPartial");
    // Install settings (the same type for the received and sent shapes)
    r.object::<InstallParams>("ApplicationOAuth2InstallParamsResponse");
    r.object::<InstallParams>("ApplicationOAuth2InstallParams");
    r.enumeration::<ApplicationIntegrationType>("ApplicationIntegrationType");
    r.object::<IntegrationTypeConfig>("ApplicationIntegrationTypeConfigurationResponse");
    r.object::<IntegrationTypeConfig>("ApplicationIntegrationTypeConfiguration");

    // Teams
    r.object::<Team>("TeamResponse");
    r.object::<TeamMember>("TeamMemberResponse");
    r.enumeration::<TeamMemberRole>("TeamMemberRoles");
    r.enumeration::<TeamMembershipState>("TeamMembershipStates");

    // OAuth2 and OpenID Connect
    r.enumeration::<OAuth2Scope>("OAuth2Scopes");
    r.object::<CurrentAuthorization>("OAuth2GetAuthorizationResponse");
    r.object::<OAuth2Keys>("OAuth2GetKeys");
    r.object::<OAuth2Key>("OAuth2Key");
    r.object::<OpenIdUserInfo>("OAuth2GetOpenIDConnectUserInfoResponse");
    // Adding a user to a guild with a guilds.join access token
    // (PUT /guilds/{id}/members/{user_id}).
    // The type lives in member.rs, next to members
    r.object::<AddGuildMember>("BotAddGuildMemberRequest");
    // PATCH /users/@me. The type lives in user.rs, next to users
    r.object::<EditCurrentUser>("BotAccountPatchRequest");

    // Social SDK provisional accounts (the token response is the same type as the OAuth2 token
    // response)
    r.object::<AccessToken>("ProvisionalTokenResponse");
    r.enumeration::<ExternalAuthType>("ApplicationIdentityProviderAuthType");

    // Entitlements (created earlier in the interaction domain because `entitlements` in
    // interactions uses them)
    r.object::<Entitlement>("EntitlementResponse");
    r.enumeration::<EntitlementType>("EntitlementTypes");
    r.enumeration::<EntitlementFulfillmentStatus>("EntitlementTenantFulfillmentStatusResponse");
    r.object::<CreateTestEntitlement>("CreateEntitlementRequestData");
    r.enumeration::<EntitlementOwnerType>("EntitlementOwnerTypes");

    // Subscriptions (SKUs have no type in the OpenAPI spec; Sku was built from the official docs)
    r.object::<Subscription>("SubscriptionResponse");
    r.enumeration::<SubscriptionStatus>("SubscriptionResponseStatusType");

    // Embedded activity instances (the location is one type for guild channels and DMs)
    r.object::<EmbeddedActivityInstance>("EmbeddedActivityInstance");
    r.object::<ActivityLocation>("GuildChannelLocation");
    r.object::<ActivityLocation>("PrivateChannelLocation");
    r.enumeration::<ActivityLocationKind>("EmbeddedActivityLocationKind");

    // Lobbies
    r.object::<Lobby>("LobbyResponse");
    r.object::<LobbyMember>("LobbyMemberResponse");
    // Adding and updating members (bulk elements use the same type)
    r.object::<EditLobbyMember>("LobbyMemberRequest");
    r.object::<EditLobbyMember>("BulkLobbyMemberRequest");
    r.object::<LobbyMessage>("LobbyMessageResponse");
    r.object::<LobbyInvite>("LobbyGuildInviteResponse");

    // Role connections (the definition is one type for received and sent shapes; user values too)
    r.object::<ApplicationRoleConnectionMetadata>("ApplicationRoleConnectionsMetadataItemResponse");
    r.object::<ApplicationRoleConnectionMetadata>("ApplicationRoleConnectionsMetadataItemRequest");
    r.enumeration::<ApplicationRoleConnectionMetadataType>("MetadataItemTypes");
    r.object::<ApplicationRoleConnection>("ApplicationUserRoleConnectionResponse");
    r.object::<ApplicationRoleConnection>("UpdateApplicationUserRoleConnectionRequest");

    // Connected external accounts
    r.object::<Connection>("ConnectedAccountResponse");
    r.enumeration::<ConnectionService>("ConnectedAccountProviders");
    r.enumeration::<ConnectionVisibility>("ConnectedAccountVisibility");
    r.object::<ConnectionIntegration>("ConnectedAccountIntegrationResponse");
    r.object::<ConnectionGuild>("ConnectedAccountGuildResponse");
    // Parts shared with guild integrations (also used by the integration types in the
    // guild_admin domain)
    r.object::<IntegrationAccount>("AccountResponse");
    r.enumeration::<IntegrationType>("IntegrationTypes");
}
