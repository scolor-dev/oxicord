# oxicord-rest

<img src="https://raw.githubusercontent.com/scolor-dev/oxicord/main/assets/oxicord.svg" width="96" alt="oxicord">

[日本語](https://github.com/scolor-dev/oxicord/blob/main/crates/oxicord-rest/README.ja.md)

The Discord REST API (HTTP) and OAuth2 for [oxicord](https://github.com/scolor-dev/oxicord),
a Discord bot library for Rust.

Most bots want the [`oxicord`](https://crates.io/crates/oxicord) facade, which gives access
to this client through `Discord::rest` and re-exports the endpoints as `oxicord::endpoints`.
`oxicord-rest` can also be used alone, for example in a tool that only calls REST or in an
app that uses only OAuth2.

## What it covers

- Authenticated requests (bot token, user access token, token in the URL, OAuth2 client ID
  and secret) and typed responses, with queries, the audit log reason, file uploads, form
  bodies and non-JSON responses.
- Every operation in Discord's OpenAPI specification, plus the endpoints that appear only in
  the documentation, each as a type in `endpoints`.
- Rate limits, per bucket and global; on a 429 it waits and retries.
- The OAuth2 flow (`oauth2`): authorization URLs with PKCE, checking the redirect, code
  exchange, refresh, client credentials and revocation.
- Tokens, client secrets and authorization codes never appear in logs, errors or `Debug`.

## Feature flags

| Feature | Default | Description |
|---|---|---|
| `aws-lc-rs` | yes | The rustls crypto provider for TLS. To use another one (such as `ring`), turn it off and install that one with `rustls::crypto::CryptoProvider::install_default` first. |
| `oauth2` | yes | The OAuth2 flow: the `oauth2` module and the token URL endpoints (`CreateOauth2Token`, `RevokeOauth2Token`). A bot that only uses its bot token can turn it off. |

## Example

```rust,no_run
use oxicord_model::{EditMember, GuildId, Nullable, UserId};
use oxicord_rest::endpoints::{GetGuild, GetMyUser, UpdateGuildMember};
use oxicord_rest::Rest;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let rest = Rest::new(&std::env::var("DISCORD_TOKEN")?)?;
    let me = rest.send(&GetMyUser).await?;
    println!("logged in as {}", me.username);

    // Optional query parameters are added with methods
    let guild = rest.send(&GetGuild::new(GuildId::new(1)).with_counts(true)).await?;

    // The body is an oxicord-model type. An audit log reason can be added too
    let body = EditMember {
        nick: Nullable::Value("oxicord".into()),
        ..Default::default()
    };
    rest.send(&UpdateGuildMember::new(guild.id, UserId::new(2), body).reason("Asked to"))
        .await?;
    Ok(())
}
```

More examples are in
[`examples/`](https://github.com/scolor-dev/oxicord/tree/main/crates/oxicord-rest/examples)
(`whoami`, `channel_check` and `oauth2`), for example
`DISCORD_TOKEN=... cargo run -p oxicord-rest --example whoami`.

## Links

- API documentation: <https://docs.rs/oxicord-rest>
- Repository: <https://github.com/scolor-dev/oxicord>
- Overview of all crates: [the oxicord README](https://github.com/scolor-dev/oxicord/blob/main/README.md)

## Minimum supported Rust version

Rust 1.90 (edition 2024). Building needs a C compiler, because TLS uses `aws-lc-rs`.

## Disclaimer

oxicord is an unofficial library. It is not affiliated with, endorsed by, or sponsored by
Discord Inc. "Discord" is a trademark of Discord Inc.

## License

Licensed under either of
[Apache License, Version 2.0](https://github.com/scolor-dev/oxicord/blob/main/LICENSE-APACHE) or
[MIT license](https://github.com/scolor-dev/oxicord/blob/main/LICENSE-MIT) at your option.
