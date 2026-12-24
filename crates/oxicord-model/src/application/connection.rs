//! ユーザーが連携している外部のアカウント (`GET /users/@me/connections`)。
//!
//! 項目と値は公式の仕様と公式ドキュメント (developers/resources/user.mdx の Connection) から。
//! サーバーの連携 (`Integration`) と共通の部品 ([`IntegrationAccount`], [`IntegrationType`]) も
//! ここに置く。

use serde::{Deserialize, Serialize};

use crate::{GuildId, IntegrationId};

/// 連携している外部のアカウント。`connections` のスコープが要る。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Connection {
    /// 外部のアカウントの ID。
    pub id: String,
    /// 外部のアカウントのユーザー名。
    pub name: Option<String>,
    /// サービス。
    #[serde(rename = "type")]
    pub kind: ConnectionService,
    /// 取り消されたか。
    #[serde(default)]
    pub revoked: bool,
    /// このアカウントによるサーバーの連携 (一部の項目だけ)。
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub integrations: Vec<ConnectionIntegration>,
    /// 確認済みか。
    pub verified: bool,
    /// フレンドの同期が有効か。
    pub friend_sync: bool,
    /// このサービスのアクティビティをプレゼンスに出すか。
    pub show_activity: bool,
    /// 外部のサービスの `OAuth2` トークンもあるか。
    pub two_way_link: bool,
    /// 誰に見せるか。
    pub visibility: ConnectionVisibility,
}

str_enum! {
    /// 連携先のサービス。
    ///
    /// 値は公式の仕様と公式ドキュメント (Services) から (`amazon-music`, `crunchyroll` は
    /// ドキュメントだけ、`battlenet`, `leagueoflegends`, `letterboxd`, `riotgames` は仕様だけにある)。
    pub enum ConnectionService {
        AmazonMusic = "amazon-music",
        BattleNet = "battlenet",
        Bluesky = "bluesky",
        /// Bungie.net。
        Bungie = "bungie",
        Crunchyroll = "crunchyroll",
        /// ドメイン。
        Domain = "domain",
        Ebay = "ebay",
        EpicGames = "epicgames",
        Facebook = "facebook",
        GitHub = "github",
        /// もう新しくは連携できない。
        Instagram = "instagram",
        LeagueOfLegends = "leagueoflegends",
        Letterboxd = "letterboxd",
        Mastodon = "mastodon",
        PayPal = "paypal",
        /// `PlayStation` Network。
        PlayStation = "playstation",
        Reddit = "reddit",
        RiotGames = "riotgames",
        Roblox = "roblox",
        /// もう新しくは連携できない。
        Skype = "skype",
        Spotify = "spotify",
        Steam = "steam",
        TikTok = "tiktok",
        Twitch = "twitch",
        /// X (Twitter)。
        Twitter = "twitter",
        Xbox = "xbox",
        YouTube = "youtube",
    }
}

int_enum! {
    /// 連携しているアカウントを誰に見せるか。
    pub enum ConnectionVisibility: u8 {
        /// 本人だけ。
        None = 0,
        /// 誰にでも。
        Everyone = 1,
    }
}

/// 連携しているアカウントによるサーバーの連携 (一部の項目だけ)。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ConnectionIntegration {
    pub id: IntegrationId,
    #[serde(rename = "type")]
    pub kind: IntegrationType,
    /// 連携のアカウント。
    pub account: IntegrationAccount,
    /// 連携しているサーバー。
    pub guild: ConnectionGuild,
}

/// 連携しているアカウントによるサーバーの連携の、サーバー (一部の項目だけ)。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ConnectionGuild {
    pub id: GuildId,
    pub name: String,
    /// アイコンの画像のハッシュ。
    pub icon: Option<String>,
}

/// サーバーの連携のアカウント (developers/resources/guild.mdx の Integration Account)。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct IntegrationAccount {
    /// 外部のアカウントの ID。
    pub id: String,
    /// アカウントの名前。
    pub name: Option<String>,
}

str_enum! {
    /// サーバーの連携の種類 (developers/resources/guild.mdx の Integration)。
    pub enum IntegrationType {
        /// Discord のアプリ (bot)。
        Discord = "discord",
        Twitch = "twitch",
        YouTube = "youtube",
        /// サーバーのサブスクリプション。
        GuildSubscription = "guild_subscription",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decodes_connection() {
        let connections: Vec<Connection> = serde_json::from_str(
            r#"[
              {
                "id": "12345",
                "name": "someone",
                "type": "github",
                "friend_sync": false,
                "integrations": [],
                "show_activity": true,
                "two_way_link": false,
                "verified": true,
                "visibility": 1
              },
              {
                "id": "UC000",
                "name": "channel",
                "type": "youtube",
                "revoked": true,
                "integrations": [
                  {
                    "id": "33590653072239123",
                    "type": "youtube",
                    "account": {"id": "UC000", "name": "channel"},
                    "guild": {"id": "290926798626357999", "name": "server", "icon": null}
                  }
                ],
                "friend_sync": false,
                "show_activity": false,
                "two_way_link": false,
                "verified": true,
                "visibility": 0
              }
            ]"#,
        )
        .unwrap();
        assert_eq!(connections[0].kind, ConnectionService::GitHub);
        assert!(!connections[0].revoked);
        assert_eq!(connections[0].visibility, ConnectionVisibility::Everyone);
        let yt = &connections[1];
        assert!(yt.revoked);
        assert_eq!(yt.integrations[0].kind, IntegrationType::YouTube);
        assert_eq!(yt.integrations[0].account.name.as_deref(), Some("channel"));
        assert_eq!(
            yt.integrations[0].guild.id,
            GuildId::new(290_926_798_626_357_999)
        );
    }
}
