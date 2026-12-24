//! Discord から HTTP で届くものの受け口 (Interactions Endpoint URL と Webhook Events URL)。
//!
//! # 責務
//! - 署名 (`X-Signature-Ed25519` / `X-Signature-Timestamp`、Ed25519) の確かめ。
//!   アプリの公開鍵は [`Verifier::new`] で 1 度だけ確かめる。
//! - 確かめた本文を型の付いた値にする: interaction ([`InteractionRequest`]) と
//!   Webhook Events ([`WebhookRequest`])。`PING` もここで見分ける。
//! - 返す HTTP の応答 ([`Response`]: ステータス・`Content-Type`・本文) を作る。
//! - (`server` feature) 小さな HTTP サーバー ([`WebhookServer`])。同じプロセスの tokio タスクとして
//!   動き、届いたものをチャネルで app に渡す。
//!
//! 署名の確かめと型付けは HTTP サーバーに依らない。ヘッダの値 2 つと本文のバイト列だけで
//! 使えるので、axum などに組みこむときは `default-features = false` にして、
//! [`Verifier::interaction`] / [`Verifier::webhook_event`] と [`Response`] だけを使う。
//!
//! # 責務でないもの
//! - HTTPS (TLS)。前に置いたトンネルかリバースプロキシ (Cloudflare Tunnel など) が受け、
//!   ここには HTTP で渡す想定。Discord は公開された HTTPS の URL にしか送らない。
//! - interaction にあとから答えること (followup・元の応答の編集)。それは REST
//!   (oxicord-rest) で、interaction のトークンを使ってする。
//! - ファイルを付けた応答 (`multipart/form-data`)。HTTP の応答では JSON だけを返す。
//!   ファイルを付けるなら defer してから REST で送る。
//! - イベントの型 (oxicord-model の [`Interaction`](oxicord_model::Interaction) と
//!   [`WebhookEvent`](oxicord_model::WebhookEvent))。
//! - 何に答えるかの判断 (app の役目)。
//!
//! # 使い方
//! ```no_run
//! # #[cfg(feature = "server")]
//! # async fn f() -> Result<(), Box<dyn std::error::Error>> {
//! use oxicord_model::{InteractionMessage, InteractionResponse};
//! use oxicord_webhook_server::{Incoming, Verifier, WebhookServer, WebhookServerConfig};
//!
//! let verifier = Verifier::new("アプリの公開鍵 (16 進)")?;
//! let WebhookServer { handle, mut events, task } =
//!     WebhookServer::bind("127.0.0.1:8080", WebhookServerConfig::new(verifier)).await?;
//!
//! while let Some(incoming) = events.recv().await {
//!     match incoming {
//!         Incoming::Interaction(pending) => {
//!             let reply = InteractionMessage {
//!                 content: Some("hello".into()),
//!                 ..Default::default()
//!             };
//!             pending.respond(InteractionResponse::ChannelMessageWithSource(reply)).ok();
//!         }
//!         Incoming::Event(event) => println!("{:?}", event.decode()?),
//!         _ => {}
//!     }
//! }
//! # handle.shutdown();
//! task.await?;
//! # Ok(()) }
//! ```
//!
//! ほかの HTTP サーバーに組みこむとき:
//! ```
//! use oxicord_webhook_server::{InteractionRequest, Response, SignatureHeaders, Verifier};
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
//!         // この crate があとから種類を足したとき
//!         Ok(_) => Response::internal_error(),
//!         Err(rejection) => rejection.response(), // 401 か 400
//!     }
//! }
//! ```
//!
//! # 動き
//! - 署名が合わない・ヘッダがないものには 401 を返す (Discord はわざと正しくない署名を送って
//!   確かめてくる。通すと受け口の URL を消される)。署名は合うが本文が読めないものには 400。
//! - interaction の `PING` には `PONG`、Webhook Events の `PING` には 204 を、サーバー
//!   (か [`Verifier`] の呼び出し側) が答える。app には渡さない。
//! - (サーバー) interaction は [`PendingInteraction`] として app に渡し、答えを
//!   [`WebhookServerConfig::response_timeout`] (既定 2.5 秒。Discord は 3 秒で見切る) まで待つ。
//!   来なければ [`TimeoutAction`] に従い、既定では 500 を返す (`Defer` にすると代わりに defer する)。
//!   app が答えずに drop したら、すぐに 500 を返す。
//! - (サーバー) Webhook Events は、受け取ったらすぐ 204 を返してから app に渡す
//!   (Discord は 3 秒以内の 204 を求め、返さないと送り直してくる)。中身はまだ読まず
//!   ([`ReceivedEvent::decode`] で読む)、形が合わなくても 204 を返す。
//! - (サーバー) app が [`WebhookServerEvents`] を drop していたら 503 を返す (Webhook Events は
//!   送り直される)。[`WebhookServerEvents`] の容量は無制限で、受け取らずにたまっていくと
//!   一定数ごとにログに警告を出す。
//! - (サーバー) 受け口のパス (既定 `/interactions` と `/events`) 以外は 404、POST 以外は 405、
//!   本文が上限 (既定 1 MiB) を超えたら 413。HTTP/1.1 だけを受ける。
//! - (サーバー) 止めるときは新しい接続を受けるのをやめ、処理中のリクエストが終わるのを待つ。
//! - (サーバー) 本文を読み終える前に答えたとき (404 / 405 / 413 など) も、応答が RST で
//!   失われないよう、送る側を閉じてから残りを読み捨てて (最長 2 秒・16 MiB) 閉じる。
//! - 本文やトークンはログに出さない。
//!
//! # feature
//! - `server` (既定で有効): [`WebhookServer`] を使えるようにする (hyper, hyper-util, tokio)。

#![warn(missing_docs)]

mod request;
mod response;
#[cfg(feature = "server")]
mod server;
mod verify;

#[cfg(test)]
mod tests;

pub use request::{InteractionRequest, ReceivedEvent, Rejection, WebhookRequest};
pub use response::{JSON, Response, TEXT};
#[cfg(feature = "server")]
pub use server::{
    Incoming, Late, PendingInteraction, Responder, TimeoutAction, WebhookServer,
    WebhookServerConfig, WebhookServerEvents, WebhookServerHandle,
};
pub use verify::{
    KeyError, SIGNATURE_HEADER, SignatureHeaders, TIMESTAMP_HEADER, Verifier, VerifyError,
};
