# Discord の公式仕様

discord-model の型が、Discord が公式に提供している型を取りこぼしていないかを
確かめるための「正解の一覧」。手で書き換えない。

| ファイル | 取得元 | 版 |
|---|---|---|
| `discord-openapi.json` | <https://github.com/discord/discord-api-spec> の `specs/openapi.json` | commit `1d9e9cc2ed93` (2026-12-17) |
| `discord-docs/gateway-events.mdx` | <https://github.com/discord/discord-api-docs> の `developers/events/gateway-events.mdx` | commit `f97af6638fef` (2026-12-18) |
| `discord-docs/gateway.mdx` | <https://github.com/discord/discord-api-docs> の `developers/events/gateway.mdx` | commit `f97af6638fef` (2026-12-18) |
| `discord-docs/opcodes-and-status-codes.mdx` | <https://github.com/discord/discord-api-docs> の `developers/topics/opcodes-and-status-codes.mdx` | commit `f97af6638fef` (2026-12-18) |
| `discord-docs/voice-connections.mdx` | <https://github.com/discord/discord-api-docs> の `developers/topics/voice-connections.mdx` | commit `f97af6638fef` (2026-12-18) |
| `discord-docs/webhook-events.mdx` | <https://github.com/discord/discord-api-docs> の `developers/events/webhook-events.mdx` | commit `f97af6638fef` (2026-12-18) |
| `dave-protocol/protocol.md` | <https://github.com/discord/dave-protocol> の `protocol.md` (DAVE の whitepaper、プロトコル 1.1.4) | commit `1b2b706ad4a5` (2025-08-14) |
| `discord-docs/` のそのほかの `*.mdx` (`guild.mdx` など 26 個) | <https://github.com/discord/discord-api-docs> の `developers/resources/*.mdx`、`developers/interactions/application-commands.mdx`、`developers/interactions/receiving-and-responding.mdx`、`developers/topics/oauth2.mdx` | commit `f97af6638fef` (2026-12-18) |

仕様 (`OpenAPI`) には Gateway の型がないので、Gateway の型は公式ドキュメントの表と突き合わせる。
Webhook Events (HTTP で届くイベント) の型も同じで、webhook-events.mdx の表と `json` の例をすべて突き合わせる。
Voice Gateway の型も同じで、voice-connections.mdx と opcodes-and-status-codes.mdx の Voice の表に加え、
voice-connections.mdx と DAVE の whitepaper の `json` の例をすべて突き合わせる
(DAVE の op コードの正確な形は whitepaper にしか書かれていない)。

DAVE の whitepaper のライセンスは CC BY-NC-SA 4.0 (営利目的の利用は不可・改変したものは同じライセンス)。
ここには手を加えずに置いている。

仕様はどのエンドポイントが監査ログの理由 (`X-Audit-Log-Reason` ヘッダ) に対応するかを
書いていないので、discord-rest のテスト (`crates/discord-rest/tests/endpoints`) は、
エンドポイントの節 (`<Route>` のあるもの) の「This endpoint supports the
`X-Audit-Log-Reason` header.」で決める。

## 更新するとき

1. 新しい `specs/openapi.json` で置き換え、上の版を書き換える。
2. `cargo test -p discord-model --test coverage` を実行し、増えた・変わった型を直す。
3. `cargo test -p discord-rest --test endpoints` を実行し、増えた・変わったエンドポイントを直す
   (増えたものは「どこにも入っていない」と出るので、`tests/endpoints/pending/<分野>.txt` に書く)。

公式ドキュメント (`discord-docs/`) も同じ。

1. discord-api-docs の同じ commit のファイルで置き換え、上の版を書き換える
   (`https://raw.githubusercontent.com/discord/discord-api-docs/<commit>/<パス>`)。
2. `cargo test -p discord-model --test coverage` を実行する。増えた表・イベントは
   「どこにも入っていない」と出るので、`tests/coverage/domains/gateway.rs` に登録する
   (作業中は `tests/coverage/pending/docs/gateway.txt` に `table: 名前` / `event: 名前` で書く)。
   変わった項目は「not read」などと出るので、型を直す。
   Voice のもの (voice-connections.mdx の表と例、opcodes-and-status-codes.mdx の Voice の表) は
   `tests/coverage/domains/voice.rs` に登録する (作業中は `tests/coverage/pending/docs/voice.txt` に
   `table: 名前` / `example: 見出し` で書く)。
   Webhook Events のもの (webhook-events.mdx の表と例) は `tests/coverage/domains/webhook.rs` に
   登録する (名前の前に `Webhook Events: ` が付く。作業中は `tests/coverage/pending/docs/webhook.txt` に書く)。
3. DAVE の whitepaper も、同じく commit を決めて
   `https://raw.githubusercontent.com/discord/dave-protocol/<commit>/protocol.md` で置き換え、上の版を書き換えて
   `cargo test -p discord-model --test coverage` を実行する (例と op コードの節を確かめる)。
4. `cargo test -p discord-rest --test endpoints` を実行する。監査ログの理由に対応する
   エンドポイントが変わったら、そのエンドポイントを直す。
