//! アプリケーションまわりの型。
//!
//! アプリ情報そのもの ([`Application`]) はこのファイルにある。
//!
//! - `activity`: 埋め込みのアクティビティの実行中のインスタンス。
//! - `connection`: ユーザーが連携している外部のアカウント。
//! - `entitlement`: エンタイトルメント。
//! - `identity`: Social SDK のアプリの身元と、そのプロフィール。
//! - `lobby`: ロビー (Social SDK)。
//! - `oauth2`: `OAuth2` と `OpenID` Connect、Social SDK の仮アカウントのトークン。
//! - `role_connection`: ロールの連携。
//! - `sku`: SKU (アプリが売る有料の商品)。
//! - `subscription`: サブスクリプション。
//! - `team`: 開発者のチーム。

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

/// アプリケーション。
///
/// `GET /applications/@me` / `GET /oauth2/applications/@me` (自分のアプリ。`owner` や `team`
/// などの項目も入る)、`GET /oauth2/@me` の `application`、メッセージの `application`
/// (一部の項目だけ)、添付 (クリップ) の `application` で届く。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Application {
    pub id: ApplicationId,
    pub name: String,
    /// アイコンの画像のハッシュ。
    pub icon: Option<String>,
    pub description: String,
    #[serde(rename = "type", skip_serializing_if = "Option::is_none")]
    pub kind: Option<ApplicationType>,
    /// Rich Presence の招待に出す画像のハッシュ。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cover_image: Option<String>,
    /// Discord で売っているゲームのとき、その SKU。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub primary_sku_id: Option<SkuId>,
    /// 公開されているフラグ (31 ビットまで。それより上は `flags_new` にだけ入る)。
    #[serde(default)]
    pub flags: ApplicationFlags,
    /// すべてのフラグを数値の文字列にしたもの。[`Application::all_flags`] で読む。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub flags_new: Option<String>,
    /// アプリケーションの bot。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bot: Option<User>,
    /// Discord で売っているゲームのとき、ストアのページの URL の一部。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub slug: Option<String>,
    /// 公式ドキュメントにない項目。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub conjure_project_id: Option<GenericId>,
    /// 公式ドキュメントにない項目。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub vibegrations_project_id: Option<GenericId>,
    /// 結びつけたサーバー (サポートサーバーなど)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub guild_id: Option<GuildId>,
    /// RPC の接続元の URL (RPC を使うとき)。
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub rpc_origins: Vec<String>,
    /// `false` なら、持ち主しかサーバーに入れられない。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bot_public: Option<bool>,
    /// `true` なら、OAuth2 の認可コードの流れを終えたときだけ bot がサーバーに入る。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bot_require_code_grant: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub terms_of_service_url: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub privacy_policy_url: Option<String>,
    /// 自前のインストール用 URL。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub custom_install_url: Option<String>,
    /// アプリ内のインストールのリンクの設定。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub install_params: Option<InstallParams>,
    /// インストール先 (サーバー・ユーザー) ごとの既定のスコープと権限。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub integration_types_config: Option<IntegrationTypesConfig>,
    /// interaction の署名を確かめる公開鍵 (16 進)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub verify_key: Option<String>,
    /// アクティビティに参加できる人数の上限 (仕様では -1 も取りうる)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_participants: Option<i32>,
    /// アプリの内容を表すタグ (5 つまで)。
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub tags: Vec<String>,
    /// `OAuth2` のリダイレクト先。
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub redirect_uris: Vec<String>,
    /// interaction を HTTP で受け取る URL。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub interactions_endpoint_url: Option<String>,
    /// ロールの連携の確認に使う URL。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub role_connections_verification_url: Option<String>,
    /// 持ち主 (一部の項目だけ)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub owner: Option<User>,
    /// チームが持つアプリなら、そのチーム。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub team: Option<Team>,
    /// 結びつけたサーバー (一部の項目だけ。公式ドキュメントにだけある)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub guild: Option<ApplicationGuild>,
    /// 入っているサーバーのおおよその数。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub approximate_guild_count: Option<u32>,
    /// ユーザーにインストールした人のおおよその数。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub approximate_user_install_count: Option<u32>,
    /// `OAuth2` で認可した人のおおよその数。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub approximate_user_authorization_count: Option<u32>,
    /// Webhook のイベントを受け取る URL。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub event_webhooks_url: Option<String>,
    /// Webhook のイベントが有効か。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub event_webhooks_status: Option<ApplicationEventWebhookStatus>,
    /// 受け取る Webhook のイベントの種類。
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub event_webhooks_types: Vec<WebhookEventType>,
    /// interaction の中身を調べるか (公式ドキュメントにない)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub explicit_content_filter: Option<ApplicationExplicitContentFilter>,
    /// このアプリが求められる `OAuth2` のスコープ (公式ドキュメントにない)。
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub eligible_oauth2_scopes: Vec<OAuth2Scope>,
    /// 公式ドキュメントの `GET /oauth2/@me` の例にだけある項目 (意味は書かれていない)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hook: Option<bool>,
}

