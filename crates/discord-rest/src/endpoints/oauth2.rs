use discord_model::{Application, CurrentAuthorization, OAuth2Keys, OpenIdUserInfo};

use crate::route::route;
use crate::{Auth, Request, Route};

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
