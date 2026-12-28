//! The receiver for what Discord sends over HTTP (the Interactions Endpoint URL and the Webhook
//! Events URL).
//!
//! # Responsibilities
//! - Verifying signatures (`X-Signature-Ed25519` / `X-Signature-Timestamp`, Ed25519).
//!   The app's public key is checked only once, in [`Verifier::new`].
//! - Turning verified bodies into typed values: interactions ([`InteractionRequest`]) and
//!   Webhook Events ([`WebhookRequest`]). `PING` is also told apart here.
//! - Building the HTTP response to return ([`Response`]: status, `Content-Type`, body).
//! - (`server` feature) A small HTTP server ([`WebhookServer`]). It runs as a tokio task in the
//!   same process and hands what arrives to the app over a channel.
//!
//! Signature verification and typing do not depend on an HTTP server. They work with just the
//! two header values and the body bytes, so when embedding in axum or the like, set
//! `default-features = false` and use only [`Verifier::interaction`] / [`Verifier::webhook_event`]
//! and [`Response`].
//!
//! # Out of scope
//! - HTTPS (TLS). A tunnel or reverse proxy in front (Cloudflare Tunnel, etc.) is expected to
//!   receive it and pass it here over HTTP. Discord only sends to public HTTPS URLs.
//! - Answering an interaction later (followups, editing the original response). That is done
//!   over REST (oxicord-rest) with the interaction token.
//! - Responses with files (`multipart/form-data`). The HTTP response only returns JSON.
//!   To attach files, defer and then send them over REST.
//! - The event types (oxicord-model's [`Interaction`](oxicord_model::Interaction) and
//!   [`WebhookEvent`](oxicord_model::WebhookEvent)).
//! - Deciding what to answer (the app's job).
//!
//! # Usage
//! ```no_run
//! # #[cfg(feature = "server")]
//! # async fn f() -> Result<(), Box<dyn std::error::Error>> {
//! use oxicord_model::{InteractionMessage, InteractionResponse};
//! use oxicord_webhook_server::{Incoming, Verifier, WebhookServer, WebhookServerConfig};
//!
//! let verifier = Verifier::new("the app's public key (hex)")?;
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
//! When embedding in another HTTP server:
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
//!             // Return Response::interaction(&...) within 3 seconds
//!             Response::internal_error()
//!         }
//!         // When this crate adds more kinds later
//!         Ok(_) => Response::internal_error(),
//!         Err(rejection) => rejection.response(), // 401 or 400
//!     }
//! }
//! ```
//!
//! # Behavior
//! - Requests with a mismatched signature or missing headers get 401 (Discord deliberately sends
//!   invalid signatures to check; letting them through gets the endpoint URL removed). Requests
//!   whose signature matches but whose body cannot be read get 400.
//! - The server (or the caller of [`Verifier`]) answers an interaction `PING` with `PONG` and a
//!   Webhook Events `PING` with 204. These are not handed to the app.
//! - (Server) An interaction is handed to the app as a [`PendingInteraction`], and the answer is
//!   awaited up to [`WebhookServerConfig::response_timeout`] (2.5 seconds by default; Discord gives
//!   up at 3 seconds). If none comes, [`TimeoutAction`] applies; by default 500 is returned (with
//!   `Defer` it defers instead). If the app drops it without answering, 500 is returned at once.
//! - (Server) Webhook Events get 204 as soon as they are received, then are handed to the app
//!   (Discord requires a 204 within 3 seconds and resends otherwise). The body is not read yet
//!   (read it with [`ReceivedEvent::decode`]), and 204 is returned even if its shape does not fit.
//! - (Server) If the app has dropped [`WebhookServerEvents`], 503 is returned (Webhook Events are
//!   resent). [`WebhookServerEvents`] is unbounded; if events pile up unreceived, a warning is
//!   logged every so many.
//! - (Server) Paths other than the endpoint paths (`/interactions` and `/events` by default) get
//!   404, methods other than POST get 405, and bodies over the limit (1 MiB by default) get 413.
//!   Only HTTP/1.1 is accepted.
//! - (Server) On shutdown it stops accepting new connections and waits for in-flight requests
//!   to finish.
//! - (Server) Even when answering before the body has been fully read (404 / 405 / 413, etc.),
//!   so that the response is not lost to an RST, it closes the sending side, reads and discards
//!   the rest (up to 2 seconds / 16 MiB), then closes.
//! - Bodies and tokens are never logged.
//!
//! # Features
//! - `server` (enabled by default): enables [`WebhookServer`] (hyper, hyper-util, tokio).

#![doc(
    html_logo_url = "https://raw.githubusercontent.com/scolor-dev/oxicord/main/assets/oxicord.svg",
    html_favicon_url = "https://raw.githubusercontent.com/scolor-dev/oxicord/main/assets/oxicord.svg"
)]
#![warn(missing_docs)]

// Compiles the examples in the README files as doctests (they use the server).
#[cfg(all(doctest, feature = "server"))]
#[doc = include_str!("../README.md")]
#[doc = include_str!("../README.ja.md")]
struct ReadmeDoctests;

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
