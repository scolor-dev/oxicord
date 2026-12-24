//! Discord の REST API (HTTP)。
//!
//! # 責務
//! - 認証付きのリクエスト (bot のトークン・ユーザーのアクセストークン・URL の token・
//!   `OAuth2` のクライアントの ID と秘密) と、レスポンスの型付け。クエリ、監査ログの理由
//!   (`X-Audit-Log-Reason`)、ファイルの送信 (`multipart/form-data`)、
//!   `application/x-www-form-urlencoded` の本文、JSON でない応答 (画像など) も扱う。
//! - レート制限 (bucket ごと・グローバル) を守り、429 を受けたら待って再試行する。
//! - エンドポイントごとの定義 (アプリケーションコマンドの登録、メッセージの送受信、
//!   interaction への応答・followup、チャンネル一覧など)。
//! - `OAuth2` の流れ ([`oauth2`])。認可の URL を作り、戻り先に付いてきたものを確かめ、
//!   トークンの URL で交換・リフレッシュ・client credentials grant・無効化をする
//!   ([`endpoints::CreateOauth2Token`], [`endpoints::RevokeOauth2Token`])。
//!
//! # 責務でないもの
//! - Gateway (oxicord-gateway の役目)。
//! - いつ何を呼ぶかの判断 (app の役目)。
//! - 結果のキャッシュ。
//! - `OAuth2` の戻り先を受けるサーバーと、トークンの保存 (app の役目)。
//!
//! # 使い方
//! ```no_run
//! # async fn f() -> Result<(), Box<dyn std::error::Error>> {
//! use oxicord_rest::{Bearer, Rest};
//! use oxicord_rest::endpoints::{GetGuild, GetMyUser, UpdateGuildMember};
//! use oxicord_model::{EditMember, GuildId, Nullable, UserId};
//!
//! let rest = Rest::new("token")?;
//! let me = rest.send(&GetMyUser).await?;
//!
//! // 任意のクエリはメソッドで足す
//! let guild = rest.send(&GetGuild::new(GuildId::new(1)).with_counts(true)).await?;
//!
//! // 本文は oxicord-model の型。監査ログの理由も足せる
//! let body = EditMember {
//!     nick: Nullable::Value("oxicord".into()),
//!     ..Default::default()
//! };
//! let member = rest
//!     .send(&UpdateGuildMember::new(guild.id, UserId::new(2), body).reason("お願いされたので"))
//!     .await?;
//!
//! // OAuth2 のアクセストークンで、ユーザーとして呼ぶ
//! let user = rest.send(&Bearer::new(GetMyUser, "access-token")).await?;
//! # Ok(()) }
//! ```
//!
//! bot を持たず `OAuth2` だけを使うアプリは、[`Rest::without_token`] で作る
//! (`OAuth2` の流れの全体は [`oauth2`] を見る)。
//!
//! # 動き
//! - 送るたびにレート制限を確かめる。bot のトークンで送るものだけがグローバルの制限を数える
//!   (Bearer・Basic・認証なしのものは、bucket ごとの制限だけを守る)。
//! - トークン・クライアントの秘密・認可コード・URL の token は、ログ・エラー・Debug に出さない。

mod body;
mod client;
pub mod endpoints;
mod error;
pub mod oauth2;
mod ratelimit;
mod request;
mod response;
mod route;
#[cfg(test)]
mod tests;

pub use body::{Body, File, Form, Part, UrlEncoded};
pub use client::{BuildError, Rest};
pub use error::Error;
// ユーザーのアクセストークンの型は oxicord-model にある (トークンの応答や、ユーザーを
// サーバーに入れる本文にも入るため)。[`Bearer`] と一緒に使うので、ここからも使えるようにしておく
pub use oxicord_model::BearerToken;
pub use request::{Auth, Bearer, Query, Request};
pub use response::{FromResponse, RawResponse};
pub use route::Route;

// Route と Error が使う HTTP の型。使う側が reqwest に直接依存しなくて済むように出す
pub use reqwest::{Method, StatusCode};
