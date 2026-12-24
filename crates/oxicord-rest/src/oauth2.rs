//! The parts of `OAuth2` before and after the token URL (building the authorization URL, reading the redirect URL).
//!
//! # Responsibilities
//! - Builds the authorization URL (`https://discord.com/oauth2/authorize`) ([`AuthorizationUrl`]):
//!   the authorization code flow, implicit grant, the bot flow, the Webhook flow, and PKCE ([`Pkce`]).
//! - Reads what comes back to the redirect (`redirect_uri`) and verifies `state` and `iss`
//!   ([`AuthorizationRedirect`]).
//! - The information the app uses to identify itself as a client ([`OAuth2Client`]).
//!
//! # Out of scope
//! - Calling the token URL (the job of the endpoints [`crate::endpoints::CreateOauth2Token`] and
//!   [`crate::endpoints::RevokeOauth2Token`]).
//! - The HTTP server receiving the redirect, remembering `state`, and storing tokens (the job of the app).
//! - Verifying `OpenID` Connect ID tokens (JWT).
//!
//! # Usage
//! ```no_run
//! # async fn f(rest: oxicord_rest::Rest) -> Result<(), Box<dyn std::error::Error>> {
//! use oxicord_model::{ApplicationId, OAuth2Scope};
//! use oxicord_rest::endpoints::CreateOauth2Token;
//! use oxicord_rest::oauth2::{AuthorizationRedirect, AuthorizationUrl, OAuth2Client, Pkce};
//!
//! let client_id = ApplicationId::new(1);
//! let redirect_uri = "https://example.com/callback";
//! let pkce = Pkce::generate()?;
//! let url = AuthorizationUrl::code(client_id, [OAuth2Scope::Identify], redirect_uri)
//!     .state("random-value")
//!     .pkce(&pkce);
//! println!("{url}"); // Have the user open this
//!
//! // Read the query that came back to the redirect (`?code=...&state=...&iss=...`)
//! let redirect = AuthorizationRedirect::parse("code=abc&state=...&iss=https%3A%2F%2Fdiscord.com");
//! let code = redirect.code("random-value")?;
//!
//! let client = OAuth2Client::new(client_id, "client-secret");
//! let token = rest
//!     .send(&CreateOauth2Token::authorization_code(client, code.clone(), redirect_uri).code_verifier(&pkce))
//!     .await?;
//! # Ok(()) }
//! ```
//!
//! # Behavior
//! - Values in the authorization URL have everything except alphanumerics and `-_.~` encoded as
//!   `%XX` (the spaces separating scopes become `%20`). Fields are in the same order as the
//!   examples in the official docs.
//! - Secret strings are held in oxicord-model types ([`ClientSecret`] for the client secret,
//!   [`AuthorizationCode`] for authorization codes, [`CodeVerifier`] for the PKCE `code_verifier`).
//!   All are redacted in Debug and have no Display. The contents are taken out only with `expose`.
//!   Surrounding whitespace is trimmed when they are received.

use std::fmt;

use oxicord_model::{
    AccessToken, ApplicationId, ApplicationIntegrationType, AuthorizationCode, BearerToken,
    ClientSecret, CodeVerifier, GuildId, OAuth2Scope, Permissions,
};
use sha2::{Digest, Sha256};

use crate::request::percent_encode;

/// The authorization URL.
pub const AUTHORIZE_URL: &str = "https://discord.com/oauth2/authorize";

/// The `iss` of the redirect (RFC 9207). Indicates that Discord authorized the request.
pub const ISSUER: &str = "https://discord.com";

/// The information the app uses to identify itself as a client (used at the token URL).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OAuth2Client {
    /// The application ID (`client_id`).
    pub client_id: ApplicationId,
    /// The client secret and how it is sent.
    pub credential: ClientCredential,
}

