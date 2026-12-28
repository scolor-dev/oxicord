# oxicord-gateway

<img src="https://raw.githubusercontent.com/scolor-dev/oxicord/main/assets/oxicord.svg" width="96" alt="oxicord">

[English](https://github.com/scolor-dev/oxicord/blob/main/crates/oxicord-gateway/README.md)

Rust のための Discord bot ライブラリ [oxicord](https://github.com/scolor-dev/oxicord) の、
Discord のメインの Gateway (WebSocket)。

bot を作るなら、たいていは窓口の [`oxicord`](https://crates.io/crates/oxicord) を使う
(シャードを動かし、イベントに型を付け、VC への参加も扱う)。Gateway の接続だけが要るときは、
`oxicord-gateway` だけを使える。

## 扱うもの

- 接続、Identify、ハートビート、Resume、再接続。close code ごとにどうするかを決める。
- Dispatch をイベントとして渡すことと、Gateway へのコマンド (Voice State Update、
  Presence Update など) を Discord の送信の制限の中で送ること。
- シャーディング (`ShardGroup`): 複数のシャードをまとめて動かし、Identify を `max_concurrency`
  に合わせて間隔を空け、イベントをまとめ、guild へのコマンドをそのシャードに送る。
- 通信の圧縮 (zlib-stream、zstd-stream) と ETF。

外から見えるのは、コマンドを送るハンドルとイベントの受け取り手だけ。再接続は中で済ませ、
接続の状態が変わったことだけをイベントで知らせる。

単体で使うときは既定の Gateway の URL (`DEFAULT_URL`) に繋ぎ、Identify の残りの回数
(session start limit) は確かめない。窓口は、起動の前に REST (`GET /gateway/bot`) で両方を確かめる。

## feature

| feature | 既定 | 説明 |
|---|---|---|
| `zlib-stream` | 入る | zlib-stream の通信の圧縮 (純 Rust。`flate2`)。 |
| `zstd-stream` | 入る | zstd-stream の通信の圧縮 (`libzstd` をビルドする)。 |
| `etf` | 入る | ペイロードを ETF にする (依存は増えない)。 |
| `aws-lc-rs` | 入る | TLS が使う rustls の暗号の実装。ほかの実装 (`ring` など) を使うときは、外して `rustls::crypto::CryptoProvider::install_default` で先に入れておく。 |

使わないものは `default-features = false` で外せる。テスト用に、本物の Discord の代わりに
localhost で動く模擬 Gateway がある (`testing` feature。既定では入らない)。

## 例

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

動かせる例は
[`examples/`](https://github.com/scolor-dev/oxicord/tree/main/crates/oxicord-gateway/examples)
にある: `DISCORD_TOKEN=... cargo run -p oxicord-gateway --example gateway`。

## リンク

- API のドキュメント: <https://docs.rs/oxicord-gateway>
- リポジトリ: <https://github.com/scolor-dev/oxicord>
- すべての crate の概要: [oxicord の README](https://github.com/scolor-dev/oxicord/blob/main/README.ja.md)

## 対応する Rust の版 (MSRV)

Rust 1.90 (edition 2024)。ビルドには C コンパイラが要る (TLS が `aws-lc-rs` を使い、
`zstd-stream` が `libzstd` をビルドするため)。

## 注意

oxicord は非公式のライブラリで、Discord Inc. とは関係がなく、Discord Inc. が認めたり支援したり
しているものではない。「Discord」は Discord Inc. の商標。

## ライセンス

[Apache License, Version 2.0](https://github.com/scolor-dev/oxicord/blob/main/LICENSE-APACHE) か
[MIT license](https://github.com/scolor-dev/oxicord/blob/main/LICENSE-MIT) のどちらかを選べる。
