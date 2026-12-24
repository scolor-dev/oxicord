//! 外から確かめるテスト (`tests/*.rs`) が共通で使うもの。
//!
//! 偽の HTTP サーバーは、crate の中のテストと同じもの (`src/tests/server.rs`) を読みこむ。

#![allow(dead_code, reason = "each test file uses only some of these")]

#[path = "../../src/tests/server.rs"]
mod server;

use oxicord_rest::{Request, Rest};
use tokio::time::timeout;

pub use server::{Server, WAIT, reply};

/// bot のトークン。
pub const BOT_TOKEN: &str = "secret-bot-token";
/// `OAuth2` のユーザーのアクセストークン。
pub const USER_TOKEN: &str = "secret-user-token";

/// [`BOT_TOKEN`] を持ち、`base` に送るクライアント。
pub fn rest(base: &str) -> Rest {
    Rest::with_base(BOT_TOKEN, base).unwrap()
}

/// 送って、成功したときの戻り値を返す (失敗したら panic)。
pub async fn send<R: Request>(rest: &Rest, request: &R) -> R::Response {
    timeout(WAIT, rest.send(request)).await.unwrap().unwrap()
}