/// How the client secret is sent (Discord's `token_endpoint_auth_methods_supported`).
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum ClientCredential {
    /// `client_secret_basic`: sent with HTTP Basic authentication (the form in the official docs' examples).
    Basic(ClientSecret),
    /// `client_secret_post`: sends `client_id` and `client_secret` in the body.
    Post(ClientSecret),
    /// `none`: sends no secret, only `client_id` in the body. Exchanging an authorization code
    /// works only with a PKCE `code_verifier`, and refreshing only for public client apps.
    /// Cannot be used for the client credentials grant.
    None,
}

impl OAuth2Client {
    /// Creates a client that sends the secret with HTTP Basic authentication (the usual choice).
    ///
    /// Surrounding whitespace is trimmed from the secret (e.g. a trailing newline from an environment variable or file).
    #[must_use]
    pub fn new(client_id: ApplicationId, client_secret: impl Into<ClientSecret>) -> Self {
        Self {
            client_id,
            credential: ClientCredential::Basic(trimmed(client_secret.into())),
        }
    }

    /// Creates a client that sends the secret in the body (`client_secret_post`).
    ///
    /// Surrounding whitespace is trimmed from the secret.
    #[must_use]
    pub fn with_secret_in_body(
        client_id: ApplicationId,
        client_secret: impl Into<ClientSecret>,
    ) -> Self {
        Self {
            client_id,
            credential: ClientCredential::Post(trimmed(client_secret.into())),
        }
    }

    /// Creates a client without a secret (`none`; combine with PKCE).
    #[must_use]
    pub fn public(client_id: ApplicationId) -> Self {
        Self {
            client_id,
            credential: ClientCredential::None,
        }
    }
}

/// The secret with surrounding whitespace trimmed.
fn trimmed(secret: ClientSecret) -> ClientSecret {
    let raw = secret.expose();
    if raw.trim().len() == raw.len() {
        secret
    } else {
        ClientSecret::new(raw.trim())
    }
}

/// The `Authorization: Basic` value. As in RFC 6749 section 2.3.1, the ID and secret are
/// encoded as `application/x-www-form-urlencoded` and then joined with `:`
/// (Discord IDs and secrets are alphanumerics and `-_`, so this equals the raw form).
pub(crate) fn basic_credentials(client_id: ApplicationId, client_secret: &ClientSecret) -> String {
    let raw = format!(
        "{}:{}",
        percent_encode(&client_id.to_string()),
        percent_encode(client_secret.expose())
    );
    format!("Basic {}", base64(raw.as_bytes(), STANDARD, true))
}

/// `response_type` (what to get back after authorization).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum ResponseType {
    /// An authorization code (`code`; exchanged at the token URL).
    Code,
    /// The access token itself (`token`; implicit grant; appended after the `#` of the redirect URL).
    Token,
}

impl ResponseType {
    /// The value put in the URL.
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Code => "code",
            Self::Token => "token",
        }
    }
}

/// `prompt` (what to do when already authorized).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum Prompt {
    /// Asks for authorization again.
    Consent,
    /// Returns without showing the authorization screen (`bot` and `webhook.incoming` always show it).
    None,
}

impl Prompt {
    /// The value put in the URL.
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Consent => "consent",
            Self::None => "none",
        }
    }
}

/// The authorization URL (`https://discord.com/oauth2/authorize?...`).
///
/// Created, depending on the flow, from [`AuthorizationUrl::code`] (authorization code, Webhook),
/// [`AuthorizationUrl::implicit`], or [`AuthorizationUrl::bot`], with optional fields added by methods.
/// Turned into a string with [`AuthorizationUrl::to_url`] (Display gives the same).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AuthorizationUrl {
    /// The application ID.
    pub client_id: ApplicationId,
    /// Not sent if None (the bot flow).
    pub response_type: Option<ResponseType>,
    /// Sent separated by spaces. Not sent if empty (in the bot flow, to use the Developer Portal's default settings).
    pub scopes: Vec<OAuth2Scope>,
    /// A value that prevents CSRF ([`AuthorizationUrl::state`]).
    pub state: Option<String>,
    /// The redirect.
    pub redirect_uri: Option<String>,
    /// What to do when already authorized.
    pub prompt: Option<Prompt>,
    /// Where to install (meaningful only with the `applications.commands` scope).
    pub integration_type: Option<ApplicationIntegrationType>,
    /// The permissions requested for the bot (the bot flow).
    pub permissions: Option<Permissions>,
    /// The guild preselected (the bot flow).
    pub guild_id: Option<GuildId>,
    /// Prevents choosing a different guild (the bot flow).
    pub disable_guild_select: Option<bool>,
    /// The PKCE `code_challenge` (S256). Set with [`AuthorizationUrl::pkce`].
    pub code_challenge: Option<String>,
}

