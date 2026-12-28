# oxicord-webhook-server

<img src="https://raw.githubusercontent.com/scolor-dev/oxicord/main/assets/oxicord.svg" width="96" alt="oxicord">

[English](https://github.com/scolor-dev/oxicord/blob/main/crates/oxicord-webhook-server/README.md)

Rust のための Discord bot ライブラリ [oxicord](https://github.com/scolor-dev/oxicord) の、
Discord から HTTP で届くものの受け口: interaction (Interactions Endpoint URL) と Webhook Events。

この crate は窓口の [`oxicord`](https://crates.io/crates/oxicord) には入っていない
(窓口は interaction を Gateway で受け取る)。HTTP で受け取るときは、`oxicord-webhook-server`
を直接依存に加える。単独でも、窓口と並べても使える。

## 扱うもの

- 署名の確かめ (`X-Signature-Ed25519` / `X-Signature-Timestamp`、Ed25519)。
- 確かめた本文に型を付ける: interaction (`InteractionRequest`) と Webhook Events
  (`WebhookRequest`)。`PING` も見分ける。
- 返す HTTP のレスポンス (`Response`: status、`Content-Type`、本文) を作る。
- `server` feature で、小さな HTTP サーバー (`WebhookServer`)。tokio のタスクとして動き、
  届いたものをチャンネルでアプリに渡し、Discord の 3 秒の制限を守る。

署名の確かめと型付けは、2 つのヘッダーの値と本文のバイト列だけで動くので、axum など
ほかのサーバーに組みこめる。TLS は扱わないので、前にトンネルかリバースプロキシを置く。
followup やファイルは、`oxicord-rest` で REST から送る。

## feature

| feature | 既定 | 説明 |
|---|---|---|
| `server` | 入る | HTTP サーバー (hyper、hyper-util、tokio)。`default-features = false` で外すと、署名の確かめ、型付け、`Response` だけが残る。 |

## 例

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

動かせる例は
[`examples/`](https://github.com/scolor-dev/oxicord/tree/main/crates/oxicord-webhook-server/examples)
にある: `DISCORD_PUBLIC_KEY=... WEBHOOK_SERVER_ADDR=127.0.0.1:8080 cargo run -p oxicord-webhook-server --example webhook_server`。

## リンク

- API のドキュメント: <https://docs.rs/oxicord-webhook-server>
- リポジトリ: <https://github.com/scolor-dev/oxicord>
- すべての crate の概要: [oxicord の README](https://github.com/scolor-dev/oxicord/blob/main/README.ja.md)

## 対応する Rust の版 (MSRV)

Rust 1.90 (edition 2024)。

## 注意

oxicord は非公式のライブラリで、Discord Inc. とは関係がなく、Discord Inc. が認めたり支援したり
しているものではない。「Discord」は Discord Inc. の商標。

## ライセンス

[Apache License, Version 2.0](https://github.com/scolor-dev/oxicord/blob/main/LICENSE-APACHE) か
[MIT license](https://github.com/scolor-dev/oxicord/blob/main/LICENSE-MIT) のどちらかを選べる。
