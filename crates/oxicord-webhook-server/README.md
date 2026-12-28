# oxicord-webhook-server

<img src="https://raw.githubusercontent.com/scolor-dev/oxicord/main/assets/oxicord.svg" width="96" alt="oxicord">

[日本語](https://github.com/scolor-dev/oxicord/blob/main/crates/oxicord-webhook-server/README.ja.md)

The receiver for what Discord sends over HTTP, for [oxicord](https://github.com/scolor-dev/oxicord),
a Discord bot library for Rust: interactions (the Interactions Endpoint URL) and Webhook Events.

This crate is not part of the [`oxicord`](https://crates.io/crates/oxicord) facade, which
receives interactions over the Gateway. Add `oxicord-webhook-server` directly when you
receive them over HTTP instead. It works alone, or next to the facade.

## What it covers

- Signature verification (`X-Signature-Ed25519` / `X-Signature-Timestamp`, Ed25519).
- Typing verified bodies: interactions (`InteractionRequest`) and Webhook Events
  (`WebhookRequest`), with `PING` told apart.
- Building the HTTP response (`Response`): status, `Content-Type` and body.
- With the `server` feature, a small HTTP server (`WebhookServer`) running as a tokio task
  that hands what arrives to the app over a channel and applies Discord's 3-second limit.

Verification and typing need only the two header values and the body bytes, so they can be
plugged into another server such as axum. TLS is not handled: put a tunnel or reverse proxy
in front. Followups and files are sent over REST with `oxicord-rest`.

## Feature flags

| Feature | Default | Description |
|---|---|---|
| `server` | yes | The HTTP server (hyper, hyper-util, tokio). Turn it off with `default-features = false` to use only verification, typing and `Response`. |

## Example

```rust,no_run
use oxicord_model::{InteractionMessage, InteractionResponse};
use oxicord_webhook_server::{Incoming, Verifier, WebhookServer, WebhookServerConfig};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let verifier = Verifier::new(&std::env::var("DISCORD_PUBLIC_KEY")?)?;
    let WebhookServer { mut events, task, .. } =
        WebhookServer::bind("127.0.0.1:8080", WebhookServerConfig::new(verifier)).await?;

    while let Some(incoming) = events.recv().await {
        match incoming {
            Incoming::Interaction(pending) => {
                let reply = InteractionMessage {
                    content: Some("hello".into()),
                    ..Default::default()
                };
                pending.respond(InteractionResponse::ChannelMessageWithSource(reply)).ok();
            }
            Incoming::Event(event) => println!("{:?}", event.decode()?),
            _ => {}
        }
    }
    task.await?;
    Ok(())
}
```

A runnable example is in
[`examples/`](https://github.com/scolor-dev/oxicord/tree/main/crates/oxicord-webhook-server/examples):
`DISCORD_PUBLIC_KEY=... WEBHOOK_SERVER_ADDR=127.0.0.1:8080 cargo run -p oxicord-webhook-server --example webhook_server`.

## Links

- API documentation: <https://docs.rs/oxicord-webhook-server>
- Repository: <https://github.com/scolor-dev/oxicord>
- Overview of all crates: [the oxicord README](https://github.com/scolor-dev/oxicord/blob/main/README.md)

## Minimum supported Rust version

Rust 1.90 (edition 2024).

## Disclaimer

oxicord is an unofficial library. It is not affiliated with, endorsed by, or sponsored by
Discord Inc. "Discord" is a trademark of Discord Inc.

## License

Licensed under either of
[Apache License, Version 2.0](https://github.com/scolor-dev/oxicord/blob/main/LICENSE-APACHE) or
[MIT license](https://github.com/scolor-dev/oxicord/blob/main/LICENSE-MIT) at your option.