impl AuthorizationUrl {
    fn base(client_id: ApplicationId, response_type: Option<ResponseType>) -> Self {
        Self {
            client_id,
            response_type,
            scopes: Vec::new(),
            state: None,
            redirect_uri: None,
            prompt: None,
            integration_type: None,
            permissions: None,
            guild_id: None,
            disable_guild_select: None,
            code_challenge: None,
        }
    }

    /// The authorization code flow (`response_type=code`). The Webhook flow also uses this, with
    /// the `webhook.incoming` scope. Also used when requesting scopes in addition to `bot`.
    #[must_use]
    pub fn code(
        client_id: ApplicationId,
        scopes: impl IntoIterator<Item = OAuth2Scope>,
        redirect_uri: impl Into<String>,
    ) -> Self {
        Self {
            scopes: scopes.into_iter().collect(),
            redirect_uri: Some(redirect_uri.into()),
            ..Self::base(client_id, Some(ResponseType::Code))
        }
    }

    /// The implicit grant (`response_type=token`). The access token appears in the redirect URL,
    /// so the official docs advise against it except for prototyping (use an authorization code and PKCE).
    #[must_use]
    pub fn implicit(
        client_id: ApplicationId,
        scopes: impl IntoIterator<Item = OAuth2Scope>,
    ) -> Self {
        Self {
            scopes: scopes.into_iter().collect(),
            ..Self::base(client_id, Some(ResponseType::Token))
        }
    }

    /// The flow that adds the bot to a guild (`scope=bot`; no `response_type` or `redirect_uri` needed).
    #[must_use]
    pub fn bot(client_id: ApplicationId, permissions: Permissions) -> Self {
        Self {
            scopes: vec![OAuth2Scope::Bot],
            permissions: Some(permissions),
            ..Self::base(client_id, None)
        }
    }

    /// Adds a scope.
    #[must_use]
    pub fn scope(mut self, scope: OAuth2Scope) -> Self {
        self.scopes.push(scope);
        self
    }

    /// A value that prevents CSRF (check that the same value comes back to the redirect).
    #[must_use]
    pub fn state(mut self, state: impl Into<String>) -> Self {
        self.state = Some(state.into());
        self
    }

    #[must_use]
    pub fn redirect_uri(mut self, redirect_uri: impl Into<String>) -> Self {
        self.redirect_uri = Some(redirect_uri.into());
        self
    }

    #[must_use]
    pub fn prompt(mut self, prompt: Prompt) -> Self {
        self.prompt = Some(prompt);
        self
    }

    #[must_use]
    pub fn integration_type(mut self, integration_type: ApplicationIntegrationType) -> Self {
        self.integration_type = Some(integration_type);
        self
    }

    #[must_use]
    pub fn permissions(mut self, permissions: Permissions) -> Self {
        self.permissions = Some(permissions);
        self
    }

    #[must_use]
    pub fn guild_id(mut self, guild_id: GuildId) -> Self {
        self.guild_id = Some(guild_id);
        self
    }

    #[must_use]
    pub fn disable_guild_select(mut self, disable: bool) -> Self {
        self.disable_guild_select = Some(disable);
        self
    }

