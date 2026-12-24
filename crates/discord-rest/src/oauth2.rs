//! `OAuth2` の、トークンの URL より前と後ろの部分 (認可の URL を作る・戻り先の URL を読む)。
//!
//! # 責務
//! - 認可の URL (`https://discord.com/oauth2/authorize`) を作る ([`AuthorizationUrl`])。
//!   認可コードの流れ・implicit grant・bot を入れる流れ・Webhook の流れと、PKCE ([`Pkce`])。
//! - 戻り先 (`redirect_uri`) に付いてきたものを読み、`state` と `iss` を確かめる
//!   ([`AuthorizationRedirect`])。
//! - アプリがクライアントとして名乗るための情報 ([`OAuth2Client`]) と、秘密の文字列 ([`Secret`])。
//!
//! # 責務でないもの
//! - トークンの URL を呼ぶこと (エンドポイントの [`crate::endpoints::CreateOauth2Token`] と
//!   [`crate::endpoints::RevokeOauth2Token`] の役目)。
//! - 戻り先を受ける HTTP のサーバー、`state` を覚えておくこと、トークンを保存すること (app の役目)。
//! - `OpenID` Connect の ID トークン (JWT) の検証。
//!
//! # 使い方
//! ```no_run
//! # async fn f(rest: discord_rest::Rest) -> Result<(), Box<dyn std::error::Error>> {
//! use discord_model::{ApplicationId, OAuth2Scope};
//! use discord_rest::endpoints::CreateOauth2Token;
//! use discord_rest::oauth2::{AuthorizationRedirect, AuthorizationUrl, OAuth2Client, Pkce};
//!
//! let client_id = ApplicationId::new(1);
//! let redirect_uri = "https://example.com/callback";
//! let pkce = Pkce::generate()?;
//! let url = AuthorizationUrl::code(client_id, [OAuth2Scope::Identify], redirect_uri)
//!     .state("ランダムな値")
//!     .pkce(&pkce);
//! println!("{url}"); // ユーザーに開いてもらう
//!
//! // 戻り先に付いてきたクエリ (`?code=...&state=...&iss=...`) を読む
//! let redirect = AuthorizationRedirect::parse("code=abc&state=...&iss=https%3A%2F%2Fdiscord.com");
//! let code = redirect.code("ランダムな値")?;
//!
//! let client = OAuth2Client::new(client_id, "client-secret");
//! let token = rest
//!     .send(&CreateOauth2Token::authorization_code(client, code.clone(), redirect_uri).code_verifier(&pkce))
//!     .await?;
//! # Ok(()) }
//! ```
//!
//! # 動き
//! - 認可の URL の値は、英数字と `-_.~` 以外を `%XX` にする (スコープの区切りの空白は `%20`)。
//!   項目は公式ドキュメントの例と同じ順に並べる。
//! - [`Secret`] は Debug で伏せ字にし、Display を持たない。中身は [`Secret::expose`] でだけ取り出す。

use std::fmt;

use discord_model::{
    AccessToken, ApplicationId, ApplicationIntegrationType, BearerToken, GuildId, OAuth2Scope,
    Permissions, RefreshToken,
};
use sha2::{Digest, Sha256};

use crate::request::percent_encode;

/// 認可の URL。
pub const AUTHORIZE_URL: &str = "https://discord.com/oauth2/authorize";

/// 戻り先の `iss` (RFC 9207)。Discord が認可したことを表す。
pub const ISSUER: &str = "https://discord.com";

/// 秘密の文字列 (クライアントの秘密・認可コード・アクセストークン・リフレッシュトークン・
/// PKCE の `code_verifier`)。
///
/// Debug は伏せ字にし、Display は実装しない。送るときだけ [`Secret::expose`] で取り出す。
#[derive(Clone, PartialEq, Eq)]
pub struct Secret(String);

impl Secret {
    /// 前後の空白を取り除いて持つ (環境変数やファイルの末尾の改行など)。
    #[must_use]
    pub fn new(raw: &str) -> Self {
        Self(raw.trim().to_owned())
    }

    /// 中身。送信するときだけ使い、ログには出さない。
    #[must_use]
    pub fn expose(&self) -> &str {
        &self.0
    }
}

impl fmt::Debug for Secret {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Secret(<redacted>)")
    }
}

impl From<&str> for Secret {
    fn from(raw: &str) -> Self {
        Self::new(raw)
    }
}

