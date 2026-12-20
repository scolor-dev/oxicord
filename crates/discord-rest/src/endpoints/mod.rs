//! エンドポイントの定義。1 エンドポイント = 1 構造体。
//!
//! # 足し方
//! 1. Discord の API のまとまりごとのファイル (`channels.rs` など) に、パスの ID や
//!    送る中身を持つ構造体を書き、[`crate::Request`] を実装する。
//!    - `Response`: 成功したときに返ってくる型。本文がない (204) なら `()`。
//!    - `route`: `route!` で、メソッドとパスの形 (template) を 1 回だけ書く。
//!      `{...}` に入れる値は名前付きで渡す。主要パラメータ (`{channel_id}` /
//!      `{guild_id}` / `{webhook_id}` / `{webhook_token}` / `{interaction_id}` /
//!      `{interaction_token}`) は template から自動で決まる。
//!    - `body`: 本文があるときだけ。[`crate::Body::json`] を返す。
//!    - `auth`: URL の token で認証するもの (interaction への返答や followup) は
//!      [`crate::Auth::None`]。
//! 2. ここで `pub use` する。
//!
//! 送信・レート制限・エラー処理 ([`crate::Rest::send`]) には手を入れない。
//!
//! ```ignore
//! /// `POST /channels/{channel_id}/messages`: メッセージを送る。
//! pub struct CreateMessage<'a> {
//!     pub channel_id: ChannelId,
//!     pub content: &'a str,
//! }
//!
//! impl Request for CreateMessage<'_> {
//!     type Response = Message;
//!
//!     fn route(&self) -> Route {
//!         route!(POST "/channels/{channel_id}/messages", channel_id = self.channel_id)
//!     }
//!
//!     fn body(&self) -> Result<Body, serde_json::Error> {
//!         Body::json(&serde_json::json!({ "content": self.content }))
//!     }
//! }
//! ```

mod gateway;
mod users;

pub use gateway::GetGatewayBot;
pub use users::GetCurrentUser;
