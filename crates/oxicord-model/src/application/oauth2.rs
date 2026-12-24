//! `OAuth2` and `OpenID` Connect, and tokens for Social SDK provisional accounts.
//!
//! Fields and values are from the `OpenAPI` spec and the official docs (developers/topics/oauth2.mdx and
//! developers/discord-social-sdk/development-guides/provisional-accounts/*.mdx).
//!
//! Types holding tokens or secret strings redact them in `Debug` so they do not appear in logs.

use serde::{Deserialize, Serialize};

use crate::{
    Application, ApplicationId, BearerToken, Guild, Locale, OAuth2Scope, Timestamp, User, UserId,
    Webhook,
};

/// The current authorization info (`GET /oauth2/@me`; used with a Bearer token).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CurrentAuthorization {
    /// The authorized app (partial).
    pub application: Application,
    /// When the access token expires.
    pub expires: Timestamp,
    /// The authorized scopes.
    pub scopes: Vec<OAuth2Scope>,
    /// The user who authorized it (only with the `identify` scope).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub user: Option<User>,
}

/// The public keys for verifying `OpenID` Connect ID tokens (`GET /oauth2/keys`; a JWK Set).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct OAuth2Keys {
    pub keys: Vec<OAuth2Key>,
}

/// A public key (JWK; RFC 7517).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct OAuth2Key {
    /// The key type (such as `RSA`).
    pub kty: String,
    /// The intended use (such as `sig`).
    #[serde(rename = "use")]
    pub usage: String,
    /// The key ID.
    pub kid: String,
    /// The RSA modulus (Base64url).
    pub n: String,
    /// The RSA public exponent (Base64url).
    pub e: String,
    /// The signature algorithm (such as `RS256`).
    pub alg: String,
}

/// `OpenID` Connect user info (`GET /oauth2/userinfo`; requires the `openid` scope).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct OpenIdUserInfo {
    /// The user ID.
    pub sub: UserId,
    /// The email address (with the `email` scope).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub email: Option<String>,
    /// Whether the email address is verified.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub email_verified: Option<bool>,
    /// The username.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub preferred_username: Option<String>,
    /// The display name.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub nickname: Option<String>,
    /// The avatar image URL.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub picture: Option<String>,
    /// The locale.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub locale: Option<Locale>,
}

/// An access token response.
///
/// Arrives from the `OAuth2` token URL (`POST /oauth2/token`) and the Social SDK provisional account tokens
/// (`POST /partner-sdk/token`, `POST /partner-sdk/token/bot`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AccessToken {
    /// The token type (`Bearer`).
    pub token_type: String,
    pub access_token: BearerToken,
    /// Seconds until it expires.
    pub expires_in: u32,
    /// The authorized scopes (space-separated; `bot` is not included).
    pub scope: String,
    /// A token for refreshing the access token.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub refresh_token: Option<RefreshToken>,
    /// The `OpenID` Connect ID token (with the `openid` scope, and for provisional accounts).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id_token: Option<IdToken>,
    /// The authorized scopes (only in the `OpenAPI` spec's provisional account response).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub scopes: Option<Vec<OAuth2Scope>>,
    /// When it expires (Unix time in seconds; only in the `OpenAPI` spec's provisional account response).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub expires_at_s: Option<i64>,
    /// The guild the bot was added to (with the `bot` scope, when using the authorization code flow).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub guild: Option<Box<Guild>>,
    /// The created webhook (with the `webhook.incoming` scope; includes the token and URL).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub webhook: Option<Box<Webhook>>,
}

secret_string! {
    /// An `OAuth2` refresh token (for refreshing the access token).
    pub struct RefreshToken;
}

secret_string! {
    /// An `OpenID` Connect ID token (JWT).
    pub struct IdToken;
}

/// Lets a token response be passed as-is to endpoints called with its access token.
impl From<&AccessToken> for BearerToken {
    fn from(token: &AccessToken) -> Self {
        token.access_token.clone()
    }
}