impl From<String> for Secret {
    fn from(raw: String) -> Self {
        Self::new(&raw)
    }
}

impl From<&String> for Secret {
    fn from(raw: &String) -> Self {
        Self::new(raw)
    }
}

impl From<&Secret> for Secret {
    fn from(secret: &Secret) -> Self {
        secret.clone()
    }
}

/// トークンの応答の `refresh_token` を、作り直しや無効にするときにそのまま渡せるようにする。
impl From<&RefreshToken> for Secret {
    fn from(token: &RefreshToken) -> Self {
        Self::new(token.expose())
    }
}

/// トークンの応答の `access_token` を、無効にするときにそのまま渡せるようにする。
impl From<&BearerToken> for Secret {
    fn from(token: &BearerToken) -> Self {
        Self::new(token.expose())
    }
}

/// アプリがクライアントとして名乗るための情報 (トークンの URL で使う)。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OAuth2Client {
    /// アプリの ID (`client_id`)。
    pub client_id: ApplicationId,
    /// クライアントの秘密と、その送り方。
    pub credential: ClientCredential,
}

/// クライアントの秘密の送り方 (Discord の `token_endpoint_auth_methods_supported`)。
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum ClientCredential {
    /// `client_secret_basic`: HTTP の Basic 認証で送る (公式ドキュメントの例の形)。
    Basic(Secret),
    /// `client_secret_post`: 本文に `client_id` と `client_secret` を入れて送る。
    Post(Secret),
    /// `none`: 秘密を送らず、本文に `client_id` だけを入れる。認可コードの交換は
    /// PKCE の `code_verifier` があるときだけ、リフレッシュは公開クライアントのアプリだけが使える。
    /// client credentials grant には使えない。
    None,
}

impl OAuth2Client {
    /// 秘密を HTTP の Basic 認証で送るクライアント (ふつうはこれ)。
    #[must_use]
    pub fn new(client_id: ApplicationId, client_secret: impl Into<Secret>) -> Self {
        Self {
            client_id,
            credential: ClientCredential::Basic(client_secret.into()),
        }
    }

    /// 秘密を本文に入れて送るクライアント (`client_secret_post`)。
    #[must_use]
    pub fn with_secret_in_body(client_id: ApplicationId, client_secret: impl Into<Secret>) -> Self {
        Self {
            client_id,
            credential: ClientCredential::Post(client_secret.into()),
        }
    }

    /// 秘密を持たないクライアント (`none`。PKCE と組み合わせる)。
    #[must_use]
    pub fn public(client_id: ApplicationId) -> Self {
        Self {
            client_id,
            credential: ClientCredential::None,
        }
    }
}

/// `Authorization: Basic` の値。RFC 6749 の 2.3.1 のとおり、ID と秘密は
/// `application/x-www-form-urlencoded` の形にしてから `:` で繋ぐ
/// (Discord の ID と秘密は英数字と `-_` なので、そのままの形と同じになる)。
pub(crate) fn basic_credentials(client_id: ApplicationId, client_secret: &Secret) -> String {
    let raw = format!(
        "{}:{}",
        percent_encode(&client_id.to_string()),
        percent_encode(client_secret.expose())
    );
    format!("Basic {}", base64(raw.as_bytes(), STANDARD, true))
}

/// `response_type` (認可のあとに何を返してもらうか)。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum ResponseType {
    /// 認可コード (`code`。トークンの URL で交換する)。
    Code,
    /// アクセストークンをそのまま (`token`。implicit grant。戻り先の URL の `#` の後ろに付く)。
    Token,
}

impl ResponseType {
    /// URL に入れる値。
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Code => "code",
            Self::Token => "token",
        }
    }
}

/// `prompt` (すでに認可されているときにどうするか)。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum Prompt {
    /// もう一度認可してもらう。
    Consent,
    /// 認可の画面を出さずに戻す (`bot` と `webhook.incoming` はいつも画面を出す)。
    None,
}

impl Prompt {
    /// URL に入れる値。
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Consent => "consent",
            Self::None => "none",
        }
    }
}

