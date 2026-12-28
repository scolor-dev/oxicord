# oxicord-rest

<img src="https://raw.githubusercontent.com/scolor-dev/oxicord/main/assets/oxicord.svg" width="96" alt="oxicord">

[English](https://github.com/scolor-dev/oxicord/blob/main/crates/oxicord-rest/README.md)

Rust のための Discord bot ライブラリ [oxicord](https://github.com/scolor-dev/oxicord) の、
Discord の REST API (HTTP) と OAuth2。

bot を作るなら、たいていは窓口の [`oxicord`](https://crates.io/crates/oxicord) を使う
(`Discord::rest` でこのクライアントを使え、エンドポイントを `oxicord::endpoints` として出している)。
REST だけを呼ぶツールや、OAuth2 だけを使うアプリでは、`oxicord-rest` だけを使える。

## 扱うもの

- 認証付きのリクエスト (bot のトークン、ユーザーのアクセストークン、URL の中のトークン、
  OAuth2 の client ID と secret) と型の付いたレスポンス。クエリ、監査ログの理由、ファイルの
  アップロード、フォームの本文、JSON でないレスポンスも扱う。
- Discord の OpenAPI 仕様にあるすべての操作と、ドキュメントにだけあるエンドポイント。
  それぞれが `endpoints` の型になっている。
- bucket ごととグローバルのレート制限。429 が返ったら待って送り直す。
- OAuth2 の流れ (`oauth2`): PKCE 付きの認可の URL、リダイレクトの確かめ、code の交換、
  リフレッシュ、client credentials、無効化。
- トークン、client secret、認可の code は、ログ、エラー、`Debug` に出さない。

## feature

| feature | 既定 | 説明 |
|---|---|---|
| `aws-lc-rs` | 入る | TLS が使う rustls の暗号の実装。ほかの実装 (`ring` など) を使うときは、外して `rustls::crypto::CryptoProvider::install_default` で先に入れておく。 |
| `oauth2` | 入る | OAuth2 の流れ。`oauth2` モジュールと、トークン URL のエンドポイント (`CreateOauth2Token`、`RevokeOauth2Token`)。bot のトークンだけを使う bot なら外せる。 |

## 例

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

ほかの例は
[`examples/`](https://github.com/scolor-dev/oxicord/tree/main/crates/oxicord-rest/examples)
にある (`whoami`、`channel_check`、`oauth2`。例: `DISCORD_TOKEN=... cargo run -p oxicord-rest --example whoami`)。

## リンク

- API のドキュメント: <https://docs.rs/oxicord-rest>
- リポジトリ: <https://github.com/scolor-dev/oxicord>
- すべての crate の概要: [oxicord の README](https://github.com/scolor-dev/oxicord/blob/main/README.ja.md)

## 対応する Rust の版 (MSRV)

Rust 1.90 (edition 2024)。TLS が `aws-lc-rs` を使うので、ビルドには C コンパイラが要る。

## 注意

oxicord は非公式のライブラリで、Discord Inc. とは関係がなく、Discord Inc. が認めたり支援したり
しているものではない。「Discord」は Discord Inc. の商標。

## ライセンス

[Apache License, Version 2.0](https://github.com/scolor-dev/oxicord/blob/main/LICENSE-APACHE) か
[MIT license](https://github.com/scolor-dev/oxicord/blob/main/LICENSE-MIT) のどちらかを選べる。
