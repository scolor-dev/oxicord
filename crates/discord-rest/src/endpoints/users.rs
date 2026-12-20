use discord_model::User;
use reqwest::Method;

use crate::{Request, Route};

/// `GET /users/@me`: ボット自身の情報。トークンが有効かの確認にも使える。
#[derive(Debug, Clone, Copy)]
pub struct GetCurrentUser;

impl Request for GetCurrentUser {
    type Response = User;

    fn route(&self) -> Route {
        Route::new(Method::GET, "/users/@me", "/users/@me")
    }
}
