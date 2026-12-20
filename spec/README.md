# Discord の公式仕様

discord-model の型が、Discord が公式に提供している型を取りこぼしていないかを
確かめるための「正解の一覧」。手で書き換えない。

| ファイル | 取得元 | 版 |
|---|---|---|
| `discord-openapi.json` | <https://github.com/discord/discord-api-spec> の `specs/openapi.json` | commit `1d9e9cc2ed93` (2026-12-17) |

## 更新するとき

1. 新しい `specs/openapi.json` で置き換え、上の版を書き換える。
2. `cargo test -p discord-model --test coverage` を実行し、増えた・変わった型を直す。
