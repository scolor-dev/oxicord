//! `OAuth2` (authorization information, the token URL, and `OpenID` Connect).

use oxicord_model::{Application, CurrentAuthorization, OAuth2Keys, OpenIdUserInfo};

use crate::route::route;
use crate::{Auth, Request, Route};

// The token URL needs the oauth2 module (OAuth2Client, Pkce)
#[cfg(feature = "oauth2")]
mod token;
#[cfg(feature = "oauth2")]
pub use token::{CreateOauth2Token, RevocableToken, RevokeOauth2Token, TokenGrant, TokenTypeHint};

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
