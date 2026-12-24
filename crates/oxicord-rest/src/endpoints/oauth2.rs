//! `OAuth2` (認可の情報・トークンの URL・`OpenID` Connect)。

use oxicord_model::{
    AccessToken, Application, AuthorizationCode, BearerToken, CodeVerifier, CurrentAuthorization,
    OAuth2Keys, OAuth2Scope, OpenIdUserInfo, RefreshToken,
};
use serde::de::IgnoredAny;

use crate::oauth2::{ClientCredential, OAuth2Client, Pkce};
use crate::route::route;
use crate::{Auth, Body, Request, Route, UrlEncoded};

/// `GET /oauth2/@me`: 今の認可の情報 (ふつうは [`crate::Bearer`] で包んでユーザーとして呼ぶ)。
#[derive(Debug, Clone, Copy)]
pub struct GetMyOauth2Authorization;

impl Request for GetMyOauth2Authorization {
    type Response = CurrentAuthorization;

    fn route(&self) -> Route {
        route!(GET "/oauth2/@me")
    }
}

/// `GET /oauth2/applications/@me`: bot のアプリの情報。
#[derive(Debug, Clone, Copy)]
pub struct GetMyOauth2Application;

impl Request for GetMyOauth2Application {
    type Response = Application;

    fn route(&self) -> Route {
        route!(GET "/oauth2/applications/@me")
    }
}

/// `GET /oauth2/keys`: `OpenID` Connect の ID トークンを確かめる公開鍵 (認証なし)。
#[derive(Debug, Clone, Copy)]
pub struct GetPublicKeys;

impl Request for GetPublicKeys {
    type Response = OAuth2Keys;

    fn route(&self) -> Route {
        route!(GET "/oauth2/keys")
    }

    fn auth(&self) -> Auth<'_> {
        Auth::None
    }
}

/// `GET /oauth2/userinfo`: `OpenID` Connect のユーザー情報 (`openid` スコープ。
/// [`crate::Bearer`] で包んでユーザーとして呼ぶ)。
#[derive(Debug, Clone, Copy)]
pub struct GetOpenidConnectUserinfo;

impl Request for GetOpenidConnectUserinfo {
    type Response = OpenIdUserInfo;

    fn route(&self) -> Route {
        route!(GET "/oauth2/userinfo")
    }
}

/// `POST /oauth2/token`: アクセストークンを得る (認可コードの交換・リフレッシュ・
/// client credentials grant)。
///
/// 仕様 (`OpenAPI`) になく、公式ドキュメント (oauth2.mdx) の `OAuth2` URLs の表と例から作る。
/// 本文は `application/x-www-form-urlencoded` (JSON は受け付けられない)。bot のトークンは送らず、
/// アプリはクライアントの ID と秘密で名乗る ([`OAuth2Client`])。
///
/// ```no_run
/// # async fn f(rest: oxicord_rest::Rest) -> Result<(), oxicord_rest::Error> {
/// use oxicord_model::{ApplicationId, OAuth2Scope};
/// use oxicord_rest::endpoints::CreateOauth2Token;
/// use oxicord_rest::oauth2::OAuth2Client;
///
/// let client = OAuth2Client::new(ApplicationId::new(1), "client-secret");
/// let token = rest
///     .send(&CreateOauth2Token::authorization_code(client.clone(), "code", "https://example.com/cb"))
///     .await?;
/// if let Some(refresh) = &token.refresh_token {
///     let refreshed = rest
///         .send(&CreateOauth2Token::refresh_token(client, refresh.clone()))
///         .await?;
/// }
/// # Ok(()) }
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CreateOauth2Token {
    pub client: OAuth2Client,
    pub grant: TokenGrant,
}

/// トークンの得方 (`grant_type`)。
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum TokenGrant {
    /// `authorization_code`: 戻り先に付いてきた認可コードを交換する。
    AuthorizationCode {
        code: AuthorizationCode,
        /// 認可の URL に付けたものと同じ戻り先。
        redirect_uri: String,
        /// PKCE の `code_verifier` (認可の URL に `code_challenge` を付けたとき)。
        code_verifier: Option<CodeVerifier>,
    },
    /// `refresh_token`: リフレッシュトークンで作り直す。
    RefreshToken { refresh_token: RefreshToken },
    /// `client_credentials`: bot の持ち主 (チームのアプリならチーム) のトークンを得る。
    /// クライアントの秘密が要る。
    ClientCredentials {
        /// 空なら送らない。
        scopes: Vec<OAuth2Scope>,
    },
}

