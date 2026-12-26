# Changelog

All notable changes to this project are documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and this
project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [0.1.0] - 2026-12-26

First release, extracted from the bot it was written for.

### Added

- `oxicord`: the facade. Starts a bot, runs the shards, delivers typed events, gives access
  to REST, and joins and leaves voice channels.
- `oxicord-model`: Discord API types for REST, the Gateway, the Voice Gateway, interactions
  and Webhook Events, checked against Discord's OpenAPI specification and documentation.
- `oxicord-gateway`: the Gateway client, with zlib-stream and zstd-stream compression,
  ETF, resume and reconnect, and sharding.
- `oxicord-rest`: the REST client, covering every OpenAPI operation and the
  documentation-only endpoints, with rate limits and OAuth2.
- `oxicord-voice`: voice connections, with transport encryption and DAVE E2EE.
- `oxicord-webhook-server`: Ed25519 verification and typed bodies for HTTP interactions and
  Webhook Events, with an optional HTTP server.
- Feature flags to trim the build: `voice` on the facade, the Gateway compressions and ETF
  passed through the facade, `aws-lc-rs` for the TLS crypto provider (turn it off to install
  another), `oauth2` on the REST client, and `server` on `oxicord-webhook-server`.

[0.1.0]: https://github.com/scolor-dev/oxicord/releases/tag/v0.1.0