/// アプリに結びつけたサーバー (一部の項目だけ)。
///
/// 公式ドキュメントは「一部の項目だけのサーバー」とだけ書き、どの項目が入るかは書いていない。
/// どのサーバーの形にもある項目だけを読む。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ApplicationGuild {
    pub id: GuildId,
    pub name: String,
    /// アイコンの画像のハッシュ。
    pub icon: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// 招待の背景の画像のハッシュ。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub splash: Option<String>,
    /// バナーの画像のハッシュ。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub banner: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub features: Vec<GuildFeature>,
}

int_enum! {
    /// Webhook のイベントが有効か。
    pub enum ApplicationEventWebhookStatus: u8 {
        /// 開発者が無効にした (既定)。
        Disabled = 1,
        /// 開発者が有効にした。
        Enabled = 2,
        /// Discord が無効にした (使われていないときなど)。
        DisabledByDiscord = 3,
    }
}

int_enum! {
    /// interaction の中身を調べるか (公式ドキュメントにない)。
    pub enum ApplicationExplicitContentFilter: u8 {
        /// サーバーの設定に従う。
        Inherit = 0,
        /// いつも調べる。
        Always = 1,
    }
}

str_enum! {
    /// Webhook で受け取るイベントの種類。
    ///
    /// 値は公式の仕様と公式ドキュメント (developers/events/webhook-events.mdx の Event Types) から。
    pub enum WebhookEventType {
        /// アプリが認可された。
        ApplicationAuthorized = "APPLICATION_AUTHORIZED",
        /// アプリの認可が取り消された。
        ApplicationDeauthorized = "APPLICATION_DEAUTHORIZED",
        /// エンタイトルメントができた。
        EntitlementCreate = "ENTITLEMENT_CREATE",
        /// エンタイトルメントが変わった。
        EntitlementUpdate = "ENTITLEMENT_UPDATE",
        /// エンタイトルメントが消された。
        EntitlementDelete = "ENTITLEMENT_DELETE",
        /// クエストに参加した (今は使えない)。
        QuestUserEnrollment = "QUEST_USER_ENROLLMENT",
        /// ロビーでメッセージが送られた。
        LobbyMessageCreate = "LOBBY_MESSAGE_CREATE",
        /// ロビーのメッセージが変わった。
        LobbyMessageUpdate = "LOBBY_MESSAGE_UPDATE",
        /// ロビーのメッセージが消された。
        LobbyMessageDelete = "LOBBY_MESSAGE_DELETE",
        /// Social SDK の使用中に DM が送られた。
        GameDirectMessageCreate = "GAME_DIRECT_MESSAGE_CREATE",
        /// Social SDK の使用中に DM が変わった。
        GameDirectMessageUpdate = "GAME_DIRECT_MESSAGE_UPDATE",
        /// Social SDK の使用中に DM が消された。
        GameDirectMessageDelete = "GAME_DIRECT_MESSAGE_DELETE",
    }
}

/// アプリの設定を変える (`PATCH /applications/@me`)。
///
/// 送った項目だけが変わる。
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct EditApplication {
    /// 説明。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<EditApplicationDescription>,
    /// アイコン (data URI。null で消す)。
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub icon: Nullable<String>,
    /// Rich Presence の招待に出す画像 (data URI。null で消す)。
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub cover_image: Nullable<String>,
    /// アプリを持つチーム (公式ドキュメントにない)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub team_id: Option<TeamId>,
    /// フラグ (変えられるのは `GATEWAY_PRESENCE_LIMITED`, `GATEWAY_GUILD_MEMBERS_LIMITED`,
    /// `GATEWAY_MESSAGE_CONTENT_LIMITED` だけ)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub flags: Option<ApplicationFlags>,
    /// interaction を HTTP で受け取る URL。
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub interactions_endpoint_url: Nullable<String>,
    /// interaction の中身を調べるか (公式ドキュメントにない)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub explicit_content_filter: Option<ApplicationExplicitContentFilter>,
    /// アクティビティに参加できる人数の上限 (公式ドキュメントにない。-1 も取りうる)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_participants: Option<i32>,
    /// 種類 (公式ドキュメントにない)。
    #[serde(rename = "type", skip_serializing_if = "Option::is_none")]
    pub kind: Option<ApplicationType>,
    /// アプリの内容を表すタグ (1 つ 20 文字まで、5 つまで)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tags: Option<Vec<String>>,
    /// 自前のインストール用 URL。
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub custom_install_url: Nullable<String>,
    /// アプリ内のインストールのリンクの設定。
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub install_params: Nullable<InstallParams>,
    /// ロールの連携の確認に使う URL。
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub role_connections_verification_url: Nullable<String>,
    /// インストール先ごとの既定のスコープと権限。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub integration_types_config: Option<IntegrationTypesConfig>,
    /// Webhook のイベントを有効にするか (`Disabled` か `Enabled` だけ)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub event_webhooks_status: Option<ApplicationEventWebhookStatus>,
    /// Webhook のイベントを受け取る URL。
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub event_webhooks_url: Nullable<String>,
    /// 受け取る Webhook のイベントの種類。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub event_webhooks_types: Option<Vec<WebhookEventType>>,
}

