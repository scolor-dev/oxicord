//! 接続まわりで受け取るもの (Hello, Ready, Rate Limited)。

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::{ApplicationFlags, ApplicationId, GuildId, Opcode, UnavailableGuild, User};

/// op 10 Hello の中身。接続した直後に届く。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Hello {
    /// ハートビートを送る間隔 (ミリ秒)。
    pub heartbeat_interval: u64,
}

/// `READY`。Identify が通ったときに届く。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Ready {
    /// API のバージョン。
    #[serde(rename = "v")]
    pub version: u8,
    /// 自分 (bot)。メールアドレスなども入る。
    pub user: User,
    /// 参加しているサーバー (シャーディングしていれば、このシャードの分だけ)。
    /// この時点では中身がなく、`GUILD_CREATE` で順に届く。
    pub guilds: Vec<UnavailableGuild>,
    /// Resume に使うセッションの ID。
    pub session_id: String,
    /// Resume するときの接続先。
    pub resume_gateway_url: String,
    /// Identify で送ったシャード ([シャードの番号, シャードの数])。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub shard: Option<[u32; 2]>,
    pub application: PartialApplication,
}

/// `READY` の `application` (アプリケーションの `id`, `flags`, `flags_new` だけ)。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PartialApplication {
    pub id: ApplicationId,
    /// 公開されているフラグ (31 ビットまで)。
    #[serde(default)]
    pub flags: ApplicationFlags,
    /// すべてのフラグを数値の文字列にしたもの。[`PartialApplication::all_flags`] で読む。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub flags_new: Option<String>,
}

impl PartialApplication {
    /// すべてのフラグ。`flags_new` があればそれを、なければ `flags` を使う。
    #[must_use]
    pub fn all_flags(&self) -> ApplicationFlags {
        self.flags_new
            .as_deref()
            .and_then(|s| s.parse().ok())
            .map_or(self.flags, ApplicationFlags::from_bits)
    }
}

/// `RATE_LIMITED`。送ったもの (op) が送信制限にかかった。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(try_from = "RawRateLimited")]
pub struct RateLimited {
    /// 制限にかかった op コード。
    pub opcode: Opcode,
    /// 次に送れるまでの秒数。
    pub retry_after: f64,
    /// 制限にかかったものの情報 (op コードで形が変わる)。
    pub meta: RateLimitMetadata,
}

/// [`RateLimited`] の `meta`。
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(untagged)]
#[non_exhaustive]
pub enum RateLimitMetadata {
    /// op 8 Request Guild Members のとき。
    RequestGuildMembers(RequestGuildMembersRateLimit),
    /// まだ知らない op コードのとき。受け取った JSON をそのまま持つ。
    Unknown(Value),
}

/// op 8 Request Guild Members が制限にかかったときの `meta`。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RequestGuildMembersRateLimit {
    pub guild_id: GuildId,
    /// 要求に付けた `nonce`。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub nonce: Option<String>,
}

/// `meta` の形を `opcode` で決めるため、いったん JSON のまま読む。
#[derive(Deserialize)]
struct RawRateLimited {
    opcode: Opcode,
    retry_after: f64,
    meta: Value,
}

impl TryFrom<RawRateLimited> for RateLimited {
    type Error = serde_json::Error;

    fn try_from(raw: RawRateLimited) -> Result<Self, Self::Error> {
        let meta = match raw.opcode {
            Opcode::RequestGuildMembers => {
                RateLimitMetadata::RequestGuildMembers(serde_json::from_value(raw.meta)?)
            }
            _ => RateLimitMetadata::Unknown(raw.meta),
        };
        Ok(Self {
            opcode: raw.opcode,
            retry_after: raw.retry_after,
            meta,
        })
    }
}
