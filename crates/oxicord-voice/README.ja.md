# oxicord-voice

<img src="https://raw.githubusercontent.com/scolor-dev/oxicord/main/assets/oxicord.svg" width="96" alt="oxicord">

[English](https://github.com/scolor-dev/oxicord/blob/main/crates/oxicord-voice/README.md)

Rust のための Discord bot ライブラリ [oxicord](https://github.com/scolor-dev/oxicord) の、
Discord の VC の接続。Opus の音声を送受信し、DAVE の E2EE にも対応する。

bot を作るなら、たいていは窓口の [`oxicord`](https://crates.io/crates/oxicord) を使う。
`Discord::join` が Voice State Update を送り、`VOICE_STATE_UPDATE` と `VOICE_SERVER_UPDATE`
を待って、この crate で繋ぐ。メインの Gateway を自分で動かし、その 2 つのイベントから
`VoiceConfig` を作るときは、`oxicord-voice` だけを使える。

## 扱うもの

- Voice Gateway (WebSocket, v8): Identify、ハートビート、Resume、再接続。close code ごとに
  どうするかを決める。
- 音声サーバーとの UDP: IP Discovery、RTP のパケット、通信の暗号化
  (`aead_aes256_gcm_rtpsize` と `aead_xchacha20_poly1305_rtpsize`)。
- DAVE の E2EE: MLS のグループへの参加、鍵の切り替え、音声のフレームの暗号化と復号
  (MLS とフレームの暗号化そのものは `davey` crate に任せる)。
- 送る間隔 (20 ms ごとに 1 フレーム)、Speaking、止める前の無音のフレーム。
- 受け取った音声を、誰が話したかと一緒に渡す。重複したパケットと古いパケットは捨てる。

Opus はそのまま扱う。PCM との変換、映像、ジッターバッファはこの crate では扱わない。

## feature

| feature | 既定 | 説明 |
|---|---|---|
| `aws-lc-rs` | 入る | TLS が使う rustls の暗号の実装。ほかの実装 (`ring` など) を使うときは、外して `rustls::crypto::CryptoProvider::install_default` で先に入れておく。 |

テスト用に、本物の Discord の代わりに localhost で動く模擬の音声サーバーがある
(`testing` feature。既定では入らない)。

## 例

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

窓口を通して動かせるエコーの bot は、`oxicord` crate の
[`voice_echo` の例](https://github.com/scolor-dev/oxicord/blob/main/crates/oxicord/examples/voice_echo.rs)
を参照。

## リンク

- API のドキュメント: <https://docs.rs/oxicord-voice>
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
