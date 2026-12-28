# oxicord-voice

<img src="https://raw.githubusercontent.com/scolor-dev/oxicord/main/assets/oxicord.svg" width="96" alt="oxicord">

[日本語](https://github.com/scolor-dev/oxicord/blob/main/crates/oxicord-voice/README.ja.md)

Discord voice connections for [oxicord](https://github.com/scolor-dev/oxicord), a Discord bot
library for Rust: sending and receiving Opus audio, with DAVE end-to-end encryption.

Most bots want the [`oxicord`](https://crates.io/crates/oxicord) facade: `Discord::join`
sends the Voice State Update, waits for `VOICE_STATE_UPDATE` and `VOICE_SERVER_UPDATE`, and
connects with this crate. Use `oxicord-voice` alone when you run the main Gateway yourself
and build the `VoiceConfig` from those two events.

## What it covers

- The Voice Gateway (WebSocket, v8): Identify, heartbeats, Resume, reconnection and a
  decision for each close code.
- UDP to the voice server: IP Discovery, RTP packets, and transport encryption
  (`aead_aes256_gcm_rtpsize` and `aead_xchacha20_poly1305_rtpsize`).
- E2EE with the DAVE protocol: joining the MLS group, key rotation, and encrypting and
  decrypting audio frames (MLS and frame encryption come from the `davey` crate).
- Send pacing (one frame every 20 ms), Speaking, and silence frames before stopping.
- Received audio together with who spoke; duplicate and stale packets are dropped.

Opus is handled as is: converting to or from PCM, video, and jitter buffering are not part
of this crate.

## Feature flags

| Feature | Default | Description |
|---|---|---|
| `aws-lc-rs` | yes | The rustls crypto provider for TLS. To use another one (such as `ring`), turn it off and install that one with `rustls::crypto::CryptoProvider::install_default` first. |

For tests, the `testing` feature (off by default) adds a mock voice server that stands in for
Discord on localhost.

## Example

```rust,no_run
use oxicord_model::{ChannelId, GuildId, UserId};
use oxicord_voice::{Voice, VoiceConfig, VoiceEvent, VoiceServer};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // From the session_id of VOICE_STATE_UPDATE and the endpoint and token of VOICE_SERVER_UPDATE
    let config = VoiceConfig::new(
        GuildId::new(1),
        ChannelId::new(2),
        UserId::new(3),
        "session_id",
        VoiceServer::new("xxx.discord.media:443", "voice token"),
    );
    let Voice { handle, mut events, task } = Voice::spawn(config);

    while let Some(event) = events.recv().await {
        if let VoiceEvent::Audio(audio) = event {
            // Send the heard voice (Opus) straight back
            handle.send_opus(audio.opus).await?;
        }
    }
    task.await??;
    Ok(())
}
```

For a runnable echo bot through the facade, see the
[`voice_echo` example](https://github.com/scolor-dev/oxicord/blob/main/crates/oxicord/examples/voice_echo.rs)
of the `oxicord` crate.

## Links

- API documentation: <https://docs.rs/oxicord-voice>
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
