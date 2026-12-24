//! External accounts a user has connected (`GET /users/@me/connections`).
//!
//! Fields and values are from the `OpenAPI` spec and the official docs (Connection in developers/resources/user.mdx).
//! The parts shared with guild integrations (`Integration`) ([`IntegrationAccount`], [`IntegrationType`])
//! are also here.

use serde::{Deserialize, Serialize};

use crate::{GuildId, IntegrationId};

/// A connected external account. Requires the `connections` scope.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Connection {
    /// The external account's ID.
    pub id: String,
    /// The external account's username.
    pub name: Option<String>,
    /// The service.
    #[serde(rename = "type")]
    pub kind: ConnectionService,
    /// Whether it has been revoked.
    #[serde(default)]
    pub revoked: bool,
    /// Guild integrations from this account (partial).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub integrations: Vec<ConnectionIntegration>,
    /// Whether it is verified.
    pub verified: bool,
    /// Whether friend sync is enabled.
    pub friend_sync: bool,
    /// Whether activities from this service are shown in presence.
    pub show_activity: bool,
    /// Whether there is also an `OAuth2` token for the external service.
    pub two_way_link: bool,
    /// Who it is visible to.
    pub visibility: ConnectionVisibility,
}

str_enum! {
    /// A connected service.
    ///
    /// Values are from the `OpenAPI` spec and the official docs (Services) (`amazon-music` and `crunchyroll`
    /// are only in the docs; `battlenet`, `leagueoflegends`, `letterboxd`, and `riotgames` only in the `OpenAPI` spec).
    pub enum ConnectionService {
        AmazonMusic = "amazon-music",
        BattleNet = "battlenet",
        Bluesky = "bluesky",
        /// Bungie.net.
        Bungie = "bungie",
        Crunchyroll = "crunchyroll",
        /// Domain.
        Domain = "domain",
        Ebay = "ebay",
        EpicGames = "epicgames",
        Facebook = "facebook",
        GitHub = "github",
        /// Can no longer be newly connected.
        Instagram = "instagram",
        LeagueOfLegends = "leagueoflegends",
        Letterboxd = "letterboxd",
        Mastodon = "mastodon",
        PayPal = "paypal",
        /// `PlayStation` Network.
        PlayStation = "playstation",
        Reddit = "reddit",
        RiotGames = "riotgames",
        Roblox = "roblox",
        /// Can no longer be newly connected.
        Skype = "skype",
        Spotify = "spotify",
        Steam = "steam",
        TikTok = "tiktok",
        Twitch = "twitch",
        /// X (Twitter).
        Twitter = "twitter",
        Xbox = "xbox",
        YouTube = "youtube",
    }
}

int_enum! {
    /// Who a connected account is visible to.
    pub enum ConnectionVisibility: u8 {
        /// Only the user.
        None = 0,
        /// Everyone.
        Everyone = 1,
    }
}

/// A guild integration from a connected account (partial).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ConnectionIntegration {
    pub id: IntegrationId,
    #[serde(rename = "type")]
    pub kind: IntegrationType,
    /// The integration account.
    pub account: IntegrationAccount,
    /// The integrated guild.
    pub guild: ConnectionGuild,
}

/// The guild of a guild integration from a connected account (partial).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ConnectionGuild {
    pub id: GuildId,
    pub name: String,
    /// The icon image hash.
    pub icon: Option<String>,
}

/// A guild integration account (Integration Account in developers/resources/guild.mdx).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct IntegrationAccount {
    /// The external account's ID.
    pub id: String,
    /// The account name.
    pub name: Option<String>,
}

str_enum! {
    /// The type of a guild integration (Integration in developers/resources/guild.mdx).
    pub enum IntegrationType {
        /// A Discord app (bot).
        Discord = "discord",
        Twitch = "twitch",
        YouTube = "youtube",
        /// A guild subscription.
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
