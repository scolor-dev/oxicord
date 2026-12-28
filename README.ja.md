# oxicord

<img src="https://raw.githubusercontent.com/scolor-dev/oxicord/main/assets/oxicord.svg" width="96" alt="oxicord">

[English](https://github.com/scolor-dev/oxicord/blob/main/README.md)

Rust のための、手で書いた Discord bot ライブラリ。

- **Gateway**: 通信の圧縮 (zlib-stream と zstd-stream)、JSON と ETF、Resume と再接続の自動化、
  シャーディング (数の指定か Discord の推奨の数。Identify は `max_concurrency` に合わせて間隔を空ける)。
- **REST**: Discord の OpenAPI 仕様にあるすべての操作と、ドキュメントにだけあるエンドポイント。
  bucket ごととグローバルのレート制限を守る。
- **Voice**: Voice Gateway、UDP の RTP、通信の暗号化 (transport encryption)、DAVE の E2EE。
- **OAuth2**: PKCE 付きの認可の URL、code の交換、リフレッシュ、client credentials、無効化。
- **HTTP の interaction と Webhook Events**: Ed25519 の署名の確かめ、型の付いた本文、
  小さな HTTP サーバー (使うかどうかは選べる)。

型は、Discord の公式の OpenAPI 仕様とドキュメントにテストで突き合わせている
([`spec/`](https://github.com/scolor-dev/oxicord/blob/main/spec/README.md) を参照)。

## crate

| crate | 役目 |
|---|---|
| [`oxicord`](https://github.com/scolor-dev/oxicord/tree/main/crates/oxicord) | 窓口。トークンと intents から bot を起動し、シャードを動かし、型の付いたイベントを渡し、REST と VC への参加を使えるようにする。まずはこれを使う。 |
| [`oxicord-model`](https://github.com/scolor-dev/oxicord/tree/main/crates/oxicord-model) | Discord API の型だけ: REST、Gateway、Voice Gateway、interaction、Webhook Events。 |
| [`oxicord-gateway`](https://github.com/scolor-dev/oxicord/tree/main/crates/oxicord-gateway) | メインの Gateway (WebSocket): 接続、ハートビート、Resume、圧縮、ETF、シャーディング。 |
| [`oxicord-rest`](https://github.com/scolor-dev/oxicord/tree/main/crates/oxicord-rest) | REST API (HTTP) と OAuth2。 |
| [`oxicord-voice`](https://github.com/scolor-dev/oxicord/tree/main/crates/oxicord-voice) | VC の接続: Opus の音声の送受信と DAVE の E2EE。 |
| [`oxicord-webhook-server`](https://github.com/scolor-dev/oxicord/tree/main/crates/oxicord-webhook-server) | Discord から HTTP で届くものの受け口: interaction (Interactions Endpoint URL) と Webhook Events。 |

`oxicord` は `oxicord-model` を `oxicord::model` として、REST のエンドポイントを
`oxicord::endpoints` として出している。`oxicord-webhook-server` は窓口に入っていないので、
Gateway ではなく HTTP で interaction を受け取るときは、直接依存に加える。

## feature

| crate | feature | 既定 | 説明 |
|---|---|---|---|
| `oxicord` | `voice` | 入る | ボイスチャンネルへの参加 (`Discord::join` / `leave` と `oxicord-voice` の型)。外すと `oxicord-voice` とその依存 (DAVE、MLS) をビルドしない。 |
| `oxicord`、`oxicord-gateway` | `zlib-stream` | 入る | zlib-stream の通信の圧縮 (純 Rust。`flate2`)。 |
| `oxicord`、`oxicord-gateway` | `zstd-stream` | 入る | zstd-stream の通信の圧縮 (`libzstd` をビルドする)。 |
| `oxicord`、`oxicord-gateway` | `etf` | 入る | Gateway のペイロードを ETF にする (依存は増えない)。 |
| `oxicord`、`oxicord-gateway`、`oxicord-rest`、`oxicord-voice` | `aws-lc-rs` | 入る | TLS が使う rustls の暗号の実装。 |
| `oxicord`、`oxicord-rest` | `oauth2` | 入る | `OAuth2` の流れ。`oxicord_rest::oauth2` モジュールと、トークン URL のエンドポイント (`CreateOauth2Token`、`RevokeOauth2Token`)。 |
| `oxicord-webhook-server` | `server` | 入る | 小さな HTTP サーバー (hyper) を tokio のタスクとして動かす。外すと、署名の確かめと型付けを axum などほかのサーバーに組みこめる。 |

`oxicord` の feature は下の crate にそのまま渡る。ビルドを軽くしたいときは、既定を外して使うものだけを選ぶ。
たとえば、ボイスも圧縮も ETF も使わない bot なら
`oxicord = { version = "0.1", default-features = false, features = ["aws-lc-rs"] }`。
TLS の暗号の実装は rustls のプロセス全体の既定なので、プロセスで一つになる。各 crate は、初めて TLS を
使うときに、まだ入っていなければ自分の実装を入れる。先に入れたものが使われ、アプリが前もって入れた実装はそのまま残る。
ほかの実装 (`ring` など) を使うときは、`aws-lc-rs` を外し、bot の起動や `Rest` を作る前に
`rustls::crypto::CryptoProvider::install_default` でその実装を入れておく (入れないと起動がエラーになる)。

テスト用に、`oxicord-gateway` と `oxicord-voice` には、本物の Discord の代わりに localhost で動く
模擬サーバーがある (`testing` feature。既定では入らない)。

ビルドには C コンパイラが要る (TLS が `aws-lc-rs` を使い、`zstd-stream` が `libzstd` をビルドするため)。

## 例

英語の [README](https://github.com/scolor-dev/oxicord/blob/main/README.md#example) と同じ。`Cargo.toml` には `oxicord = "0.1"` と、
`tokio` (`macros` と `rt-multi-thread`) を加える。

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

ほかの例は各 crate の `examples/` にある (例: `DISCORD_TOKEN=... cargo run -p oxicord --example connect`)。

## 状態

版は 0.1。上に挙げた範囲はすべて扱うが、1.0 までは minor の版の間で API が変わることがある。

## 対応する Rust の版 (MSRV)

Rust 1.90 (edition 2024)。1.0 までは、これを上げることを破壊的な変更とはみなさない。

## 注意

oxicord は非公式のライブラリで、Discord Inc. とは関係がなく、Discord Inc. が認めたり支援したり
しているものではない。「Discord」は Discord Inc. の商標。

## ライセンス

次のどちらかを選べる。

- Apache License, Version 2.0 ([LICENSE-APACHE](https://github.com/scolor-dev/oxicord/blob/main/LICENSE-APACHE))
- MIT license ([LICENSE-MIT](https://github.com/scolor-dev/oxicord/blob/main/LICENSE-MIT))

明示しない限り、この作品に含めるために意図して提出された貢献は、Apache-2.0 のライセンスの
定義に従い、追加の条件なしに上の 2 つのライセンスで提供されるものとする。

[`spec/`](https://github.com/scolor-dev/oxicord/blob/main/spec/README.md) のファイルは、テストのために手を加えずに置いている Discord の仕様と
ドキュメントで、それぞれのライセンス (MIT、CC BY-SA 4.0、CC BY-NC-SA 4.0) に従う。
どの crate のパッケージにも入らない。詳しくは [`spec/README.md`](https://github.com/scolor-dev/oxicord/blob/main/spec/README.md) を参照。