impl TokenGrant {
    /// `grant_type` に入れる値。
    #[must_use]
    pub fn grant_type(&self) -> &'static str {
        match self {
            Self::AuthorizationCode { .. } => "authorization_code",
            Self::RefreshToken { .. } => "refresh_token",
            Self::ClientCredentials { .. } => "client_credentials",
        }
    }
}

impl CreateOauth2Token {
    #[must_use]
    pub fn new(client: OAuth2Client, grant: TokenGrant) -> Self {
        Self { client, grant }
    }

    /// 認可コードを交換する。コードの前後の空白は取り除く。
    #[must_use]
    pub fn authorization_code(
        client: OAuth2Client,
        code: impl Into<AuthorizationCode>,
        redirect_uri: impl Into<String>,
    ) -> Self {
        let code = code.into();
        Self::new(
            client,
            TokenGrant::AuthorizationCode {
                code: AuthorizationCode::new(code.expose().trim()),
                redirect_uri: redirect_uri.into(),
                code_verifier: None,
            },
        )
    }

    /// リフレッシュトークンで作り直す。
    #[must_use]
    pub fn refresh_token(client: OAuth2Client, refresh_token: impl Into<RefreshToken>) -> Self {
        Self::new(
            client,
            TokenGrant::RefreshToken {
                refresh_token: refresh_token.into(),
            },
        )
    }

    /// client credentials grant。
    #[must_use]
    pub fn client_credentials(
        client: OAuth2Client,
        scopes: impl IntoIterator<Item = OAuth2Scope>,
    ) -> Self {
        Self::new(
            client,
            TokenGrant::ClientCredentials {
                scopes: scopes.into_iter().collect(),
            },
        )
    }

    /// PKCE の `code_verifier` を足す (認可コードの交換のときだけ。ほかでは何もしない)。
    #[must_use]
    pub fn code_verifier(mut self, pkce: &Pkce) -> Self {
        if let TokenGrant::AuthorizationCode { code_verifier, .. } = &mut self.grant {
            *code_verifier = Some(pkce.verifier().clone());
        }
        self
    }
}

impl Request for CreateOauth2Token {
    type Response = AccessToken;

    fn route(&self) -> Route {
        route!(POST "/oauth2/token")
    }

    fn body(&self) -> Result<Body, serde_json::Error> {
        let mut form = UrlEncoded::new().field("grant_type", self.grant.grant_type());
        match &self.grant {
            TokenGrant::AuthorizationCode {
                code,
                redirect_uri,
                code_verifier,
            } => {
                form = form
                    .field("code", code.expose())
                    .field("redirect_uri", redirect_uri.as_str());
                if let Some(verifier) = code_verifier {
                    form = form.field("code_verifier", verifier.expose());
                }
            }
            TokenGrant::RefreshToken { refresh_token } => {
                form = form.field("refresh_token", refresh_token.expose());
            }
            TokenGrant::ClientCredentials { scopes } => {
                // 公式ドキュメントのとおり、client credentials grant はクライアントの認証が要る
                if self.client.credential == ClientCredential::None {
                    return Err(<serde_json::Error as serde::ser::Error>::custom(
                        "the client credentials grant needs a client secret",
                    ));
                }
                if !scopes.is_empty() {
                    let scopes: Vec<&str> = scopes.iter().map(OAuth2Scope::as_str).collect();
                    form = form.field("scope", scopes.join(" "));
                }
            }
        }
        Ok(Body::UrlEncoded(client_fields(form, &self.client)))
    }

    fn auth(&self) -> Auth<'_> {
        client_auth(&self.client)
    }
}

/// トークンの種類の手がかり (`token_type_hint`)。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum TokenTypeHint {
    /// `access_token`。
    AccessToken,
    /// `refresh_token`。
    RefreshToken,
}

