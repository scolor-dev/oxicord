use crate::route::route;
use crate::{Request, Route};
use discord_model::GatewayBot;

/// `GET /gateway/bot`: Gateway の接続先と、Identify の残り回数。
#[derive(Debug, Clone, Copy)]
pub struct GetGatewayBot;

impl Request for GetGatewayBot {
    type Response = GatewayBot;

    fn route(&self) -> Route {
        route!(GET "/gateway/bot")
    }
}
