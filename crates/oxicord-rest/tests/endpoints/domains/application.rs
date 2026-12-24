//! Area: application (applications, `OAuth2`, entitlements, SKUs, subscriptions,
//! lobbies, role connections, Social SDK)

use oxicord_model::{ApplicationId, SkuId, UserId};
use oxicord_rest::endpoints::*;
use oxicord_rest::oauth2::OAuth2Client;

use crate::registry::{DocsAuth, Registry, Sampler};

pub fn register(r: &mut Registry) {
    applications(r);
    emojis(r);
    entitlements(r);
    role_connections(r);
    lobbies(r);
    oauth2(r);
    partner_sdk(r);
    identities(r);
    subscriptions(r);
}

/// `sku_ids` is a `,`-joined string or an array. Turns the spec's example (a string) into an array of IDs.
fn sku_ids(s: &mut Sampler) -> Vec<SkuId> {
    let joined: String = s.query("sku_ids");
    joined
        .split(',')
        .map(|id| serde_json::from_value(serde_json::Value::String(id.to_owned())).unwrap())
        .collect()
}

fn applications(r: &mut Registry) {
    r.op("get_my_application", |_| GetMyApplication);
    r.op("update_my_application", |s| {
        UpdateMyApplication::new(s.body())
    });
    r.op("get_application", |s| {
        GetApplication::new(s.path("application_id"))
    });
    r.op("update_application", |s| {
        UpdateApplication::new(s.path("application_id"), s.body())
    });
    r.op("applications_get_activity_instance", |s| {
        ApplicationsGetActivityInstance::new(
            s.path("application_id"),
            s.path::<String>("instance_id"),
        )
    });
    r.op("upload_application_attachment", |s| {
        // The body is only a file (`file`). The body without files is empty (`{}`), so no type is needed
        let _: serde_json::Value = s.body();
        UploadApplicationAttachment::new(s.path("application_id"), s.file())
    });
}

fn emojis(r: &mut Registry) {
    r.op("list_application_emojis", |s| {
        ListApplicationEmojis::new(s.path("application_id"))
    });
    r.op("create_application_emoji", |s| {
        CreateApplicationEmoji::new(s.path("application_id"), s.body())
    });
    r.op("get_application_emoji", |s| {
        GetApplicationEmoji::new(s.path("application_id"), s.path("emoji_id"))
    });
    r.op("update_application_emoji", |s| {
        UpdateApplicationEmoji::new(s.path("application_id"), s.path("emoji_id"), s.body())
    });
    r.op("delete_application_emoji", |s| {
        DeleteApplicationEmoji::new(s.path("application_id"), s.path("emoji_id"))
    });
}

fn entitlements(r: &mut Registry) {
    r.op("get_entitlements", |s| {
        let sku_ids = sku_ids(s);
        GetEntitlements::new(s.path("application_id"))
            .user_id(s.query("user_id"))
            .sku_ids(sku_ids)
            .guild_id(s.query("guild_id"))
            .before(s.query("before"))
            .after(s.query("after"))
            .limit(s.query("limit"))
            .exclude_ended(s.query("exclude_ended"))
            .exclude_deleted(s.query("exclude_deleted"))
            .only_active(s.query("only_active"))
    });
    r.op("create_entitlement", |s| {
        CreateEntitlement::new(s.path("application_id"), s.body())
    });
    r.op("get_entitlement", |s| {
        GetEntitlement::new(s.path("application_id"), s.path("entitlement_id"))
    });
    r.op("delete_entitlement", |s| {
        DeleteEntitlement::new(s.path("application_id"), s.path("entitlement_id"))
    });
    r.op("consume_entitlement", |s| {
        ConsumeEntitlement::new(s.path("application_id"), s.path("entitlement_id"))
    });
    r.op("get_current_user_application_entitlements", |s| {
        let sku_ids = sku_ids(s);
        GetCurrentUserApplicationEntitlements::new(s.path("application_id"), s.token())
            .sku_ids(sku_ids)
            .exclude_consumed(s.query("exclude_consumed"))
    });
}

fn role_connections(r: &mut Registry) {
    r.op("get_application_role_connections_metadata", |s| {
        GetApplicationRoleConnectionsMetadata::new(s.path("application_id"))
    });
    r.op("update_application_role_connections_metadata", |s| {
        UpdateApplicationRoleConnectionsMetadata::new(s.path("application_id"), s.body())
    });
    r.op("get_application_user_role_connection", |s| {
        GetApplicationUserRoleConnection::new(s.path("application_id"), s.token())
    });
    r.op("update_application_user_role_connection", |s| {
        UpdateApplicationUserRoleConnection::new(s.path("application_id"), s.body(), s.token())
    });
    r.op("delete_application_user_role_connection", |s| {
        DeleteApplicationUserRoleConnection::new(s.path("application_id"), s.token())
    });
}