    /// Adds the PKCE `code_challenge` (and `code_challenge_method=S256`).
    /// Send the `code_verifier` of the same [`Pkce`] when exchanging.
    #[must_use]
    pub fn pkce(mut self, pkce: &Pkce) -> Self {
        self.code_challenge = Some(pkce.challenge.clone());
        self
    }

    /// The name-value pairs (before encoding), in the same order as the examples in the official docs.
    #[must_use]
    pub fn pairs(&self) -> Vec<(&'static str, String)> {
        let mut out = Vec::new();
        if let Some(t) = self.response_type {
            out.push(("response_type", t.as_str().to_owned()));
        }
        out.push(("client_id", self.client_id.to_string()));
        if !self.scopes.is_empty() {
            let scopes: Vec<&str> = self.scopes.iter().map(OAuth2Scope::as_str).collect();
            out.push(("scope", scopes.join(" ")));
        }
        if let Some(state) = &self.state {
            out.push(("state", state.clone()));
        }
        if let Some(uri) = &self.redirect_uri {
            out.push(("redirect_uri", uri.clone()));
        }
        if let Some(prompt) = self.prompt {
            out.push(("prompt", prompt.as_str().to_owned()));
        }
        if let Some(t) = self.integration_type {
            out.push(("integration_type", t.value().to_string()));
        }
        if let Some(p) = self.permissions {
            out.push(("permissions", p.bits().to_string()));
        }
        if let Some(id) = self.guild_id {
            out.push(("guild_id", id.to_string()));
        }
        if let Some(disable) = self.disable_guild_select {
            out.push(("disable_guild_select", disable.to_string()));
        }
        if let Some(challenge) = &self.code_challenge {
            out.push(("code_challenge", challenge.clone()));
            out.push(("code_challenge_method", "S256".to_owned()));
        }
        out
    }

    /// The URL string.
    #[must_use]
    pub fn to_url(&self) -> String {
        let query: Vec<String> = self
            .pairs()
            .iter()
            .map(|(k, v)| format!("{k}={}", percent_encode(v)))
            .collect();
        format!("{AUTHORIZE_URL}?{}", query.join("&"))
    }
}

impl fmt::Display for AuthorizationUrl {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.to_url())
    }
}

/// A PKCE (RFC 7636) `code_verifier` and the `code_challenge` (S256) derived from it.
///
/// Add the `code_challenge` to the authorization URL ([`AuthorizationUrl::pkce`]) and send the
/// `code_verifier` when exchanging ([`crate::endpoints::CreateOauth2Token::code_verifier`]).
/// A client without a secret ([`OAuth2Client::public`]) cannot exchange without it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Pkce {
    verifier: CodeVerifier,
    challenge: String,
}

/// The minimum length of a `code_verifier` (RFC 7636 section 4.1).
const VERIFIER_MIN_LEN: usize = 43;
/// The maximum length of a `code_verifier` (RFC 7636 section 4.1).
const VERIFIER_MAX_LEN: usize = 128;

/// A [`Pkce`] could not be created.
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum PkceError {
    /// The `code_verifier` is not 43 to 128 characters of `A-Z a-z 0-9 - . _ ~`.
    #[error(
        "code_verifier must be {}-{} characters of A-Z, a-z, 0-9, '-', '.', '_' or '~'",
        VERIFIER_MIN_LEN,
        VERIFIER_MAX_LEN
    )]
    InvalidVerifier,
    /// Random bytes could not be obtained from the OS.
    #[error("failed to get random bytes for code_verifier")]
    Random(#[source] getrandom::Error),
}

impl Pkce {
    /// Creates a `code_verifier` from 32 random bytes from the OS (43 characters of Base64url).
    pub fn generate() -> Result<Self, PkceError> {
        let mut bytes = [0u8; 32];
        getrandom::fill(&mut bytes).map_err(PkceError::Random)?;
        Self::from_verifier(base64(&bytes, URL_SAFE, false))
    }