secret_string! {
    /// An `OAuth2` client secret (`client_secret`).
    pub struct ClientSecret;
}

impl From<&String> for ClientSecret {
    fn from(value: &String) -> Self {
        Self::new(value.as_str())
    }
}

impl From<&ClientSecret> for ClientSecret {
    fn from(secret: &ClientSecret) -> Self {
        secret.clone()
    }
}

secret_string! {
    /// An `OAuth2` authorization code (the `code` attached to the redirect; exchanged for a token).
    pub struct AuthorizationCode;
}

secret_string! {
    /// A PKCE (RFC 7636) `code_verifier`.
    pub struct CodeVerifier;
}

secret_string! {
    /// An external authentication token used for provisional accounts.
    pub struct ExternalAuthToken;
}

str_enum! {
    /// The kind of external authentication used for provisional accounts.
    ///
    /// Values are from the `OpenAPI` spec and the official docs
    /// (developers/discord-social-sdk/development-guides/provisional-accounts/identity-providers.mdx).
    pub enum ExternalAuthType {
        /// An `OpenID` Connect ID token.
        Oidc = "OIDC",
        /// An Epic Online Services access token.
        EpicOnlineServicesAccessToken = "EPIC_ONLINE_SERVICES_ACCESS_TOKEN",
        /// An Epic Online Services ID token.
        EpicOnlineServicesIdToken = "EPIC_ONLINE_SERVICES_ID_TOKEN",
        /// A Steam session ticket.
        SteamSessionTicket = "STEAM_SESSION_TICKET",
        /// A Unity Services ID token.
        UnityServicesIdToken = "UNITY_SERVICES_ID_TOKEN",
        /// The access token of a user authenticated via the bot token endpoint.
        DiscordBotIssuedAccessToken = "DISCORD_BOT_ISSUED_ACCESS_TOKEN",
        /// A Sign in with Apple ID token.
        AppleIdToken = "APPLE_ID_TOKEN",
        /// A `PlayStation` Network ID token.
        PlaystationNetworkIdToken = "PLAYSTATION_NETWORK_ID_TOKEN",
    }
}

/// Gets a provisional account token via external authentication (`POST /partner-sdk/token`), or unmerges a
/// provisional account (`POST /partner-sdk/provisional-accounts/unmerge`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProvisionalAccountToken {
    /// The app ID (client ID).
    pub client_id: ApplicationId,
    /// The client secret (not needed for public clients).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub client_secret: Option<ClientSecret>,
    /// The external authentication token.
    pub external_auth_token: ExternalAuthToken,
    pub external_auth_type: ExternalAuthType,
}

/// Gets a provisional account token with a bot token (`POST /partner-sdk/token/bot`).
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct BotProvisionalAccountToken {
    /// A previously created provisional account (only in the `OpenAPI` spec).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub provisional_user_id: Option<UserId>,
    /// The game-side user ID (up to 1024 characters).
    pub external_user_id: String,
    /// The desired display name for the provisional account (1-32 characters).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub preferred_global_name: Option<String>,
}

