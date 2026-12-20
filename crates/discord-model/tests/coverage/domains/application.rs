//! 分野: application

use discord_model::*;

use crate::registry::Registry;

pub fn register(r: &mut Registry) {
    // アプリケーション (メッセージの一部の項目だけのもの・自分のアプリの全項目のものを 1 つの型で。
    // メッセージ・添付の `application` が使うので、message の分野で先に作った)
    r.object::<Application>("ApplicationResponse");
    r.object::<Application>("BasicApplicationResponseWithBot");
    r.object::<Application>("PrivateApplicationResponse");
    r.enumeration::<ApplicationType>("ApplicationTypes");
    r.enumeration::<ApplicationEventWebhookStatus>("ApplicationEventWebhooksStatus");
    r.enumeration::<ApplicationExplicitContentFilter>("ApplicationExplicitContentFilterTypes");
    r.object::<EditApplication>("ApplicationUpdateFormPartial");
    // インストールの設定 (受け取る形と送る形で同じ型)
    r.object::<InstallParams>("ApplicationOAuth2InstallParamsResponse");
    r.object::<InstallParams>("ApplicationOAuth2InstallParams");
    r.enumeration::<ApplicationIntegrationType>("ApplicationIntegrationType");
    r.object::<IntegrationTypeConfig>("ApplicationIntegrationTypeConfigurationResponse");
    r.object::<IntegrationTypeConfig>("ApplicationIntegrationTypeConfiguration");

    // チーム
    r.object::<Team>("TeamResponse");
    r.object::<TeamMember>("TeamMemberResponse");
    r.enumeration::<TeamMemberRole>("TeamMemberRoles");
    r.enumeration::<TeamMembershipState>("TeamMembershipStates");

    // OAuth2 と OpenID Connect
    r.enumeration::<OAuth2Scope>("OAuth2Scopes");
    r.object::<CurrentAuthorization>("OAuth2GetAuthorizationResponse");
    r.object::<OAuth2Keys>("OAuth2GetKeys");
    r.object::<OAuth2Key>("OAuth2Key");
    r.object::<OpenIdUserInfo>("OAuth2GetOpenIDConnectUserInfoResponse");
    // guilds.join のアクセストークンでサーバーに入れる (PUT /guilds/{id}/members/{user_id})。
    // 型はメンバーと同じ member.rs に置いた
    r.object::<AddGuildMember>("BotAddGuildMemberRequest");
    // PATCH /users/@me。型はユーザーと同じ user.rs に置いた
    r.object::<UpdateCurrentUser>("BotAccountPatchRequest");

    // Social SDK の仮アカウント (トークンの応答は OAuth2 のトークンの応答と同じ型)
    r.object::<AccessToken>("ProvisionalTokenResponse");
    r.enumeration::<ExternalAuthType>("ApplicationIdentityProviderAuthType");

    // エンタイトルメント (interaction の `entitlements` が使うので、interaction の分野で先に作った)
    r.object::<Entitlement>("EntitlementResponse");
    r.enumeration::<EntitlementType>("EntitlementTypes");
    r.enumeration::<EntitlementFulfillmentStatus>("EntitlementTenantFulfillmentStatusResponse");
    r.object::<CreateTestEntitlement>("CreateEntitlementRequestData");
    r.enumeration::<EntitlementOwnerType>("EntitlementOwnerTypes");

    // サブスクリプション (SKU は仕様に型がない。公式ドキュメントから Sku を作った)
    r.object::<Subscription>("SubscriptionResponse");
    r.enumeration::<SubscriptionStatus>("SubscriptionResponseStatusType");

    // 埋め込みのアクティビティのインスタンス (場所はサーバーのチャンネルと DM で 1 つの型)
    r.object::<EmbeddedActivityInstance>("EmbeddedActivityInstance");
    r.object::<ActivityLocation>("GuildChannelLocation");
    r.object::<ActivityLocation>("PrivateChannelLocation");
    r.enumeration::<ActivityLocationKind>("EmbeddedActivityLocationKind");

    // ロビー
    r.object::<Lobby>("LobbyResponse");
    r.object::<LobbyMember>("LobbyMemberResponse");
    // メンバーを足す・変える (bulk の要素も同じ型)
    r.object::<EditLobbyMember>("LobbyMemberRequest");
    r.object::<EditLobbyMember>("BulkLobbyMemberRequest");
    r.object::<LobbyMessage>("LobbyMessageResponse");
    r.object::<LobbyInvite>("LobbyGuildInviteResponse");

    // ロールの連携 (定義は受け取る形と送る形で同じ型。ユーザーの値も同じ)
    r.object::<ApplicationRoleConnectionMetadata>("ApplicationRoleConnectionsMetadataItemResponse");
    r.object::<ApplicationRoleConnectionMetadata>("ApplicationRoleConnectionsMetadataItemRequest");
    r.enumeration::<ApplicationRoleConnectionMetadataType>("MetadataItemTypes");
    r.object::<ApplicationRoleConnection>("ApplicationUserRoleConnectionResponse");
    r.object::<ApplicationRoleConnection>("UpdateApplicationUserRoleConnectionRequest");

    // 連携している外部のアカウント
    r.object::<Connection>("ConnectedAccountResponse");
    r.enumeration::<ConnectionService>("ConnectedAccountProviders");
    r.enumeration::<ConnectionVisibility>("ConnectedAccountVisibility");
    r.object::<ConnectionIntegration>("ConnectedAccountIntegrationResponse");
    r.object::<ConnectionGuild>("ConnectedAccountGuildResponse");
    // サーバーの連携と共通の部品 (guild_admin の分野の連携の型からも使う)
    r.object::<IntegrationAccount>("AccountResponse");
    r.enumeration::<IntegrationType>("IntegrationTypes");
}