/// アプリの説明 (変えるとき)。
///
/// 公式ドキュメントでは文字列、仕様では言語ごとの訳つきのオブジェクト。どちらでも送れる。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(untagged)]
#[non_exhaustive]
pub enum EditApplicationDescription {
    /// 文字列だけ。
    Plain(String),
    /// 言語ごとの訳つき (仕様にだけある形)。
    Localized {
        /// 既定の説明 (400 文字まで)。
        default: String,
        /// 言語ごとの説明。
        #[serde(skip_serializing_if = "Option::is_none")]
        localizations: Option<HashMap<Locale, String>>,
    },
}

impl Application {
    /// すべてのフラグ。`flags_new` があればそれを、なければ `flags` を使う。
    #[must_use]
    pub fn all_flags(&self) -> ApplicationFlags {
        self.flags_new
            .as_deref()
            .and_then(|s| s.parse().ok())
            .map_or(self.flags, ApplicationFlags::from_bits)
    }
}

int_enum! {
    /// アプリケーションの種類。
    pub enum ApplicationType: u8 {
        /// サーバーのロールのサブスクリプション。
        GuildRoleSubscriptions = 4,
    }
}

flags! {
    /// アプリケーションのフラグ。
    ///
    /// ビットは公式ドキュメント (developers/resources/application.mdx の Application Flags) から。
    pub struct ApplicationFlags: u64 {
        /// 自動モデレーションの API を使っている。
        const APPLICATION_AUTO_MODERATION_RULE_CREATE_BADGE = 1 << 6;
        /// プレゼンスの intent (100 サーバー以上)。
        const GATEWAY_PRESENCE = 1 << 12;
        /// プレゼンスの intent (100 サーバー未満)。
        const GATEWAY_PRESENCE_LIMITED = 1 << 13;
        /// メンバーの intent (100 サーバー以上)。
        const GATEWAY_GUILD_MEMBERS = 1 << 14;
        /// メンバーの intent (100 サーバー未満)。
        const GATEWAY_GUILD_MEMBERS_LIMITED = 1 << 15;
        /// 急に増えたため認証が止まっている。
        const VERIFICATION_PENDING_GUILD_LIMIT = 1 << 16;
        /// Discord の中に埋め込まれるアプリ。
        const EMBEDDED = 1 << 17;
        /// メッセージの内容の intent (100 サーバー以上)。
        const GATEWAY_MESSAGE_CONTENT = 1 << 18;
        /// メッセージの内容の intent (100 サーバー未満)。
        const GATEWAY_MESSAGE_CONTENT_LIMITED = 1 << 19;
        /// グローバルなコマンドを登録している。
        const APPLICATION_COMMAND_BADGE = 1 << 23;
    }
}

/// アプリ内のインストールのリンクの設定。
///
/// 送るとき (仕様では、どちらの項目も省ける) も同じ型。
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct InstallParams {
    /// サーバーに入れるときのスコープ (送るときは `applications.commands` と `bot` だけ)。
    #[serde(default)]
    pub scopes: Vec<OAuth2Scope>,
    /// bot のロールに求める権限。
    #[serde(default)]
    pub permissions: Permissions,
}

int_enum! {
    /// アプリのインストール先。
    pub enum ApplicationIntegrationType: u8 {
        /// サーバー。
        GuildInstall = 0,
        /// ユーザー。
        UserInstall = 1,
    }
}

/// インストール先ごとの設定 (JSON ではインストール先の値 `"0"` / `"1"` を鍵にした辞書)。
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct IntegrationTypesConfig {
    /// サーバーへのインストール (`"0"`)。
    #[serde(rename = "0", skip_serializing_if = "Option::is_none")]
    pub guild_install: Option<IntegrationTypeConfig>,
    /// ユーザーへのインストール (`"1"`)。
    #[serde(rename = "1", skip_serializing_if = "Option::is_none")]
    pub user_install: Option<IntegrationTypeConfig>,
    /// まだ知らないインストール先。
    #[serde(flatten)]
    pub other: BTreeMap<String, IntegrationTypeConfig>,
}

