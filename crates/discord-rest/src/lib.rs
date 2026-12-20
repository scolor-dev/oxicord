//! Discord の REST API (HTTP)。
//!
//! # 責務
//! - 認証付きのリクエストと、レスポンスの型付け。
//! - レート制限 (bucket ごと・グローバル) を守り、429 を受けたら待って再試行する。
//! - エンドポイントごとの定義 (アプリケーションコマンドの登録、メッセージの送受信、
//!   interaction への応答・followup、チャンネル一覧など)。
//!
//! # 責務でないもの
//! - Gateway (discord-gateway の役目)。
//! - いつ何を呼ぶかの判断 (app の役目)。
//! - 結果のキャッシュ。
//!
//! # 使い方
//! ```no_run
//! # async fn f() -> Result<(), Box<dyn std::error::Error>> {
//! use discord_rest::{Rest, endpoints::GetCurrentUser};
//!
//! let rest = Rest::new("token")?;
//! let me = rest.send(&GetCurrentUser).await?;
//! # Ok(()) }
//! ```

mod client;
pub mod endpoints;
mod error;
mod ratelimit;
mod request;
mod route;
#[cfg(test)]
mod tests;

pub use client::{BuildError, Rest};
pub use error::Error;
pub use request::{Auth, Body, Request};
pub use route::Route;

// Route と Error が使う HTTP の型。使う側が reqwest に直接依存しなくて済むように出す
pub use reqwest::{Method, StatusCode};