fn lobbies(r: &mut Registry) {
    r.op("create_lobby", |s| CreateLobby::new(s.body()));
    r.op("create_or_join_lobby", |s| CreateOrJoinLobby::new(s.body()));
    r.op("get_lobby", |s| GetLobby::new(s.path("lobby_id")));
    r.op("edit_lobby", |s| {
        EditLobby::new(s.path("lobby_id"), s.body())
    });
    r.op("delete_lobby", |s| DeleteLobby::new(s.path("lobby_id")));
    r.op("edit_lobby_channel_link", |s| {
        EditLobbyChannelLink::new(s.path("lobby_id"), s.body())
    });
    r.op("leave_lobby", |s| LeaveLobby::new(s.path("lobby_id")));
    r.op("bulk_update_lobby_members", |s| {
        BulkUpdateLobbyMembers::new(s.path("lobby_id"), s.body())
    });
    r.op("add_lobby_member", |s| {
        AddLobbyMember::new(s.path("lobby_id"), s.path("user_id"), s.body())
    });
    r.op("delete_lobby_member", |s| {
        DeleteLobbyMember::new(s.path("lobby_id"), s.path("user_id"))
    });
    r.op("get_lobby_messages", |s| {
        GetLobbyMessages::new(s.path("lobby_id")).limit(s.query("limit"))
    });
    r.op("create_lobby_message", |s| {
        CreateLobbyMessage::new(s.path("lobby_id"), s.body())
    });
    r.op("update_lobby_message_external_moderation_metadata", |s| {
        UpdateLobbyMessageExternalModerationMetadata::new(
            s.path("lobby_id"),
            s.path("message_id"),
            s.body(),
        )
    });
}

fn oauth2(r: &mut Registry) {
    r.op("get_my_oauth2_authorization", |_| GetMyOauth2Authorization);
    r.op("get_my_oauth2_application", |_| GetMyOauth2Application);
    r.op("get_public_keys", |_| GetPublicKeys);
    r.op("get_openid_connect_userinfo", |_| GetOpenidConnectUserinfo);

    // Not in the spec; only in the OAuth2 URLs table of oauth2.mdx
    r.docs_only("POST /oauth2/token", DocsAuth::Client, || {
        CreateOauth2Token::refresh_token(
            OAuth2Client::new(ApplicationId::new(1), "secret"),
            "refresh",
        )
    });
    r.docs_only("POST /oauth2/token/revoke", DocsAuth::Client, || {
        RevokeOauth2Token::refresh_token(
            OAuth2Client::new(ApplicationId::new(1), "secret"),
            "token",
        )
    });
}

fn partner_sdk(r: &mut Registry) {
    r.op("update_user_message_external_moderation_metadata", |s| {
        UpdateUserMessageExternalModerationMetadata::new(
            s.path("user_id_1"),
            s.path("user_id_2"),
            s.path("message_id"),
            s.body(),
        )
    });
    r.op("partner_sdk_unmerge_provisional_account", |s| {
        PartnerSdkUnmergeProvisionalAccount::new(s.body())
    });
    r.op("bot_partner_sdk_unmerge_provisional_account", |s| {
        BotPartnerSdkUnmergeProvisionalAccount::new(s.body())
    });
    r.op("partner_sdk_token", |s| PartnerSdkToken::new(s.body()));
    r.op("bot_partner_sdk_token", |s| {
        BotPartnerSdkToken::new(s.body())
    });
}

/// Social SDK application identities (not in the spec; only in application-identity-profile.mdx).
fn identities(r: &mut Registry) {
    const APP: ApplicationId = ApplicationId::new(1);
    const USER: UserId = UserId::new(2);
    r.docs_only(
        "PATCH /applications/{}/users/{}/identities/{}/profile",
        DocsAuth::Bot,
        || UpdateApplicationIdentityProfile::new(APP, USER, "ext", Default::default()),
    );
    r.docs_only(
        "GET /applications/{}/users/{}/identities/{}/profile",
        DocsAuth::Bot,
        || GetApplicationIdentityProfile::new(APP, USER, "ext"),
    );
    r.docs_only(
        "GET /users/{}/application-identities/{}",
        DocsAuth::Bot,
        || GetApplicationIdentitiesByUserId::new(USER, APP),
    );
    r.docs_only(
        "GET /applications/{}/application-identities/{}/{}",
        DocsAuth::Bot,
        || GetApplicationIdentitiesByExternalId::new(APP, "STEAM", "ext").provider_id("p"),
    );
    r.docs_only(
        "POST /users/{}/application-identities/{}/{}/{}/delete",
        DocsAuth::Bot,
        || DeleteApplicationIdentity::new(USER, APP, "STEAM", "ext"),
    );
}

fn subscriptions(r: &mut Registry) {
    // Not in the spec; only in sku.mdx
    r.docs_only("GET /applications/{}/skus", DocsAuth::Bot, || {
        ListSkus::new(ApplicationId::new(1))
    });
    // Not in the spec; only in application-commands.mdx
    r.docs_only_exclude(
        "PUT /applications/{}/guilds/{}/commands/permissions",
        "Batch Edit Application Command Permissions. The official docs say it was disabled \
         with Permissions v2 (use the per-command Edit Application Command Permissions instead)",
    );

    r.op("get_sku_subscriptions", |s| {
        GetSkuSubscriptions::new(s.path("sku_id"))
            .before(s.query("before"))
            .after(s.query("after"))
            .limit(s.query("limit"))
            .user_id(s.query("user_id"))
    });
    r.op("get_sku_subscription", |s| {
        GetSkuSubscription::new(s.path("sku_id"), s.path("subscription_id"))
            .user_id(s.query("user_id"))
    });
}