/// 1 つのインストール先の設定。
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct IntegrationTypeConfig {
    /// アプリ内のインストールのリンクの設定。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub oauth2_install_params: Option<InstallParams>,
}

str_enum! {
    /// `OAuth2` のスコープ。
    ///
    /// 値は公式の仕様と公式ドキュメント (developers/topics/oauth2.mdx の `OAuth2` Scopes) から
    /// (`identify.premium` と `sdk.*` はドキュメントだけにある)。
    pub enum OAuth2Scope {
        /// 「最近遊んだもの」を読む。
        ActivitiesRead = "activities.read",
        /// アクティビティを変える。
        ActivitiesWrite = "activities.write",
        /// アクティビティの招待を送る。
        ActivitiesInvitesWrite = "activities.invites.write",
        /// アプリのビルドを読む。
        ApplicationsBuildsRead = "applications.builds.read",
        /// アプリのビルドを上げる。
        ApplicationsBuildsUpload = "applications.builds.upload",
        /// サーバーでコマンドを使う。
        ApplicationsCommands = "applications.commands",
        /// コマンドの権限を変える。
        ApplicationsCommandsPermissionsUpdate = "applications.commands.permissions.update",
        /// Bearer トークンでコマンドを変える (client credentials のときだけ)。
        ApplicationsCommandsUpdate = "applications.commands.update",
        /// エンタイトルメントを読む。
        ApplicationsEntitlements = "applications.entitlements",
        /// ストアの情報を読み書きする。
        ApplicationsStoreUpdate = "applications.store.update",
        /// bot をサーバーに入れる。
        Bot = "bot",
        /// 連携しているアカウントを読む。
        Connections = "connections",
        /// DM とグループ DM の情報を読む。
        DmChannelsRead = "dm_channels.read",
        /// メールアドレスを読む。
        Email = "email",
        /// グループ DM に入れる。
        GdmJoin = "gdm.join",
        /// 参加しているサーバーを読む。
        Guilds = "guilds",
        /// サーバーに入れる。
        GuildsJoin = "guilds.join",
        /// サーバーでのメンバー情報を読む。
        GuildsMembersRead = "guilds.members.read",
        /// `/users/@me` を読む (メールアドレスは除く)。
        Identify = "identify",
        /// Nitro の種類を読む。
        IdentifyPremium = "identify.premium",
        /// ローカルの RPC で、すべてのメッセージを読む。
        MessagesRead = "messages.read",
        /// `OpenID` Connect。
        Openid = "openid",
        /// フレンドなどの関係を読む。
        RelationshipsRead = "relationships.read",
        /// ロールの連携の情報を書く。
        RoleConnectionsWrite = "role_connections.write",
        /// ローカルの RPC でクライアントを操作する。
        Rpc = "rpc",
        /// ローカルの RPC でアクティビティを変える。
        RpcActivitiesWrite = "rpc.activities.write",
        /// ローカルの RPC で通知を受け取る。
        RpcNotificationsRead = "rpc.notifications.read",
        /// ローカルの RPC で画面共有の状態を読む。
        RpcScreenshareRead = "rpc.screenshare.read",
        /// ローカルの RPC で画面共有の設定を変える。
        RpcScreenshareWrite = "rpc.screenshare.write",
        /// ローカルの RPC でカメラの状態を読む。
        RpcVideoRead = "rpc.video.read",
        /// ローカルの RPC でカメラの設定を変える。
        RpcVideoWrite = "rpc.video.write",
        /// ローカルの RPC でボイスの設定を読む。
        RpcVoiceRead = "rpc.voice.read",
        /// ローカルの RPC でボイスの設定を変える。
        RpcVoiceWrite = "rpc.voice.write",
        /// ユーザーの代わりにボイスに繋ぐ。
        Voice = "voice",
        /// Webhook を作る (トークンの応答で返る)。
        WebhookIncoming = "webhook.incoming",
        /// Social SDK のプレゼンス・フレンドの機能 (公式ドキュメントの Social SDK の
        /// developers/discord-social-sdk/core-concepts/oauth2-scopes.mdx にだけある)。
        SdkSocialLayerPresence = "sdk.social_layer_presence",
        /// Social SDK の通信の機能 (ロビー・メッセージなど。`sdk.social_layer_presence` を含む。
        /// 公式ドキュメントの Social SDK にだけある)。
        SdkSocialLayer = "sdk.social_layer",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decodes_integration_types_config() {
        // 公式ドキュメントの Application の例の一部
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
        // 公式ドキュメントの Application の例 (`install_params` と、チームのメンバーの `role` は足した)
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
