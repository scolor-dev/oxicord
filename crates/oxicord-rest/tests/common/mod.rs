//! Shared helpers for the tests from outside the crate (`tests/*.rs`).
//!
//! The fake HTTP server is the same one as the tests inside the crate (`src/tests/server.rs`), loaded here.

#![allow(dead_code, reason = "each test file uses only some of these")]

#[path = "../../src/tests/server.rs"]
mod server;

use oxicord_rest::{Request, Rest};
use tokio::time::timeout;

pub use server::{Server, WAIT, reply};

/// The bot token.
pub const BOT_TOKEN: &str = "secret-bot-token";
/// An `OAuth2` user access token.
pub const USER_TOKEN: &str = "secret-user-token";

/// A client holding [`BOT_TOKEN`] that sends to `base`.
pub fn rest(base: &str) -> Rest {
    Rest::with_base(BOT_TOKEN, base).unwrap()
}

/// Sends and returns the value on success (panics on failure).
pub async fn send<R: Request>(rest: &Rest, request: &R) -> R::Response {
    timeout(WAIT, rest.send(request)).await.unwrap().unwrap()
}
