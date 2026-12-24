//! Gateway URLs.

use oxicord_model::{Gateway, GatewayBot};

use crate::route::route;
use crate::{Auth, Request, Route};

/// `GET /gateway`: Gets the Gateway URL. No authentication is required.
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

/// `GET /gateway/bot`: Gets the Gateway URL, the recommended shard count, and the remaining
/// Identify count.
#[derive(Debug, Clone, Copy)]
pub struct GetBotGateway;

impl Request for GetBotGateway {
    type Response = GatewayBot;

    fn route(&self) -> Route {
        route!(GET "/gateway/bot")
    }
}