/// Unmerges a provisional account with a bot token (`POST /partner-sdk/provisional-accounts/unmerge/bot`).
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct BotUnmergeProvisionalAccount {
    /// The game-side user ID (up to 1024 characters).
    pub external_user_id: String,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decodes_documented_authorization_info() {
        // The Get Current Authorization Information example from the official docs
        let info: CurrentAuthorization = serde_json::from_str(
            r#"{
              "application": {
                "id": "159799960412356608",
                "name": "AIRHORN SOLUTIONS",
                "icon": "f03590d3eb764081d154a66340ea7d6d",
                "description": "",
                "hook": true,
                "bot_public": true,
                "bot_require_code_grant": false,
                "verify_key": "c8cde6a3c8c6e49d86af3191287b3ce255872be1fff6dc285bdb420c06a2c3c8"
              },
              "scopes": ["guilds.join", "identify"],
              "expires": "2021-01-23T02:33:17.017000+00:00",
              "user": {
                "id": "268473310986240001",
                "username": "discord",
                "avatar": "f749bb0cbeeb26ef21eca719337d20f1",
                "discriminator": "0",
                "global_name": "Discord",
                "public_flags": 131072
              }
            }"#,
        )
        .unwrap();
        assert_eq!(
            info.application.id,
            ApplicationId::new(159_799_960_412_356_608)
        );
        assert_eq!(info.application.hook, Some(true));
        assert_eq!(info.application.bot_public, Some(true));
        assert_eq!(
            info.scopes,
            vec![OAuth2Scope::GuildsJoin, OAuth2Scope::Identify]
        );
        assert_eq!(info.user.unwrap().username, "discord");
    }

    #[test]
    fn decodes_token_responses_and_hides_secrets() {
        // The Access Token Response example from the official docs
        let token: AccessToken = serde_json::from_str(
            r#"{
              "access_token": "6qrZcUqja7812RVdnEKjpzOL4CvHBFG",
              "token_type": "Bearer",
              "expires_in": 604800,
              "refresh_token": "D43f5y0ahjqew82jZ4NViEr2YafMKhue",
              "scope": "identify"
            }"#,
        )
        .unwrap();
        assert_eq!(token.expires_in, 604_800);
        assert_eq!(token.id_token, None);
        let shown = format!("{token:?}");
        assert!(
            !shown.contains("6qrZcUqja7812RVdnEKjpzOL4CvHBFG"),
            "{shown}"
        );
        assert!(
            !shown.contains("D43f5y0ahjqew82jZ4NViEr2YafMKhue"),
            "{shown}"
        );

        // A provisional account token (in the shape of the official docs' example)
        let provisional: AccessToken = serde_json::from_str(
            r#"{
              "access_token": "a",
              "id_token": "b",
              "token_type": "Bearer",
              "expires_in": 604800,
              "scope": "sdk.social_layer"
            }"#,
        )
        .unwrap();
        assert_eq!(
            provisional.id_token.as_ref().map(IdToken::expose),
            Some("b")
        );
    }

    #[test]
    fn decodes_user_info_and_keys() {
        let info: OpenIdUserInfo = serde_json::from_str(
            r#"{"sub": "80351110224678912", "email": null, "email_verified": false,
                "preferred_username": "nelly", "nickname": "Nelly",
                "picture": "https://cdn.discordapp.com/avatars/1/a.png", "locale": "en-US"}"#,
        )
        .unwrap();
        assert_eq!(info.sub, UserId::new(80_351_110_224_678_912));
        assert_eq!(info.locale, Some(Locale::EnglishUs));
        let keys: OAuth2Keys = serde_json::from_str(
            r#"{"keys": [{"kty": "RSA", "use": "sig", "kid": "k", "n": "AQAB", "e": "AQAB", "alg": "RS256"}]}"#,
        )
        .unwrap();
        assert_eq!(keys.keys[0].usage, "sig");
    }

    #[test]
    fn hides_secrets_in_requests() {
        let body = ProvisionalAccountToken {
            client_id: ApplicationId::new(1),
            client_secret: Some("secret-value".into()),
            external_auth_token: "external-token".into(),
            external_auth_type: ExternalAuthType::Oidc,
        };
        let shown = format!("{body:?}");
        assert!(!shown.contains("secret-value") && !shown.contains("external-token"));
        assert_eq!(
            serde_json::to_value(&body).unwrap()["external_auth_type"],
            "OIDC"
        );
    }

    #[test]
    fn hides_oauth2_secrets() {
        let shown = format!(
            "{:?} {:?} {:?}",
            ClientSecret::new("secret-client"),
            AuthorizationCode::new("secret-code"),
            CodeVerifier::new("secret-verifier"),
        );
        assert!(!shown.contains("secret-"), "{shown}");
        assert_eq!(
            serde_json::to_string(&AuthorizationCode::new("c")).unwrap(),
            r#""c""#
        );
    }
}
