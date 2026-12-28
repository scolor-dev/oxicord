# oxicord

<img src="https://raw.githubusercontent.com/scolor-dev/oxicord/main/assets/oxicord.svg" width="96" alt="oxicord">

[English](https://github.com/scolor-dev/oxicord/blob/main/crates/oxicord/README.md)

Rust のための、手で書いた Discord bot ライブラリ。この crate は窓口で、Gateway、REST、VC を
1 つのハンドルで扱える。まずはこれを使う。

`oxicord` は、トークンと intents から bot を起動し、シャードを動かし、型の付いたイベントを渡し、
REST と VC への参加を使えるようにする。下の crate
[`oxicord-model`](https://crates.io/crates/oxicord-model)、
[`oxicord-gateway`](https://crates.io/crates/oxicord-gateway)、
[`oxicord-rest`](https://crates.io/crates/oxicord-rest)、
[`oxicord-voice`](https://crates.io/crates/oxicord-voice) の上に作られていて、それぞれ単独でも使える。
Gateway ではなく HTTP で interaction を受け取るときは、
[`oxicord-webhook-server`](https://crates.io/crates/oxicord-webhook-server) を加える。

## 例

```toml
[dependencies]
oxicord = "0.1"
tokio = { version = "1", features = ["macros", "rt-multi-thread"] }
```

この例で使う `MESSAGE_CONTENT` は特権 Intent なので、Discord Developer Portal の Bot 設定で有効にしてください。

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

- **型**: `oxicord::model` が `oxicord-model`。REST のエンドポイントは `oxicord::endpoints` にある。
- **シャード**: `Builder::shards` に `Shards::Fixed(n)` か `Shards::Recommended` を渡す。
  Identify は `max_concurrency` に合わせて間隔を空ける。すべてのシャードのイベントが 1 つの
  `Events` に届く。
- **VC**: `Discord::join(guild_id, channel_id)` が、Opus を送受信する `Voice` を返す。
  `Discord::leave` で抜ける。参加は `VOICE_STATE_UPDATE` を待つので、`GUILD_VOICE_STATES` の
  intent が要る。音声は Opus のままで、PCM との変換は使う側で行う。
- **Gateway の通信**: `Builder::compression` (zlib-stream / zstd-stream) と
  `Builder::encoding` (JSON / ETF)。

動かせる例は
[`examples/`](https://github.com/scolor-dev/oxicord/tree/main/crates/oxicord/examples) の
`connect` と `voice_echo` (例: `DISCORD_TOKEN=... cargo run -p oxicord --example connect`)。

## feature

| feature | 既定 | 説明 |
|---|---|---|
| `voice` | 入る | ボイスチャンネルへの参加 (`Discord::join` / `leave` と音声の型)。外すと `oxicord-voice` とその依存をビルドしない。 |
| `zlib-stream` / `zstd-stream` | 入る | `Builder::compression` の通信の圧縮。 |
| `etf` | 入る | `Builder::encoding` の `Encoding::Etf`。 |
| `aws-lc-rs` | 入る | TLS が使う rustls の暗号の実装。ほかの実装 (`ring` など) を使うときは、外して `rustls::crypto::CryptoProvider::install_default` で先に入れておく。 |
| `oauth2` | 入る | `endpoints` の OAuth2 のトークン URL のエンドポイント (`CreateOauth2Token`、`RevokeOauth2Token`)。 |

どれも下の crate にそのまま渡る。使わないものは `default-features = false` で外せる
(例: `oxicord = { version = "0.1", default-features = false, features = ["aws-lc-rs"] }`)。

## リンク

- API のドキュメント: <https://docs.rs/oxicord>
- リポジトリ: <https://github.com/scolor-dev/oxicord>
- すべての crate の概要: [oxicord の README](https://github.com/scolor-dev/oxicord/blob/main/README.ja.md)

## 対応する Rust の版 (MSRV)

Rust 1.90 (edition 2024)。ビルドには C コンパイラが要る (TLS が `aws-lc-rs` を使い、
zstd-stream の圧縮が `libzstd` をビルドするため)。

## 注意

oxicord は非公式のライブラリで、Discord Inc. とは関係がなく、Discord Inc. が認めたり支援したり
しているものではない。「Discord」は Discord Inc. の商標。

## ライセンス

[Apache License, Version 2.0](https://github.com/scolor-dev/oxicord/blob/main/LICENSE-APACHE) か
[MIT license](https://github.com/scolor-dev/oxicord/blob/main/LICENSE-MIT) のどちらかを選べる。
