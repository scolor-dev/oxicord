use serde::{Deserialize, Serialize};

/// `GET /gateway/bot` の結果。Gateway への接続に使う。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GatewayBot {
    /// 接続先 (wss://...)。クエリ (v, encoding) は含まない。
    pub url: String,
    /// 推奨のシャード数。
    pub shards: u32,
    pub session_start_limit: SessionStartLimit,
}

/// Identify (新しいセッションの開始) の回数制限。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SessionStartLimit {
    /// 期間中に許される回数。
    pub total: u32,
    /// 残り回数。
    pub remaining: u32,
    /// 回数が戻るまでのミリ秒。
    pub reset_after: u64,
    /// 5 秒あたりに同時に Identify できる数。
    pub max_concurrency: u32,
}
