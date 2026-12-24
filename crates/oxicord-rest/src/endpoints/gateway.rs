//! Gateway の接続先。

use oxicord_model::{Gateway, GatewayBot};

use crate::route::route;
use crate::{Auth, Request, Route};

/// `GET /gateway`: Gateway の接続先。認証は要らない。
#[derive(Debug, Clone, Copy)]
pub struct GetGateway;

impl Request for GetGateway {
    type Response = Gateway;

    fn route(&self) -> Route {
        route!(GET "/gateway")
    }

    fn auth(&self) -> Auth<'_> {
        Auth::None
    }
}

/// `GET /gateway/bot`: Gateway の接続先と、推奨のシャード数・Identify の残り回数。
#[derive(Debug, Clone, Copy)]
pub struct GetBotGateway;

impl Request for GetBotGateway {
    type Response = GatewayBot;

    fn route(&self) -> Route {
        route!(GET "/gateway/bot")
    }
}
