use crate::route::route;
use crate::{Request, Route};
use discord_model::User;

/// `GET /users/@me`: ボット自身の情報。トークンが有効かの確認にも使える。
#[derive(Debug, Clone, Copy)]
pub struct GetCurrentUser;

impl Request for GetCurrentUser {
    type Response = User;

    fn route(&self) -> Route {
        route!(GET "/users/@me")
    }
}
