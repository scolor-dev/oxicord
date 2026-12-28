# oxicord

<img src="https://raw.githubusercontent.com/scolor-dev/oxicord/main/assets/oxicord.svg" width="96" alt="oxicord">

[日本語](https://github.com/scolor-dev/oxicord/blob/main/README.ja.md)

A hand-written Discord bot library for Rust.

- **Gateway**: zlib-stream and zstd-stream transport compression, JSON or ETF encoding,
  automatic resume and reconnect, and sharding (fixed or Discord's recommended count,
  with Identify paced by `max_concurrency`).
- **REST**: every operation in Discord's OpenAPI specification, plus the endpoints that
  appear only in the documentation, with per-bucket and global rate limits.
- **Voice**: the Voice Gateway, RTP over UDP, transport encryption, and DAVE end-to-end
  encryption.
- **OAuth2**: authorization URLs with PKCE, code exchange, refresh, client credentials and
  revocation.
- **HTTP interactions and Webhook Events**: Ed25519 signature verification, typed bodies,
  and an optional small HTTP server.

The types are checked by tests against Discord's official OpenAPI specification and
documentation (see [`spec/`](https://github.com/scolor-dev/oxicord/blob/main/spec/README.md)).

## Crates

| Crate | What it does |
|---|---|
| [`oxicord`](https://github.com/scolor-dev/oxicord/tree/main/crates/oxicord) | The facade. Starts a bot from a token and intents, runs the shards, delivers typed events, gives access to REST, and joins voice channels. Start here. |
| [`oxicord-model`](https://github.com/scolor-dev/oxicord/tree/main/crates/oxicord-model) | Discord API types only: REST, Gateway, Voice Gateway, interactions and Webhook Events. |
| [`oxicord-gateway`](https://github.com/scolor-dev/oxicord/tree/main/crates/oxicord-gateway) | The main Gateway (WebSocket): connection, heartbeats, resume, compression, ETF and sharding. |
| [`oxicord-rest`](https://github.com/scolor-dev/oxicord/tree/main/crates/oxicord-rest) | The REST API (HTTP) and OAuth2. |
| [`oxicord-voice`](https://github.com/scolor-dev/oxicord/tree/main/crates/oxicord-voice) | Voice connections: sending and receiving Opus audio, with DAVE E2EE. |
| [`oxicord-webhook-server`](https://github.com/scolor-dev/oxicord/tree/main/crates/oxicord-webhook-server) | Receives what Discord sends over HTTP: interactions (Interactions Endpoint URL) and Webhook Events. |

`oxicord` re-exports `oxicord-model` as `oxicord::model` and the REST endpoints as
`oxicord::endpoints`. `oxicord-webhook-server` is not part of the facade; add it directly
when you receive interactions over HTTP instead of the Gateway.

## Feature flags

| Crate | Feature | Default | Description |
|---|---|---|---|
| `oxicord` | `voice` | yes | Joining voice channels (`Discord::join` / `leave` and the `oxicord-voice` types). Without it, `oxicord-voice` and its dependencies (DAVE, MLS) are not built. |
| `oxicord`, `oxicord-gateway` | `zlib-stream` | yes | zlib-stream transport compression (pure Rust, via `flate2`). |
| `oxicord`, `oxicord-gateway` | `zstd-stream` | yes | zstd-stream transport compression (builds `libzstd`). |
| `oxicord`, `oxicord-gateway` | `etf` | yes | ETF encoding of Gateway payloads (no extra dependencies). |
| `oxicord`, `oxicord-gateway`, `oxicord-rest`, `oxicord-voice` | `aws-lc-rs` | yes | The rustls crypto provider for TLS. |
| `oxicord`, `oxicord-rest` | `oauth2` | yes | The `OAuth2` flow: the `oxicord_rest::oauth2` module and the token URL endpoints (`CreateOauth2Token`, `RevokeOauth2Token`). |
| `oxicord-webhook-server` | `server` | yes | A small HTTP server (hyper) running as a tokio task. Turn it off to plug verification and typing into another server such as axum. |

The `oxicord` features pass through to the lower crates. To trim the build, turn off the
defaults and pick what you use, for example
`oxicord = { version = "0.1", default-features = false, features = ["aws-lc-rs"] }` for a bot
without voice, compression or ETF.

The TLS provider is rustls's process-wide default, so one provider serves the whole process.
The crates install theirs when they first need TLS, unless one is installed already: whoever
installs first wins, and a provider the app installs beforehand is kept. To use another
provider (such as `ring`), turn off `aws-lc-rs` and install that one with
`rustls::crypto::CryptoProvider::install_default` before starting the bot or creating a
`Rest` client (otherwise the start fails with an error).

For tests, `oxicord-gateway` and `oxicord-voice` have a `testing` feature (off by default)
with mock servers that stand in for Discord on localhost.

Building needs a C compiler: TLS uses `aws-lc-rs`, and `zstd-stream` builds `libzstd`.

## Example

```toml
[dependencies]
oxicord = "0.1"
tokio = { version = "1", features = ["macros", "rt-multi-thread"] }
```

This example uses the privileged `MESSAGE_CONTENT` intent. Enable it in the Bot settings of the Discord Developer Portal.

```rust,no_run
use oxicord::endpoints::CreateMessage;
use oxicord::model;
use oxicord::{DispatchEvent, Event, Intents};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let token = std::env::var("DISCORD_TOKEN")?;
    let oxicord::Bot { discord, mut events, task } = oxicord::builder(token)
        .intents(Intents::GUILDS | Intents::GUILD_MESSAGES | Intents::MESSAGE_CONTENT)
        .start()
        .await?;

    while let Some(event) = events.recv().await {
        match event {
            Event::Ready(ready) => println!("logged in as {}", ready.user.username),
            Event::Dispatch(DispatchEvent::MessageCreate(message)) if message.content == "!ping" => {
                let reply = model::CreateMessage {
                    content: Some("pong".into()),
                    ..model::CreateMessage::default()
                };
                discord.rest().send(&CreateMessage::new(message.channel_id, reply)).await?;
            }
            _ => {}
        }
    }
    task.await??;
    Ok(())
}
```

More examples are in each crate's `examples/` directory, for example
`DISCORD_TOKEN=... cargo run -p oxicord --example connect`.

## Status

oxicord is at version 0.1. It covers the whole API surface listed above, but the API may
still change between minor versions before 1.0.

## Minimum supported Rust version

Rust 1.90 (edition 2024). Raising it is not considered a breaking change before 1.0.

## Disclaimer

oxicord is an unofficial library. It is not affiliated with, endorsed by, or sponsored by
Discord Inc. "Discord" is a trademark of Discord Inc.

## License

Licensed under either of

- Apache License, Version 2.0 ([LICENSE-APACHE](https://github.com/scolor-dev/oxicord/blob/main/LICENSE-APACHE) or
  <http://www.apache.org/licenses/LICENSE-2.0>)
- MIT license ([LICENSE-MIT](https://github.com/scolor-dev/oxicord/blob/main/LICENSE-MIT) or <http://opensource.org/licenses/MIT>)

at your option.

Unless you explicitly state otherwise, any contribution intentionally submitted for
inclusion in the work by you, as defined in the Apache-2.0 license, shall be dual licensed
as above, without any additional terms or conditions.

The files in [`spec/`](https://github.com/scolor-dev/oxicord/blob/main/spec/README.md) are Discord's specifications and documentation,
vendored unmodified for the tests. They keep their own licenses (MIT, CC BY-SA 4.0 and
CC BY-NC-SA 4.0) and are not part of any crate package; see [`spec/README.md`](https://github.com/scolor-dev/oxicord/blob/main/spec/README.md).
