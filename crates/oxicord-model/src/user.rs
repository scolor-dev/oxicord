//! Users.

use serde::{Deserialize, Serialize};

use crate::{GuildId, Locale, Nullable, SkuId, UserId};

/// A Discord user.
///
/// The bot's own information from `GET /users/@me` (`mfa_enabled`, `locale`, `email`, and so on) is also read with this type.
/// Those are `None` for users other than the bot itself.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct User {
    pub id: UserId,
    pub username: String,
    /// The legacy tag (the digits of `#0001`). `"0"` for migrated users.
    #[serde(default)]
    pub discriminator: String,
    /// The display name. `None` if not set.
    pub global_name: Option<String>,
    /// The hash of the avatar image.
    pub avatar: Option<String>,
    /// Whether this is a bot. May be omitted entirely for human users.
    #[serde(default)]
    pub bot: bool,
    /// Whether this is an official Discord system user.
    #[serde(default)]
    pub system: bool,
    /// Whether two-factor authentication is enabled (only for the bot's own information).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mfa_enabled: Option<bool>,
    /// The hash of the banner image.
    pub banner: Option<String>,
    /// The banner color (0xRRGGBB).
    pub accent_color: Option<u32>,
    /// The chosen language (only for the bot's own information).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub locale: Option<Locale>,
    /// Whether the email address is verified (only with the `email` scope).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub verified: Option<bool>,
    /// The email address (only with the `email` scope).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub email: Option<String>,
    /// Account flags.
    #[serde(default)]
    pub flags: UserFlags,
    /// The Nitro type (only for the bot's own information).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub premium_type: Option<PremiumType>,
    /// Public flags (badges).
    #[serde(default)]
    pub public_flags: UserFlags,
    /// The avatar decoration.
    pub avatar_decoration_data: Option<AvatarDecorationData>,
    /// Collectibles (nameplates and so on).
    pub collectibles: Option<Collectibles>,
    /// The server shown on the profile (server tag).
    pub primary_guild: Option<PrimaryGuild>,
}

impl User {
    /// The name to display. The username if there is no display name.
    #[must_use]
    pub fn display_name(&self) -> &str {
        self.global_name.as_deref().unwrap_or(&self.username)
    }
}

flags! {
    /// User flags.
    ///
    /// Bits from the official docs (User Flags in developers/resources/user.mdx).
    pub struct UserFlags: u64 {
        /// A Discord employee.
        const STAFF = 1 << 0;
        /// An owner of a partnered server.
        const PARTNER = 1 << 1;
        /// A member of `HypeSquad` Events.
        const HYPESQUAD = 1 << 2;
        /// A bug hunter (level 1).
        const BUG_HUNTER_LEVEL_1 = 1 << 3;
        /// `HypeSquad` Bravery.
        const HYPESQUAD_ONLINE_HOUSE_1 = 1 << 6;
        /// `HypeSquad` Brilliance.
        const HYPESQUAD_ONLINE_HOUSE_2 = 1 << 7;
        /// `HypeSquad` Balance.
        const HYPESQUAD_ONLINE_HOUSE_3 = 1 << 8;
        /// An early Nitro supporter.
        const PREMIUM_EARLY_SUPPORTER = 1 << 9;
        /// A team (not a user).
        const TEAM_PSEUDO_USER = 1 << 10;
        /// A bug hunter (level 2).
        const BUG_HUNTER_LEVEL_2 = 1 << 14;
        /// A verified bot.
        const VERIFIED_BOT = 1 << 16;
        /// An early verified bot developer.
        const VERIFIED_DEVELOPER = 1 << 17;
        /// A graduate of the moderator programs.
        const CERTIFIED_MODERATOR = 1 << 18;
        /// A bot that uses only HTTP interactions (shown in the online member list).
        const BOT_HTTP_INTERACTIONS = 1 << 19;
    }
}

int_enum! {
    /// The Nitro type.
    pub enum PremiumType: u8 {
        None = 0,
        /// Nitro Classic.
        NitroClassic = 1,
        /// Nitro.
        Nitro = 2,
        /// Nitro Basic.
        NitroBasic = 3,
    }
}

/// An avatar decoration.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AvatarDecorationData {
    /// The hash of the decoration image.
    pub asset: String,
    /// The SKU of the decoration.
    pub sku_id: Option<SkuId>,
}