    /// Recreates it from a previously created `code_verifier` (the one saved when the authorization URL was issued).
    ///
    /// Surrounding whitespace is trimmed (e.g. a trailing newline in the saved file).
    pub fn from_verifier(verifier: impl Into<CodeVerifier>) -> Result<Self, PkceError> {
        let verifier = verifier.into();
        let verifier = CodeVerifier::new(verifier.expose().trim());
        let v = verifier.expose();
        let valid = (VERIFIER_MIN_LEN..=VERIFIER_MAX_LEN).contains(&v.len())
            && v.bytes()
                .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'.' | b'_' | b'~'));
        if !valid {
            return Err(PkceError::InvalidVerifier);
        }
        let challenge = base64(&Sha256::digest(v.as_bytes()), URL_SAFE, false);
        Ok(Self {
            verifier,
            challenge,
        })
    }

    /// The `code_verifier` (sent when exchanging; secret).
    #[must_use]
    pub fn verifier(&self) -> &CodeVerifier {
        &self.verifier
    }

    /// The `code_challenge` (added to the authorization URL; not secret).
    #[must_use]
    pub fn challenge(&self) -> &str {
        &self.challenge
    }
}

/// What came back on the redirect (`redirect_uri`) URL after authorization.
///
/// In the authorization code flow it is in the query (`?code=...`); in the implicit grant it is
/// after the `#` (`#access_token=...`). Both are read by [`AuthorizationRedirect::parse`].
#[derive(Debug, Clone, PartialEq, Default)]
pub struct AuthorizationRedirect {
    /// The authorization code (authorization code flow).
    pub code: Option<AuthorizationCode>,
    /// The access token (implicit grant).
    pub token: Option<AccessToken>,
    /// The `state` added to the authorization URL (returned as is).
    pub state: Option<String>,
    /// The issuer (`https://discord.com` for Discord).
    pub iss: Option<String>,
    /// The guild the bot was added to (when `bot` was requested with other scopes). Use only as a hint.
    pub guild_id: Option<GuildId>,
    /// The permissions granted to the bot (same as above).
    pub permissions: Option<Permissions>,
    /// Why authorization was not granted (`access_denied`, etc.; RFC 6749 section 4.1.2.1).
    pub error: Option<String>,
    /// The description of `error`.
    pub error_description: Option<String>,
}

/// What came back on the redirect cannot be accepted.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[non_exhaustive]
pub enum RedirectError {
    /// Authorization was not granted, e.g. the user declined.
    #[error("authorization failed: {error}{}", description.as_ref().map(|d| format!(" ({d})")).unwrap_or_default())]
    Denied {
        /// `error` (`access_denied`, etc.).
        error: String,
        /// `error_description`。
        description: Option<String>,
    },
    /// `state` differs from the one sent (possible CSRF).
    #[error("state does not match the one sent")]
    StateMismatch,
    /// `iss` is not Discord (possible authorization server mix-up; RFC 9207).
    #[error("iss is not {ISSUER}")]
    IssuerMismatch,
    /// Neither an authorization code nor an access token is present.
    #[error("neither code nor access_token is present")]
    Missing,
}

