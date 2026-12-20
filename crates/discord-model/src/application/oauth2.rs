//! `OAuth2` と `OpenID` Connect、Social SDK の仮アカウントのトークン。
//!
//! 項目と値は公式の仕様と公式ドキュメント (developers/topics/oauth2.mdx と、
//! developers/discord-social-sdk/development-guides/provisional-accounts/*.mdx) から。
//!
//! トークンや秘密の文字列を持つ型は、ログに出さないよう Debug で伏せ字にする。

use std::fmt;

use serde::{Deserialize, Serialize};

use crate::{
    Application, ApplicationId, Guild, Locale, OAuth2Scope, Timestamp, User, UserId, Webhook,
};

/// 今の認可の情報 (`GET /oauth2/@me`。Bearer トークンで使う)。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CurrentAuthorization {
    /// 認可されたアプリ (一部の項目だけ)。
    pub application: Application,
    /// アクセストークンが切れる時刻。
    pub expires: Timestamp,
    /// 認可されたスコープ。
    pub scopes: Vec<OAuth2Scope>,
    /// 認可した人 (`identify` のスコープがあるときだけ)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub user: Option<User>,
}

/// `OpenID` Connect の ID トークンを確かめる公開鍵の一覧 (`GET /oauth2/keys`。JWK Set)。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct OAuth2Keys {
    pub keys: Vec<OAuth2Key>,
}

/// 公開鍵 (JWK。RFC 7517)。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct OAuth2Key {
    /// 鍵の種類 (`RSA` など)。
    pub kty: String,
    /// 使い道 (`sig` など)。
    #[serde(rename = "use")]
    pub usage: String,
    /// 鍵の ID。
    pub kid: String,
    /// RSA の法 (Base64url)。
    pub n: String,
    /// RSA の公開指数 (Base64url)。
    pub e: String,
    /// 署名のアルゴリズム (`RS256` など)。
    pub alg: String,
}

/// `OpenID` Connect のユーザー情報 (`GET /oauth2/userinfo`。`openid` のスコープが要る)。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct OpenIdUserInfo {
    /// ユーザーの ID。
    pub sub: UserId,
    /// メールアドレス (`email` のスコープがあるとき)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub email: Option<String>,
    /// メールアドレスを確認済みか。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub email_verified: Option<bool>,
    /// ユーザー名。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub preferred_username: Option<String>,
    /// 表示名。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub nickname: Option<String>,
    /// アバターの画像の URL。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub picture: Option<String>,
    /// 言語。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub locale: Option<Locale>,
}

/// アクセストークンの応答。
///
/// `OAuth2` のトークンの URL (`POST /oauth2/token`) と、Social SDK の仮アカウントのトークン
/// (`POST /partner-sdk/token`, `POST /partner-sdk/token/bot`) で届く。
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AccessToken {
    /// トークンの種類 (`Bearer`)。
    pub token_type: String,
    pub access_token: String,
    /// 切れるまでの秒数。
    pub expires_in: u32,
    /// 認可されたスコープ (空白区切り。`bot` は入らない)。
    pub scope: String,
    /// アクセストークンを作り直すためのトークン。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub refresh_token: Option<String>,
    /// `OpenID` Connect の ID トークン (`openid` のスコープのときと、仮アカウントのとき)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id_token: Option<String>,
    /// 認可されたスコープ (仕様の仮アカウントの応答にだけある)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub scopes: Option<Vec<OAuth2Scope>>,
    /// 切れる時刻 (Unix 時刻の秒。仕様の仮アカウントの応答にだけある)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub expires_at_s: Option<i64>,
    /// bot を入れたサーバー (`bot` のスコープで、認可コードの流れを使ったとき)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub guild: Option<Box<Guild>>,
    /// 作った Webhook (`webhook.incoming` のスコープのとき。トークンと URL が入る)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub webhook: Option<Box<Webhook>>,
}

