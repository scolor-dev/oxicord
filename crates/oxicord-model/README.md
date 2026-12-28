# oxicord-model

<img src="https://raw.githubusercontent.com/scolor-dev/oxicord/main/assets/oxicord.svg" width="96" alt="oxicord">

[日本語](https://github.com/scolor-dev/oxicord/blob/main/crates/oxicord-model/README.ja.md)

Discord API types for [oxicord](https://github.com/scolor-dev/oxicord), a Discord bot
library for Rust.

This crate holds the types only and does no I/O. The other oxicord crates are built on it.
Most bots want the [`oxicord`](https://crates.io/crates/oxicord) facade, which re-exports
this crate as `oxicord::model`. Use `oxicord-model` alone when you only need the types, for
example to talk to Discord through your own client.

## What it covers

- Types shared by the Gateway and REST (Snowflake IDs, `User`, `Guild`, `Channel`, `Message`,
  `Interaction`, `ApplicationCommand`, `VoiceState`, presence, ...) and their (de)serialization.
- Gateway payloads: what is sent (Identify, ...), received events (`DispatchEvent`), opcodes,
  close codes and `Intents`.
- Voice Gateway payloads (including DAVE binary messages), opcodes, close codes and
  encryption modes.
- Webhook Events payloads (`WebhookEvent`).
- Tokens and secret strings, which are redacted in `Debug` output.

Optional fields follow the official tables: "may be omitted" and "may be null" are kept
apart, and `Nullable` tells "leave unchanged" from "clear" in request bodies. The types are
checked by tests against Discord's OpenAPI specification and documentation.

This crate has no feature flags.

## Example

```rust
use oxicord_model::{CreateMessage, DispatchEvent};

fn main() -> Result<(), serde_json::Error> {
    // Type an event received from the Gateway
    let event = DispatchEvent::from_json("GUILD_DELETE", r#"{"id":"81384788765712384"}"#)?;
    if let DispatchEvent::GuildDelete(guild) = event {
        assert_eq!(guild.id.get(), 81384788765712384);
        assert!(!guild.unavailable); // the bot left or was removed
    }

    // Build a request body: fields left as `None` are not sent
    let body = CreateMessage {
        content: Some("hello".into()),
        ..CreateMessage::default()
    };
    assert_eq!(serde_json::to_string(&body)?, r#"{"content":"hello"}"#);
    Ok(())
}
```

## Links

- API documentation: <https://docs.rs/oxicord-model>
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