/// A user's collectibles.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Collectibles {
    pub nameplate: Option<Nameplate>,
}

/// A nameplate (a decoration shown behind the name in the member list).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Nameplate {
    pub sku_id: Option<SkuId>,
    /// The path of the image.
    pub asset: String,
    /// The label (currently unused).
    pub label: String,
    /// The background color.
    pub palette: NameplatePalette,
}

str_enum! {
    /// The background color of a nameplate.
    pub enum NameplatePalette {
        Crimson = "crimson",
        Berry = "berry",
        Sky = "sky",
        Teal = "teal",
        Forest = "forest",
        BubbleGum = "bubble_gum",
        Violet = "violet",
        Cobalt = "cobalt",
        Clover = "clover",
        Lemon = "lemon",
        White = "white",
        Black = "black",
    }
}

/// The server shown on the profile (server tag).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PrimaryGuild {
    pub identity_guild_id: Option<GuildId>,
    /// Whether the server tag is shown. Null when, for example, the server no longer supports tags.
    pub identity_enabled: Option<bool>,
    /// The tag text (up to 4 characters).
    pub tag: Option<String>,
    /// The hash of the tag's badge image.
    pub badge: Option<String>,
}

/// Edits the bot's own account (`PATCH /users/@me`).
///
/// Only the fields sent are changed.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct EditCurrentUser {
    /// The username (2-32 characters).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub username: Option<String>,
    /// The avatar (a data URI; null clears it).
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub avatar: Nullable<String>,
    /// The banner (a data URI; null clears it).
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub banner: Nullable<String>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decodes_without_global_name() {
        let user: User = serde_json::from_str(r#"{"id":"1","username":"oxicord"}"#).unwrap();
        assert_eq!(user.global_name, None);
        assert!(!user.bot);
        assert_eq!(user.display_name(), "oxicord");
    }

    #[test]
    fn decodes_null_global_name() {
        let user: User = serde_json::from_str(
            r#"{"id":"1","username":"oxicord","global_name":null,"bot":true}"#,
        )
        .unwrap();
        assert_eq!(user.global_name, None);
        assert!(user.bot);
        assert_eq!(user.display_name(), "oxicord");
    }

    #[test]
    fn decodes_global_name() {
        let user: User = serde_json::from_str(
            r#"{"id":"1","username":"oxicord","global_name":"Oxi","bot":false}"#,
        )
        .unwrap();
        assert_eq!(user.id, UserId::new(1));
        assert_eq!(user.global_name.as_deref(), Some("Oxi"));
        assert!(!user.bot);
        assert_eq!(user.display_name(), "Oxi");
    }

    #[test]
    fn decodes_documented_example() {
        // The User example from the official docs
        let user: User = serde_json::from_str(
            r#"{
              "id": "80351110224678912",
              "username": "Nelly",
              "discriminator": "1337",
              "avatar": "8342729096ea3675442027381ff50dfe",
              "verified": true,
              "email": "nelly@discord.com",
              "flags": 64,
              "banner": "06c16474723fe537c283b8efa61a30c8",
              "accent_color": 16711680,
              "premium_type": 1,
              "public_flags": 64,
              "avatar_decoration_data": {
                "sku_id": "1144058844004233369",
                "asset": "a_fed43ab12698df65902ba06727e20c0e"
              },
              "collectibles": {
                "nameplate": {
                  "sku_id": "2247558840304243311",
                  "asset": "nameplates/nameplates/twilight/",
                  "label": "",
                  "palette": "cobalt"
                }
              },
              "primary_guild": {
                "identity_guild_id": "1234647491267808778",
                "identity_enabled": true,
                "tag": "DISC",
                "badge": "7d1734ae5a615e82bc7a4033b98fade8"
              }
            }"#,
        )
        .unwrap();
        assert_eq!(user.discriminator, "1337");
        assert_eq!(user.flags, UserFlags::HYPESQUAD_ONLINE_HOUSE_1);
        assert_eq!(user.premium_type, Some(PremiumType::NitroClassic));
        assert_eq!(user.accent_color, Some(0xFF0000));
        let nameplate = user.collectibles.unwrap().nameplate.unwrap();
        assert_eq!(nameplate.palette, NameplatePalette::Cobalt);
        assert_eq!(user.primary_guild.unwrap().tag.as_deref(), Some("DISC"));
    }
}