impl AuthorizationRedirect {
    /// Reads a query or the part after `#` (`a=1&b=2`). A whole URL may be passed (the part after
    /// `?` or `#` is read). Unknown fields are discarded.
    #[must_use]
    pub fn parse(input: &str) -> Self {
        let params = match input.find(['?', '#']) {
            Some(i) => &input[i + 1..],
            None => input,
        };
        // The implicit grant token is after `#`, not `?`. If the URL has both, `#` is read
        let params = match params.split_once('#') {
            Some((_, fragment)) => fragment,
            None => params,
        };

        let mut out = Self::default();
        let mut access_token = None;
        let mut token_type = None;
        let mut expires_in = None;
        let mut scope = None;
        for pair in params.split('&').filter(|p| !p.is_empty()) {
            let (key, value) = pair.split_once('=').unwrap_or((pair, ""));
            let value = percent_decode(value);
            match percent_decode(key).as_str() {
                "code" => out.code = Some(AuthorizationCode::new(value.trim())),
                "state" => out.state = Some(value),
                "iss" => out.iss = Some(value),
                "guild_id" => out.guild_id = value.parse::<u64>().ok().map(GuildId::new),
                "permissions" => {
                    out.permissions = value.parse::<u64>().ok().map(Permissions::from_bits);
                }
                "error" => out.error = Some(value),
                "error_description" => out.error_description = Some(value),
                "access_token" => access_token = Some(BearerToken::new(&value)),
                "token_type" => token_type = Some(value),
                "expires_in" => expires_in = value.parse::<u32>().ok(),
                "scope" => scope = Some(value),
                _ => {}
            }
        }
        if let Some(access_token) = access_token {
            out.token = Some(AccessToken {
                token_type: token_type.unwrap_or_else(|| "Bearer".to_owned()),
                access_token,
                expires_in: expires_in.unwrap_or(0),
                scope: scope.unwrap_or_default(),
                refresh_token: None,
                id_token: None,
                scopes: None,
                expires_at_s: None,
                guild: None,
                webhook: None,
            });
        }
        out
    }

    /// Checks whether it can be accepted.
    ///
    /// - [`RedirectError::Denied`] if authorization was not granted (`error`).
    /// - [`RedirectError::StateMismatch`] if `state` differs from `expected_state`
    ///   (if `expected_state` is None, checks that no `state` is present).
    /// - [`RedirectError::IssuerMismatch`] if `iss` is present and is not Discord.
    pub fn verify(&self, expected_state: Option<&str>) -> Result<(), RedirectError> {
        if let Some(error) = &self.error {
            return Err(RedirectError::Denied {
                error: error.clone(),
                description: self.error_description.clone(),
            });
        }
        if self.state.as_deref() != expected_state {
            return Err(RedirectError::StateMismatch);
        }
        if self.iss.as_deref().is_some_and(|iss| iss != ISSUER) {
            return Err(RedirectError::IssuerMismatch);
        }
        Ok(())
    }

    /// Verifies ([`AuthorizationRedirect::verify`]) and returns the authorization code.
    pub fn code(&self, expected_state: &str) -> Result<&AuthorizationCode, RedirectError> {
        self.verify(Some(expected_state))?;
        self.code.as_ref().ok_or(RedirectError::Missing)
    }
}

/// Decodes `%XX` and `+` (space). Malformed `%` sequences are left as is.
fn percent_decode(s: &str) -> String {
    let bytes = s.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        match bytes[i] {
            b'+' => out.push(b' '),
            b'%' if i + 2 < bytes.len() => {
                let hex = |b: u8| char::from(b).to_digit(16);
                match (hex(bytes[i + 1]), hex(bytes[i + 2])) {
                    (Some(hi), Some(lo)) => {
                        // Two hex digits, so it fits in a u8
                        out.push(u8::try_from(hi * 16 + lo).unwrap_or(b'?'));
                        i += 2;
                    }
                    _ => out.push(b'%'),
                }
            }
            b => out.push(b),
        }
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

const STANDARD: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
const URL_SAFE: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";

/// Base64 (RFC 4648). With `pad`, pads with `=` to a multiple of 4 characters.
fn base64(bytes: &[u8], alphabet: &[u8; 64], pad: bool) -> String {
    let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for chunk in bytes.chunks(3) {
        let n = chunk
            .iter()
            .enumerate()
            .fold(0u32, |n, (i, &b)| n | u32::from(b) << (16 - 8 * i));
        let chars = chunk.len() + 1;
        for i in 0..4 {
            if i < chars {
                out.push(char::from(alphabet[(n >> (18 - 6 * i)) as usize & 63]));
            } else if pad {
                out.push('=');
            }
        }
    }
    out
}

#[cfg(test)]
mod tests;
