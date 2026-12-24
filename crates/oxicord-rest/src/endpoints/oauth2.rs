//! `OAuth2` (authorization information, the token URL, and `OpenID` Connect).

use oxicord_model::{
    AccessToken, Application, AuthorizationCode, BearerToken, CodeVerifier, CurrentAuthorization,
    OAuth2Keys, OAuth2Scope, OpenIdUserInfo, RefreshToken,
};
use serde::de::IgnoredAny;

use crate::oauth2::{ClientCredential, OAuth2Client, Pkce};
use crate::route::route;
use crate::{Auth, Body, Request, Route, UrlEncoded};

/// `GET /oauth2/@me`: Gets the current authorization information (usually called as a user by
/// wrapping with [`crate::Bearer`]).
#[derive(Debug, Clone, Copy)]
pub struct GetMyOauth2Authorization;

impl Request for GetMyOauth2Authorization {
    type Response = CurrentAuthorization;

    fn route(&self) -> Route {
        route!(GET "/oauth2/@me")
    }
}

/// `GET /oauth2/applications/@me`: Gets the bot's application.
#[derive(Debug, Clone, Copy)]
pub struct GetMyOauth2Application;

impl Request for GetMyOauth2Application {
    type Response = Application;

    fn route(&self) -> Route {
        route!(GET "/oauth2/applications/@me")
    }
}

/// `GET /oauth2/keys`: Gets the public keys for verifying `OpenID` Connect ID tokens (no
/// authentication).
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

/// `GET /oauth2/userinfo`: Gets the `OpenID` Connect user info (`openid` scope; called as a
/// user by wrapping with [`crate::Bearer`]).
#[derive(Debug, Clone, Copy)]
pub struct GetOpenidConnectUserinfo;

impl Request for GetOpenidConnectUserinfo {
    type Response = OpenIdUserInfo;

    fn route(&self) -> Route {
        route!(GET "/oauth2/userinfo")
    }
}

/// `POST /oauth2/token`: Obtains an access token (authorization code exchange, refresh, or
/// client credentials grant).
///
/// Not in the `OpenAPI` spec; built from the `OAuth2` URLs table and examples in the official docs
/// (oauth2.mdx). The body is `application/x-www-form-urlencoded` (JSON is not accepted). The bot
/// token is not sent; the application identifies itself with its client ID and secret
/// ([`OAuth2Client`]).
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

/// How to obtain the token (`grant_type`).
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum TokenGrant {
    /// `authorization_code`: Exchanges the authorization code passed to the redirect URI.
    AuthorizationCode {
        code: AuthorizationCode,
        /// The same redirect URI as the one in the authorization URL.
        redirect_uri: String,
        /// The PKCE `code_verifier` (when `code_challenge` was added to the authorization URL).
        code_verifier: Option<CodeVerifier>,
    },
    /// `refresh_token`: Obtains a new token with a refresh token.
    RefreshToken { refresh_token: RefreshToken },
    /// `client_credentials`: Obtains a token for the bot's owner (the team, for a team's
    /// application). Requires the client secret.
    ClientCredentials {
        /// Not sent if empty.
        scopes: Vec<OAuth2Scope>,
    },
}

impl TokenGrant {
    /// The value sent as `grant_type`.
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

    /// Exchanges an authorization code. Leading and trailing whitespace in the code is trimmed.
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

    /// Obtains a new token with a refresh token.
    #[must_use]
    pub fn refresh_token(client: OAuth2Client, refresh_token: impl Into<RefreshToken>) -> Self {
        Self::new(
            client,
            TokenGrant::RefreshToken {
                refresh_token: refresh_token.into(),
            },
        )
    }

    /// Client credentials grant.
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

    /// Adds the PKCE `code_verifier` (only for the authorization code exchange; does nothing
    /// otherwise).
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
                // As the official docs say, the client credentials grant requires client
                // authentication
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

/// Hint about the token type (`token_type_hint`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum TokenTypeHint {
    /// `access_token`.
    AccessToken,
    /// `refresh_token`.
    RefreshToken,
}

impl TokenTypeHint {
    /// The value sent as `token_type_hint`.
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::AccessToken => "access_token",
            Self::RefreshToken => "refresh_token",
        }
    }
}

/// `POST /oauth2/token/revoke`: Revokes an access token or a refresh token (RFC 7009).
///
/// All tokens of that authorization are revoked, whichever kind is passed. Not in the
/// `OpenAPI` spec; built from the official docs (oauth2.mdx). The body of a successful response is
/// discarded.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RevokeOauth2Token {
    pub client: OAuth2Client,
    /// The token to revoke.
    pub token: RevocableToken,
    /// The kind of the passed token (`token_type_hint` in the body; not sent if `None`).
    /// The constructors set it to match `token`.
    pub token_type_hint: Option<TokenTypeHint>,
}

/// A token that can be revoked ([`RevokeOauth2Token`]).
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum RevocableToken {
    /// An access token.
    AccessToken(BearerToken),
    /// A refresh token.
    RefreshToken(RefreshToken),
}

impl RevocableToken {
    /// The raw token. Used only when sending; never logged.
    #[must_use]
    pub fn expose(&self) -> &str {
        match self {
            Self::AccessToken(token) => token.expose(),
            Self::RefreshToken(token) => token.expose(),
        }
    }

    /// Hint about the kind (`token_type_hint`).
    #[must_use]
    pub fn hint(&self) -> TokenTypeHint {
        match self {
            Self::AccessToken(_) => TokenTypeHint::AccessToken,
            Self::RefreshToken(_) => TokenTypeHint::RefreshToken,
        }
    }
}

impl RevokeOauth2Token {
    /// Revokes an access token (`token_type_hint=access_token`).
    #[must_use]
    pub fn access_token(client: OAuth2Client, token: impl Into<BearerToken>) -> Self {
        Self::revoke(client, RevocableToken::AccessToken(token.into()))
    }

    /// Revokes a refresh token (`token_type_hint=refresh_token`).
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

/// Authentication for sending the client secret with HTTP Basic authentication. Adds nothing
/// otherwise.
fn client_auth(client: &OAuth2Client) -> Auth<'_> {
    match &client.credential {
        ClientCredential::Basic(secret) => Auth::Basic {
            client_id: client.client_id,
            client_secret: secret,
        },
        ClientCredential::Post(_) | ClientCredential::None => Auth::None,
    }
}

/// Adds the `client_id` (and `client_secret`) when the client identifies itself in the body.
fn client_fields(form: UrlEncoded, client: &OAuth2Client) -> UrlEncoded {
    match &client.credential {
        ClientCredential::Basic(_) => form,
        ClientCredential::Post(secret) => form
            .field("client_id", client.client_id.to_string())
            .field("client_secret", secret.expose()),
        ClientCredential::None => form.field("client_id", client.client_id.to_string()),
    }
}
