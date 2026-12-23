//! Discord から HTTP で届くものの受け口 (Interactions Endpoint URL と Webhook Events URL)。
//!
//! # 責務
//! - 署名 (`X-Signature-Ed25519` / `X-Signature-Timestamp`、Ed25519) の確かめ。
//!   アプリの公開鍵は [`Verifier::new`] で 1 度だけ確かめる。
//! - 確かめた本文を型の付いた値にする: interaction ([`InteractionRequest`]) と
//!   Webhook Events ([`WebhookRequest`])。`PING` もここで見分ける。
//! - 返す HTTP の応答 ([`Response`]: ステータス・`Content-Type`・本文) を作る。
//!
//! 署名の確かめと型付けは HTTP サーバーに依らない。ヘッダの値 2 つと本文のバイト列だけで
//! 使えるので、axum などの HTTP サーバーに組みこんで、[`Verifier::interaction`] /
//! [`Verifier::webhook_event`] と [`Response`] を使う。
//!
//! # 責務でないもの
//! - HTTPS (TLS)。前に置いたトンネルかリバースプロキシ (Cloudflare Tunnel など) が受け、
//!   ここには HTTP で渡す想定。Discord は公開された HTTPS の URL にしか送らない。
//! - interaction にあとから答えること (followup・元の応答の編集)。それは REST
//!   (discord-rest) で、interaction のトークンを使ってする。
//! - ファイルを付けた応答 (`multipart/form-data`)。HTTP の応答では JSON だけを返す。
//!   ファイルを付けるなら defer してから REST で送る。
//! - イベントの型 (discord-model の [`Interaction`](discord_model::Interaction) と
//!   [`WebhookEvent`](discord_model::WebhookEvent))。
//! - 何に答えるかの判断 (app の役目)。
//!
//! # 使い方
//! ```
//! use discord_webhook_server::{InteractionRequest, Response, SignatureHeaders, Verifier};
//!
//! fn on_post(verifier: &Verifier, headers: &[(&str, &str)], body: &[u8]) -> Response {
//!     let headers = SignatureHeaders::from_fn(|name| {
//!         headers
//!             .iter()
//!             .find(|(n, _)| n.eq_ignore_ascii_case(name))
//!             .map(|(_, v)| *v)
//!     });
//!     match verifier.interaction(headers, body) {
//!         Ok(InteractionRequest::Ping) => InteractionRequest::ping_response(),
//!         Ok(InteractionRequest::Interaction(interaction)) => {
//!             // 3 秒以内に Response::interaction(&...) を返す
//!             Response::internal_error()
//!         }
//!         Err(rejection) => rejection.response(), // 401 か 400
//!     }
//! }
//! ```
//!
//! # 動き
//! - 署名が合わない・ヘッダがないものには 401 を返す (Discord はわざと正しくない署名を送って
//!   確かめてくる。通すと受け口の URL を消される)。署名は合うが本文が読めないものには 400。
//! - interaction の `PING` には `PONG`、Webhook Events の `PING` には 204 を、[`Verifier`] の
//!   呼び出し側が答える。app には渡さない。
//! - 本文やトークンはログに出さない。

mod request;
mod response;
mod verify;

#[cfg(test)]
mod tests;

pub use request::{InteractionRequest, ReceivedEvent, Rejection, WebhookRequest};
pub use response::{JSON, Response, TEXT};
pub use verify::{
    KeyError, SIGNATURE_HEADER, SignatureHeaders, TIMESTAMP_HEADER, Verifier, VerifyError,
};
