use serde::{Deserialize, Serialize};

use crate::{ApplicationId, GuildId, User};

/// Gateway の READY。接続して Identify が通ったときに届く。
///
/// Resume に使う `session_id` などは discord-gateway が自分で取り出して持つので、
/// ここには bot が使う値だけを置く。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Ready {
    /// Gateway のバージョン (10)。
    #[serde(rename = "v")]
    pub version: u8,
    /// 自分 (bot)。
    pub user: User,
    /// 参加しているサーバー。この時点では中身がなく、`GUILD_CREATE` で順に届く。
    pub guilds: Vec<UnavailableGuild>,
    pub application: PartialApplication,
}

/// 中身がまだ届いていない (または障害で使えない) サーバー。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct UnavailableGuild {
    pub id: GuildId,
    #[serde(default)]
    pub unavailable: bool,
}

/// READY に入っているアプリケーションの情報。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PartialApplication {
    pub id: ApplicationId,
    #[serde(default)]
    pub flags: u64,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decodes_ready() {
        let ready: Ready = serde_json::from_str(
            r#"{"v":10,"user":{"id":"1","username":"rikka","global_name":null,"bot":true},
                "guilds":[{"id":"2","unavailable":true}],
                "session_id":"s","resume_gateway_url":"wss://x","shard":[0,1],
                "application":{"id":"3","flags":0}}"#,
        )
        .unwrap();
        assert_eq!(ready.user.id.get(), 1);
        assert!(ready.user.bot);
        assert_eq!(ready.guilds[0].id, GuildId::new(2));
        assert_eq!(ready.application.id, ApplicationId::new(3));
    }
}
