use discord_model::GatewayBot;
use reqwest::Method;

use crate::{Request, Route};

/// `GET /gateway/bot`: Gateway の接続先と、Identify の残り回数。
#[derive(Debug, Clone, Copy)]
pub struct GetGatewayBot;

impl Request for GetGatewayBot {
    type Response = GatewayBot;

    fn route(&self) -> Route {
        Route::new(Method::GET, "/gateway/bot", "/gateway/bot")
    }
}
