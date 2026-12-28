# oxicord-gateway

<img src="https://raw.githubusercontent.com/scolor-dev/oxicord/main/assets/oxicord.svg" width="96" alt="oxicord">

[日本語](https://github.com/scolor-dev/oxicord/blob/main/crates/oxicord-gateway/README.ja.md)

The main Discord Gateway (WebSocket) for [oxicord](https://github.com/scolor-dev/oxicord),
a Discord bot library for Rust.

Most bots want the [`oxicord`](https://crates.io/crates/oxicord) facade, which runs the
shards for you, types the events and joins voice channels. `oxicord-gateway` can also be
used alone when you only need the Gateway connection.

## What it covers

- Connection, Identify, heartbeats, Resume and reconnection, with a decision for each close code.
- Dispatches forwarded as events, and commands sent to the Gateway (Voice State Update,
  Presence Update, ...) within Discord's send limit.
- Sharding (`ShardGroup`): runs several shards together, paces Identify by `max_concurrency`,
  merges their events and sends guild commands to the right shard.
- Transport compression (zlib-stream, zstd-stream) and the ETF encoding.

Outside, you see only a handle that sends commands and an event receiver. Reconnection is
handled inside; only changes in the connection state arrive as events.

Used alone, it connects to the default Gateway URL (`DEFAULT_URL`) and does not check the
session start limit. The facade asks REST (`GET /gateway/bot`) for both before it starts.

## Feature flags

| Feature | Default | Description |
|---|---|---|
| `zlib-stream` | yes | zlib-stream transport compression (pure Rust, via `flate2`). |
| `zstd-stream` | yes | zstd-stream transport compression (builds `libzstd`). |
| `etf` | yes | ETF encoding of payloads (no extra dependencies). |
| `aws-lc-rs` | yes | The rustls crypto provider for TLS. To use another one (such as `ring`), turn it off and install that one with `rustls::crypto::CryptoProvider::install_default` first. |

Turn off what you do not use with `default-features = false`. For tests, the `testing`
feature (off by default) adds a mock Gateway that stands in for Discord on localhost.

## Example

```rust,no_run
use oxicord_gateway::{Gateway, GatewayConfig, GatewayEvent, Intents};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let token = std::env::var("DISCORD_TOKEN")?;
    let config = GatewayConfig::new(token, Intents::GUILDS | Intents::GUILD_MESSAGES);
    let Gateway { handle, mut events, task } = Gateway::spawn(config);

    while let Some(event) = events.recv().await {
        match event {
            GatewayEvent::Ready(ready) => println!("logged in as {}", ready.user.username),
            GatewayEvent::Dispatch(d) if d.name == "MESSAGE_CREATE" => {
                println!("{}", d.raw());
                handle.shutdown();
            }
            _ => {}
        }
    }
    task.await??;
    Ok(())
}
```

A runnable example is in
[`examples/`](https://github.com/scolor-dev/oxicord/tree/main/crates/oxicord-gateway/examples):
`DISCORD_TOKEN=... cargo run -p oxicord-gateway --example gateway`.

## Links

- API documentation: <https://docs.rs/oxicord-gateway>
- Repository: <https://github.com/scolor-dev/oxicord>
- Overview of all crates: [the oxicord README](https://github.com/scolor-dev/oxicord/blob/main/README.md)

## Minimum supported Rust version

Rust 1.90 (edition 2024). Building needs a C compiler: TLS uses `aws-lc-rs`, and
`zstd-stream` builds `libzstd`.

## Disclaimer

oxicord is an unofficial library. It is not affiliated with, endorsed by, or sponsored by
Discord Inc. "Discord" is a trademark of Discord Inc.

## License

Licensed under either of
[Apache License, Version 2.0](https://github.com/scolor-dev/oxicord/blob/main/LICENSE-APACHE) or
[MIT license](https://github.com/scolor-dev/oxicord/blob/main/LICENSE-MIT) at your option.
