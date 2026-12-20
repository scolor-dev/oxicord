use serde::{Deserialize, Serialize};

/// `GET /gateway` の結果。認証なしで取れる接続先。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Gateway {
    /// 接続先 (`wss://...`)。
    pub url: String,
}

/// `GET /gateway/bot` の結果。Gateway への接続に使う。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GatewayBot {
    /// 接続先 (`wss://...`)。クエリ (v, encoding) は含まない。
    pub url: String,
    /// 推奨のシャード数。
    pub shards: u32,
    pub session_start_limit: SessionStartLimit,
}

/// Identify (新しいセッションの開始) の回数制限。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decodes_gateway_bot() {
        let bot: GatewayBot = serde_json::from_str(
            r#"{"url":"wss://gateway.discord.gg","shards":1,
                "session_start_limit":{"total":1000,"remaining":999,
                                       "reset_after":14400000,"max_concurrency":1}}"#,
        )
        .unwrap();
        assert_eq!(bot.url, "wss://gateway.discord.gg");
        assert_eq!(bot.shards, 1);
        let limit = bot.session_start_limit;
        assert_eq!(limit.total, 1000);
        assert_eq!(limit.remaining, 999);
        assert_eq!(limit.reset_after, 14_400_000);
        assert_eq!(limit.max_concurrency, 1);
    }

    #[test]
    fn rejects_gateway_bot_without_session_start_limit() {
        let result = serde_json::from_str::<GatewayBot>(r#"{"url":"wss://x","shards":1}"#);
        assert!(result.is_err());
    }
}
