//! The Discord REST API (HTTP).
//!
//! # Responsibilities
//! - Authenticated requests (bot token, user access token, token in the URL,
//!   `OAuth2` client ID and secret) and typed responses. Also handles queries, the audit log
//!   reason (`X-Audit-Log-Reason`), file uploads (`multipart/form-data`),
//!   `application/x-www-form-urlencoded` bodies, and non-JSON responses (images, etc.).
//! - Respects rate limits (per bucket and global), and waits and retries on a 429.
//! - Per-endpoint definitions (registering application commands, sending and receiving
//!   messages, responding to interactions and followups, listing channels, etc.).
//! - The `OAuth2` flow ([`oauth2`], with the `oauth2` feature). Builds the authorization URL,
//!   verifies what comes back to the redirect, and exchanges, refreshes, runs the client
//!   credentials grant, and revokes at the token URL ([`endpoints::CreateOauth2Token`],
//!   [`endpoints::RevokeOauth2Token`]).
//!
//! # Out of scope
//! - The Gateway (the job of oxicord-gateway).
//! - Deciding what to call and when (the job of the app).
//! - Caching results.
//! - The server that receives the `OAuth2` redirect, and storing tokens (the job of the app).
//!
//! # Usage
//! ```no_run
//! # async fn f() -> Result<(), Box<dyn std::error::Error>> {
//! use oxicord_rest::{Bearer, Rest};
//! use oxicord_rest::endpoints::{GetGuild, GetMyUser, UpdateGuildMember};
//! use oxicord_model::{EditMember, GuildId, Nullable, UserId};
//!
//! let rest = Rest::new("token")?;
//! let me = rest.send(&GetMyUser).await?;
//!
//! // Optional query parameters are added with methods
//! let guild = rest.send(&GetGuild::new(GuildId::new(1)).with_counts(true)).await?;
//!
//! // The body is an oxicord-model type. An audit log reason can be added too
//! let body = EditMember {
//!     nick: Nullable::Value("oxicord".into()),
//!     ..Default::default()
//! };
//! let member = rest
//!     .send(&UpdateGuildMember::new(guild.id, UserId::new(2), body).reason("Asked to"))
//!     .await?;
//!
//! // Call as the user, with an OAuth2 access token
//! let user = rest.send(&Bearer::new(GetMyUser, "access-token")).await?;
//! # Ok(()) }
//! ```
//!
//! An app that has no bot and uses only `OAuth2` is created with [`Rest::without_token`]
//! (see [`oauth2`] for the whole `OAuth2` flow).
//!
//! # Features
//! - `aws-lc-rs` (default): the rustls crypto provider used by TLS. It is installed as the
//!   process-wide default when a [`Rest`] is created, unless one is installed already (whoever
//!   installs first wins). To use another provider (such as ring), turn it off and install that
//!   one with `rustls::crypto::CryptoProvider::install_default` before creating a [`Rest`]
//!   (otherwise creating it gives [`BuildError::NoCryptoProvider`]).
//! - `oauth2` (default): the [`oauth2`] module and the token URL endpoints. A bot that only
//!   uses its bot token can turn it off.
//!
//! # Behavior
//! - Checks the rate limits on every send. Only requests sent with the bot token count toward
//!   the global limit (Bearer, Basic, and unauthenticated ones only respect the per-bucket limits).
//! - Never puts tokens, client secrets, authorization codes, or tokens in URLs into logs,
//!   errors, or Debug output.

#![doc(
    html_logo_url = "https://raw.githubusercontent.com/scolor-dev/oxicord/main/assets/oxicord.svg",
    html_favicon_url = "https://raw.githubusercontent.com/scolor-dev/oxicord/main/assets/oxicord.svg"
)]
// The crate docs link to the oauth2 items, which are absent without the feature
#![cfg_attr(not(feature = "oauth2"), allow(rustdoc::broken_intra_doc_links))]

// Compiles the examples in the README files as doctests.
#[cfg(doctest)]
#[doc = include_str!("../README.md")]
#[doc = include_str!("../README.ja.md")]
struct ReadmeDoctests;

mod base64;
mod body;
mod client;
pub mod endpoints;
mod error;
#[cfg(feature = "oauth2")]
pub mod oauth2;
mod ratelimit;
mod request;
mod response;
mod route;
#[cfg(test)]
mod tests;
mod tls;

pub use body::{Body, File, Form, Part, UrlEncoded};
pub use client::{BuildError, Rest};
pub use error::Error;
// The user access token type lives in oxicord-model (it also appears in token responses and in
// the body that adds a user to a guild). It is used together with [`Bearer`], so re-export it here
pub use oxicord_model::BearerToken;
pub use request::{Auth, Bearer, Query, Request};
pub use response::{FromResponse, RawResponse};
pub use route::Route;

// HTTP types used by Route and Error. Re-exported so users need not depend on reqwest directly
pub use reqwest::{Method, StatusCode};