impl TokenTypeHint {
    /// `token_type_hint` に入れる値。
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::AccessToken => "access_token",
            Self::RefreshToken => "refresh_token",
        }
    }
}

/// `POST /oauth2/token/revoke`: アクセストークンかリフレッシュトークンを無効にする (RFC 7009)。
///
/// その認可のトークンは、渡したものの種類によらず、すべて無効になる。
/// 仕様 (`OpenAPI`) になく、公式ドキュメント (oauth2.mdx) から作る。
/// 成功したときの本文は読み捨てる。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RevokeOauth2Token {
    pub client: OAuth2Client,
    /// 無効にするトークン。
    pub token: RevocableToken,
    /// 渡したトークンの種類 (本文の `token_type_hint`。`None` なら送らない)。
    /// コンストラクタが `token` に合わせて入れる。
    pub token_type_hint: Option<TokenTypeHint>,
}

/// 無効にできるトークン ([`RevokeOauth2Token`])。
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum RevocableToken {
    /// アクセストークン。
    AccessToken(BearerToken),
    /// リフレッシュトークン。
    RefreshToken(RefreshToken),
}

impl RevocableToken {
    /// トークンそのもの。送るときだけ使い、ログには出さない。
    #[must_use]
    pub fn expose(&self) -> &str {
        match self {
            Self::AccessToken(token) => token.expose(),
            Self::RefreshToken(token) => token.expose(),
        }
    }

    /// 種類の手がかり (`token_type_hint`)。
    #[must_use]
    pub fn hint(&self) -> TokenTypeHint {
        match self {
            Self::AccessToken(_) => TokenTypeHint::AccessToken,
            Self::RefreshToken(_) => TokenTypeHint::RefreshToken,
        }
    }
}

impl RevokeOauth2Token {
    /// アクセストークンを無効にする (`token_type_hint=access_token`)。
    #[must_use]
    pub fn access_token(client: OAuth2Client, token: impl Into<BearerToken>) -> Self {
        Self::revoke(client, RevocableToken::AccessToken(token.into()))
    }

    /// リフレッシュトークンを無効にする (`token_type_hint=refresh_token`)。
    #[must_use]
    pub fn refresh_token(client: OAuth2Client, token: impl Into<RefreshToken>) -> Self {
        Self::revoke(client, RevocableToken::RefreshToken(token.into()))
    }

    fn revoke(client: OAuth2Client, token: RevocableToken) -> Self {
        Self {
            client,
            token_type_hint: Some(token.hint()),
            token,
        }
    }
}

optional_setters!(RevokeOauth2Token {
    token_type_hint: TokenTypeHint,
});

impl Request for RevokeOauth2Token {
    type Response = IgnoredAny;

    fn route(&self) -> Route {
        route!(POST "/oauth2/token/revoke")
    }

    fn body(&self) -> Result<Body, serde_json::Error> {
        let mut form = UrlEncoded::new().field("token", self.token.expose());
        if let Some(hint) = self.token_type_hint {
            form = form.field("token_type_hint", hint.as_str());
        }
        Ok(Body::UrlEncoded(client_fields(form, &self.client)))
    }

    fn auth(&self) -> Auth<'_> {
        client_auth(&self.client)
    }
}

/// クライアントの秘密を HTTP の Basic 認証で送るときの認証。それ以外は何も付けない。
fn client_auth(client: &OAuth2Client) -> Auth<'_> {
    match &client.credential {
        ClientCredential::Basic(secret) => Auth::Basic {
            client_id: client.client_id,
            client_secret: secret,
        },
        ClientCredential::Post(_) | ClientCredential::None => Auth::None,
    }
}

/// 本文で名乗るときの `client_id` (と `client_secret`) を足す。
fn client_fields(form: UrlEncoded, client: &OAuth2Client) -> UrlEncoded {
    match &client.credential {
        ClientCredential::Basic(_) => form,
        ClientCredential::Post(secret) => form
            .field("client_id", client.client_id.to_string())
            .field("client_secret", secret.expose()),
        ClientCredential::None => form.field("client_id", client.client_id.to_string()),
    }
}