/// 認可の URL (`https://discord.com/oauth2/authorize?...`)。
///
/// 流れに合わせて [`AuthorizationUrl::code`] (認可コード・Webhook)、
/// [`AuthorizationUrl::implicit`]、[`AuthorizationUrl::bot`] から作り、任意の項目をメソッドで足す。
/// 文字列にするのは [`AuthorizationUrl::to_url`] (Display でも同じ)。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AuthorizationUrl {
    /// アプリの ID。
    pub client_id: ApplicationId,
    /// None なら送らない (bot を入れる流れ)。
    pub response_type: Option<ResponseType>,
    /// 空白で区切って送る。空なら送らない (bot の流れで、開発者ポータルの既定の設定を使うとき)。
    pub scopes: Vec<OAuth2Scope>,
    /// CSRF を防ぐための値 ([`AuthorizationUrl::state`])。
    pub state: Option<String>,
    /// 戻り先。
    pub redirect_uri: Option<String>,
    /// すでに認可されているときにどうするか。
    pub prompt: Option<Prompt>,
    /// インストール先 (`applications.commands` のスコープのときだけ意味がある)。
    pub integration_type: Option<ApplicationIntegrationType>,
    /// bot に求める権限 (bot の流れ)。
    pub permissions: Option<Permissions>,
    /// 最初から選んでおくサーバー (bot の流れ)。
    pub guild_id: Option<GuildId>,
    /// サーバーを選び直せなくする (bot の流れ)。
    pub disable_guild_select: Option<bool>,
    /// PKCE の `code_challenge` (S256)。[`AuthorizationUrl::pkce`] で入れる。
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

    /// 認可コードの流れ (`response_type=code`)。Webhook の流れも、スコープを
    /// `webhook.incoming` にしてこれを使う。`bot` のほかのスコープも求めるときもこれ。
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

    /// implicit grant (`response_type=token`)。アクセストークンが戻り先の URL に出るので、
    /// 公式ドキュメントは試作のほかでは勧めていない (認可コードと PKCE を使う)。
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

    /// bot をサーバーに入れる流れ (`scope=bot`。`response_type` と `redirect_uri` は要らない)。
    #[must_use]
    pub fn bot(client_id: ApplicationId, permissions: Permissions) -> Self {
        Self {
            scopes: vec![OAuth2Scope::Bot],
            permissions: Some(permissions),
            ..Self::base(client_id, None)
        }
    }

    /// スコープを足す。
    #[must_use]
    pub fn scope(mut self, scope: OAuth2Scope) -> Self {
        self.scopes.push(scope);
        self
    }

    /// CSRF を防ぐための値 (戻り先で同じ値が返ってくるか確かめる)。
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

    /// PKCE の `code_challenge` (と `code_challenge_method=S256`) を足す。
    /// 同じ [`Pkce`] の `code_verifier` を、交換するときに送る。
    #[must_use]
    pub fn pkce(mut self, pkce: &Pkce) -> Self {
        self.code_challenge = Some(pkce.challenge.clone());
        self
    }

    /// 名前と値の組 (エンコードする前)。公式ドキュメントの例と同じ順に並べる。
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

    /// URL の文字列。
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

/// PKCE (RFC 7636) の `code_verifier` と、そこから作る `code_challenge` (S256)。
///
/// 認可の URL に `code_challenge` を付け ([`AuthorizationUrl::pkce`])、交換するときに
/// `code_verifier` を送る ([`crate::endpoints::CreateOauth2Token::code_verifier`])。
/// 秘密を持たないクライアント ([`OAuth2Client::public`]) は、これがないと交換できない。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Pkce {
    verifier: Secret,
    challenge: String,
}

/// `code_verifier` の長さの下限 (RFC 7636 の 4.1)。
const VERIFIER_MIN_LEN: usize = 43;
/// `code_verifier` の長さの上限 (RFC 7636 の 4.1)。
const VERIFIER_MAX_LEN: usize = 128;

