# oxicord

<img src="https://raw.githubusercontent.com/scolor-dev/oxicord/main/assets/oxicord.svg" width="96" alt="oxicord">

[日本語](https://github.com/scolor-dev/oxicord/blob/main/crates/oxicord/README.ja.md)

A hand-written Discord bot library for Rust. This is the facade crate: one handle for the
Gateway, REST and voice. Start here.

`oxicord` starts a bot from a token and intents, runs the shards, delivers typed events,
gives access to REST and joins voice channels. It is built on the lower crates
[`oxicord-model`](https://crates.io/crates/oxicord-model),
[`oxicord-gateway`](https://crates.io/crates/oxicord-gateway),
[`oxicord-rest`](https://crates.io/crates/oxicord-rest) and
[`oxicord-voice`](https://crates.io/crates/oxicord-voice), which can also be used alone.
To receive interactions over HTTP instead of the Gateway, add
[`oxicord-webhook-server`](https://crates.io/crates/oxicord-webhook-server).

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

- **Types**: `oxicord::model` is `oxicord-model`; the REST endpoints are in `oxicord::endpoints`.
- **Shards**: `Builder::shards` takes `Shards::Fixed(n)` or `Shards::Recommended`; Identify is
  paced by `max_concurrency`. Events of all shards arrive in one `Events`.
- **Voice**: `Discord::join(guild_id, channel_id)` returns a `Voice` that sends and receives
  Opus; `Discord::leave` leaves. Joining needs the `GUILD_VOICE_STATES` intent, because it
  waits for `VOICE_STATE_UPDATE`. Audio is Opus as is: encoding and decoding PCM is up to you.
- **Gateway transport**: `Builder::compression` (zlib-stream / zstd-stream) and
  `Builder::encoding` (JSON / ETF).

The runnable examples in
[`examples/`](https://github.com/scolor-dev/oxicord/tree/main/crates/oxicord/examples) are
`connect` and `voice_echo`, for example `DISCORD_TOKEN=... cargo run -p oxicord --example connect`.

## Feature flags

| Feature | Default | Description |
|---|---|---|
| `voice` | yes | Joining voice channels (`Discord::join` / `leave` and the voice types). Without it, `oxicord-voice` and its dependencies are not built. |
| `zlib-stream` / `zstd-stream` | yes | The transport compressions of `Builder::compression`. |
| `etf` | yes | `Encoding::Etf` for `Builder::encoding`. |
| `aws-lc-rs` | yes | The rustls crypto provider for TLS. To use another one (such as `ring`), turn it off and install that one with `rustls::crypto::CryptoProvider::install_default` first. |
| `oauth2` | yes | The OAuth2 token URL endpoints in `endpoints` (`CreateOauth2Token`, `RevokeOauth2Token`). |

Each passes through to the lower crates. Turn off what you do not use with
`default-features = false`, for example
`oxicord = { version = "0.1", default-features = false, features = ["aws-lc-rs"] }`.

## Links

- API documentation: <https://docs.rs/oxicord>
- Repository: <https://github.com/scolor-dev/oxicord>
- Overview of all crates: [the oxicord README](https://github.com/scolor-dev/oxicord/blob/main/README.md)

## Minimum supported Rust version

Rust 1.90 (edition 2024). Building needs a C compiler: TLS uses `aws-lc-rs`, and
zstd-stream compression builds `libzstd`.

## Disclaimer

oxicord is an unofficial library. It is not affiliated with, endorsed by, or sponsored by
Discord Inc. "Discord" is a trademark of Discord Inc.

## License

Licensed under either of
[Apache License, Version 2.0](https://github.com/scolor-dev/oxicord/blob/main/LICENSE-APACHE) or
[MIT license](https://github.com/scolor-dev/oxicord/blob/main/LICENSE-MIT) at your option.
