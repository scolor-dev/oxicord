# Discord's official specifications

These files are the "answer key" that the oxicord tests compare the types and endpoints
against, so that nothing Discord publishes is missed. They are vendored **unmodified**;
do not edit them by hand.

None of these files is part of a crate package: `spec/` lies outside every crate directory,
so it is never published to crates.io. They are used only by the tests in this repository.

## Sources and licenses

| File | Source | Version | License |
|---|---|---|---|
| `discord-openapi.json` | [discord/discord-api-spec](https://github.com/discord/discord-api-spec), `specs/openapi.json` | commit `1d9e9cc2ed93` (2026-12-17) | MIT, see [`LICENSE-discord-api-spec`](LICENSE-discord-api-spec) |
| `discord-docs/gateway-events.mdx` | [discord/discord-api-docs](https://github.com/discord/discord-api-docs), `developers/events/gateway-events.mdx` | commit `f97af6638fef` (2026-12-18) | CC BY-SA 4.0, see [`discord-docs/LICENSE.md`](discord-docs/LICENSE.md) |
| `discord-docs/gateway.mdx` | discord/discord-api-docs, `developers/events/gateway.mdx` | commit `f97af6638fef` (2026-12-18) | CC BY-SA 4.0 |
| `discord-docs/opcodes-and-status-codes.mdx` | discord/discord-api-docs, `developers/topics/opcodes-and-status-codes.mdx` | commit `f97af6638fef` (2026-12-18) | CC BY-SA 4.0 |
| `discord-docs/voice-connections.mdx` | discord/discord-api-docs, `developers/topics/voice-connections.mdx` | commit `f97af6638fef` (2026-12-18) | CC BY-SA 4.0 |
| `discord-docs/webhook-events.mdx` | discord/discord-api-docs, `developers/events/webhook-events.mdx` | commit `f97af6638fef` (2026-12-18) | CC BY-SA 4.0 |
| the other `discord-docs/*.mdx` (26 files, such as `guild.mdx`) | discord/discord-api-docs, `developers/resources/*.mdx`, `developers/interactions/application-commands.mdx`, `developers/interactions/receiving-and-responding.mdx`, `developers/topics/oauth2.mdx` | commit `f97af6638fef` (2026-12-18) | CC BY-SA 4.0 |
| `dave-protocol/protocol.md` | [discord/dave-protocol](https://github.com/discord/dave-protocol), `protocol.md` (the DAVE whitepaper, protocol 1.1.4) | commit `1b2b706ad4a5` (2025-08-14) | CC BY-NC-SA 4.0, see [`dave-protocol/LICENSE.md`](dave-protocol/LICENSE.md) |

### Attribution

- `discord-openapi.json`: Copyright 2023 Discord, from discord/discord-api-spec, under the
  MIT License.
- `discord-docs/*.mdx`: the Discord API documentation by Discord, from
  discord/discord-api-docs, under the
  [Creative Commons Attribution-ShareAlike 4.0 International License](https://creativecommons.org/licenses/by-sa/4.0/).
  The files are copied without changes.
- `dave-protocol/protocol.md`: the DAVE protocol whitepaper by Discord, from
  discord/dave-protocol, under the
  [Creative Commons Attribution-NonCommercial-ShareAlike 4.0 International License](https://creativecommons.org/licenses/by-nc-sa/4.0/).
  The file is copied without changes.

These licenses cover only the files named above. They do not apply to the oxicord code,
which is licensed under MIT OR Apache-2.0 (see the repository root). In particular, the
non-commercial term of the DAVE whitepaper applies to that document alone: the code
implements the protocol it describes but does not include its text, and the tests only
read the file at test time.

## What the tests check

The OpenAPI specification has no Gateway types, so the Gateway types are checked against
the tables in the official documentation. The same goes for Webhook Events (events sent
over HTTP): every table and every `json` example in `webhook-events.mdx` is checked. The
Voice Gateway types are checked against the Voice tables in `voice-connections.mdx` and
`opcodes-and-status-codes.mdx`, and against every `json` example in `voice-connections.mdx`
and the DAVE whitepaper (the exact shape of the DAVE opcodes is written only in the
whitepaper).

The OpenAPI specification does not say which endpoints accept an audit log reason (the
`X-Audit-Log-Reason` header), so the oxicord-rest tests (`crates/oxicord-rest/tests/endpoints`)
decide it from the endpoint sections of the documentation (those with a `<Route>`) that say
"This endpoint supports the `X-Audit-Log-Reason` header."

## Updating

The OpenAPI specification:

1. Replace the file with a newer `specs/openapi.json` and update the version above.
2. Run `cargo test -p oxicord-model --test coverage` and fix the types that were added or
   changed.
3. Run `cargo test -p oxicord-rest --test endpoints` and fix the endpoints that were added or
   changed (new ones are reported as not listed anywhere; list them in
   `tests/endpoints/pending/<domain>.txt` while working on them).

The official documentation (`discord-docs/`):

1. Replace the files with the ones from a single discord-api-docs commit and update the
   version above
   (`https://raw.githubusercontent.com/discord/discord-api-docs/<commit>/<path>`).
2. Run `cargo test -p oxicord-model --test coverage`. New tables and events are reported as
   not listed anywhere; register them in `tests/coverage/domains/gateway.rs` (while working
   on them, list them in `tests/coverage/pending/docs/gateway.txt` as `table: <name>` /
   `event: <name>`). Changed fields are reported as "not read" and the like; fix the types.
   Voice items (the tables and examples in `voice-connections.mdx` and the Voice tables in
   `opcodes-and-status-codes.mdx`) go in `tests/coverage/domains/voice.rs` (while working on
   them, in `tests/coverage/pending/docs/voice.txt` as `table: <name>` /
   `example: <heading>`). Webhook Events items (the tables and examples in
   `webhook-events.mdx`) go in `tests/coverage/domains/webhook.rs` (their names start with
   `Webhook Events: `; while working on them, list them in
   `tests/coverage/pending/docs/webhook.txt`).
3. For the DAVE whitepaper, likewise pick a commit, replace the file with
   `https://raw.githubusercontent.com/discord/dave-protocol/<commit>/protocol.md`, update
   the version above, and run `cargo test -p oxicord-model --test coverage` (it checks the
   examples and the opcode sections).
4. Run `cargo test -p oxicord-rest --test endpoints`. If the endpoints that accept an audit
   log reason changed, fix those endpoints.