/// [`Pkce`] を作れなかった。
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum PkceError {
    /// `code_verifier` が 43〜128 文字の `A-Z a-z 0-9 - . _ ~` でない。
    #[error("code_verifier must be 43-128 characters of A-Z, a-z, 0-9, '-', '.', '_' or '~'")]
    InvalidVerifier,
    /// OS から乱数を得られなかった。
    #[error("failed to get random bytes for code_verifier")]
    Random(#[source] getrandom::Error),
}

impl Pkce {
    /// OS の乱数 32 バイトから `code_verifier` を作る (Base64url で 43 文字)。
    pub fn generate() -> Result<Self, PkceError> {
        let mut bytes = [0u8; 32];
        getrandom::fill(&mut bytes).map_err(PkceError::Random)?;
        Self::from_verifier(base64(&bytes, URL_SAFE, false))
    }

    /// 前に作った `code_verifier` から作り直す (認可の URL を出したときに保存したもの)。
    pub fn from_verifier(verifier: impl Into<Secret>) -> Result<Self, PkceError> {
        let verifier = verifier.into();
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

    /// `code_verifier` (交換するときに送る。秘密)。
    #[must_use]
    pub fn verifier(&self) -> &Secret {
        &self.verifier
    }

    /// `code_challenge` (認可の URL に付ける。秘密ではない)。
    #[must_use]
    pub fn challenge(&self) -> &str {
        &self.challenge
    }
}

/// 認可のあとに、戻り先 (`redirect_uri`) の URL に付いてきたもの。
///
/// 認可コードの流れではクエリ (`?code=...`)、implicit grant では `#` の後ろ
/// (`#access_token=...`) に付く。どちらも [`AuthorizationRedirect::parse`] で読める。
#[derive(Debug, Clone, PartialEq, Default)]
pub struct AuthorizationRedirect {
    /// 認可コード (認可コードの流れ)。
    pub code: Option<Secret>,
    /// アクセストークン (implicit grant)。
    pub token: Option<AccessToken>,
    /// 認可の URL に付けた `state` (そのまま返ってくる)。
    pub state: Option<String>,
    /// 認可した側 (Discord なら `https://discord.com`)。
    pub iss: Option<String>,
    /// bot を入れたサーバー (bot と他のスコープを一緒に求めたとき)。目安にだけ使う。
    pub guild_id: Option<GuildId>,
    /// bot に与えられた権限 (同上)。
    pub permissions: Option<Permissions>,
    /// 認可されなかったときの理由 (`access_denied` など。RFC 6749 の 4.1.2.1)。
    pub error: Option<String>,
    /// `error` の説明。
    pub error_description: Option<String>,
}

/// 戻り先に付いてきたものを受け入れられない。
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[non_exhaustive]
pub enum RedirectError {
    /// ユーザーが断った、などで認可されなかった。
    #[error("authorization failed: {error}{}", description.as_ref().map(|d| format!(" ({d})")).unwrap_or_default())]
    Denied {
        /// `error` (`access_denied` など)。
        error: String,
        /// `error_description`。
        description: Option<String>,
    },
    /// `state` が送ったものと違う (CSRF のおそれ)。
    #[error("state does not match the one sent")]
    StateMismatch,
    /// `iss` が Discord ではない (認可サーバーの取り違えのおそれ。RFC 9207)。
    #[error("iss is not {ISSUER}")]
    IssuerMismatch,
    /// 認可コードもアクセストークンも付いていない。
    #[error("neither code nor access_token is present")]
    Missing,
}

impl AuthorizationRedirect {
    /// クエリか `#` の後ろ (`a=1&b=2`) を読む。URL ごと渡してもよい (`?` か `#` の後ろを読む)。
    /// 知らない項目は捨てる。
    #[must_use]
    pub fn parse(input: &str) -> Self {
        let params = match input.find(['?', '#']) {
            Some(i) => &input[i + 1..],
            None => input,
        };
        // implicit grant のトークンは `?` ではなく `#` の後ろ。URL に両方あれば `#` を読む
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
                "code" => out.code = Some(Secret::new(&value)),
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

    /// 受け入れてよいか確かめる。
    ///
    /// - 認可されなかった (`error`) なら [`RedirectError::Denied`]。
    /// - `state` が `expected_state` と違えば [`RedirectError::StateMismatch`]
    ///   (`expected_state` が None なら、`state` が付いていないことを確かめる)。
    /// - `iss` が付いていて Discord でなければ [`RedirectError::IssuerMismatch`]。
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

    /// 確かめてから ([`AuthorizationRedirect::verify`])、認可コードを返す。
    pub fn code(&self, expected_state: &str) -> Result<&Secret, RedirectError> {
        self.verify(Some(expected_state))?;
        self.code.as_ref().ok_or(RedirectError::Missing)
    }
}

/// `%XX` と `+` (空白) を戻す。壊れた `%` はそのまま残す。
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
                        // 2 桁の 16 進数なので u8 に収まる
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

/// Base64 (RFC 4648)。`pad` なら `=` で 4 文字ずつにそろえる。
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