impl fmt::Debug for AccessToken {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("AccessToken")
            .field("token_type", &self.token_type)
            .field("access_token", &"<redacted>")
            .field("expires_in", &self.expires_in)
            .field("scope", &self.scope)
            .field(
                "refresh_token",
                &self.refresh_token.as_ref().map(|_| "<redacted>"),
            )
            .field("id_token", &self.id_token.as_ref().map(|_| "<redacted>"))
            .field("scopes", &self.scopes)
            .field("expires_at_s", &self.expires_at_s)
            .field("guild", &self.guild)
            .field("webhook", &self.webhook)
            .finish()
    }
}

str_enum! {
    /// 仮アカウントに使う、外部の認証の種類。
    ///
    /// 値は公式の仕様と公式ドキュメント
    /// (developers/discord-social-sdk/development-guides/provisional-accounts/identity-providers.mdx) から。
    pub enum ExternalAuthType {
        /// `OpenID` Connect の ID トークン。
        Oidc = "OIDC",
        /// Epic Online Services のアクセストークン。
        EpicOnlineServicesAccessToken = "EPIC_ONLINE_SERVICES_ACCESS_TOKEN",
        /// Epic Online Services の ID トークン。
        EpicOnlineServicesIdToken = "EPIC_ONLINE_SERVICES_ID_TOKEN",
        /// Steam のセッションのチケット。
        SteamSessionTicket = "STEAM_SESSION_TICKET",
        /// Unity Services の ID トークン。
        UnityServicesIdToken = "UNITY_SERVICES_ID_TOKEN",
        /// bot のトークンのエンドポイントで認証したユーザーのアクセストークン。
        DiscordBotIssuedAccessToken = "DISCORD_BOT_ISSUED_ACCESS_TOKEN",
        /// Apple でサインインした ID トークン。
        AppleIdToken = "APPLE_ID_TOKEN",
        /// `PlayStation` Network の ID トークン。
        PlaystationNetworkIdToken = "PLAYSTATION_NETWORK_ID_TOKEN",
    }
}

/// 外部の認証で仮アカウントのトークンを得る (`POST /partner-sdk/token`)・仮アカウントを
/// 切り離す (`POST /partner-sdk/provisional-accounts/unmerge`)。
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProvisionalAccountToken {
    /// アプリの ID (クライアント ID)。
    pub client_id: ApplicationId,
    /// クライアントの秘密 (公開クライアントなら要らない)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub client_secret: Option<String>,
    /// 外部の認証のトークン。
    pub external_auth_token: String,
    pub external_auth_type: ExternalAuthType,
}

impl fmt::Debug for ProvisionalAccountToken {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ProvisionalAccountToken")
            .field("client_id", &self.client_id)
            .field(
                "client_secret",
                &self.client_secret.as_ref().map(|_| "<redacted>"),
            )
            .field("external_auth_token", &"<redacted>")
            .field("external_auth_type", &self.external_auth_type)
            .finish()
    }
}

/// bot のトークンで仮アカウントのトークンを得る (`POST /partner-sdk/token/bot`)。
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct BotProvisionalAccountToken {
    /// 前に作った仮アカウント (仕様にだけある)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub provisional_user_id: Option<UserId>,
    /// ゲームの側のユーザーの ID (1024 文字まで)。
    pub external_user_id: String,
    /// 仮アカウントの表示名にしたい名前 (1-32 文字)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub preferred_global_name: Option<String>,
}

/// bot のトークンで仮アカウントを切り離す (`POST /partner-sdk/provisional-accounts/unmerge/bot`)。
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct BotUnmergeProvisionalAccount {
    /// ゲームの側のユーザーの ID (1024 文字まで)。
    pub external_user_id: String,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decodes_documented_authorization_info() {
        // 公式ドキュメントの Get Current Authorization Information の例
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
        // 公式ドキュメントの Access Token Response の例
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

        // 仮アカウントのトークン (公式ドキュメントの例の形)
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
        assert_eq!(provisional.id_token.as_deref(), Some("b"));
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
}
