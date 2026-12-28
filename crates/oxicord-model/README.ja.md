# oxicord-model

<img src="https://raw.githubusercontent.com/scolor-dev/oxicord/main/assets/oxicord.svg" width="96" alt="oxicord">

[English](https://github.com/scolor-dev/oxicord/blob/main/crates/oxicord-model/README.md)

Rust のための Discord bot ライブラリ [oxicord](https://github.com/scolor-dev/oxicord) の、
Discord API の型。

この crate は型だけを持ち、通信はいっさいしない。oxicord のほかの crate はこれの上に作られている。
bot を作るなら、たいていは窓口の [`oxicord`](https://crates.io/crates/oxicord) を使う
(この crate を `oxicord::model` として出している)。型だけが要るとき (自分のクライアントで
Discord と話すときなど) は、`oxicord-model` だけを使える。

## 扱うもの

- Gateway と REST で共通の型 (Snowflake の ID、`User`、`Guild`、`Channel`、`Message`、
  `Interaction`、`ApplicationCommand`、`VoiceState`、presence など) と、その (de)serialize。
- Gateway のペイロード: 送るもの (Identify など)、受け取るイベント (`DispatchEvent`)、
  opcode、close code、`Intents`。
- Voice Gateway のペイロード (DAVE のバイナリのメッセージも)、opcode、close code、暗号化の方式。
- Webhook Events のペイロード (`WebhookEvent`)。
- トークンと秘密の文字列 (`Debug` の出力では伏せ字にする)。

省略できる項目は公式の表に合わせ、「省略されうる」と「null になりうる」を分けている。
リクエストの本文では、`Nullable` で「変えない」と「消す」を分ける。
型は、Discord の OpenAPI 仕様とドキュメントにテストで突き合わせている。

feature はない。

## 例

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

## リンク

- API のドキュメント: <https://docs.rs/oxicord-model>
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
