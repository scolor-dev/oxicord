//! Servers (guilds).

use serde::{Deserialize, Serialize};

use crate::{
    ApplicationId, Channel, ChannelId, Emoji, GuildId, Locale, Member, Nullable, Permissions,
    Presence, Role, ScheduledEvent, SoundboardSound, StageInstance, Sticker, Timestamp, UserId,
    VoiceState, WelcomeScreen,
};

/// A server.
///
/// Delivered by `GET /guilds/{id}` (also with `approximate_*` when `with_counts=true`), `PATCH /guilds/{id}`,
/// and the Gateway's `GUILD_CREATE` / `GUILD_UPDATE`.
/// Fields only in `GUILD_CREATE` (`joined_at`, `members`, `channels`, and so on) are also read with this type
/// (`None` or empty elsewhere).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Guild {
    pub id: GuildId,
    /// The name (2-100 characters).
    pub name: String,
    /// The hash of the icon image.
    pub icon: Option<String>,
    /// The hash of the icon image (for templates).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub icon_hash: Option<String>,
    /// The hash of the invite splash image.
    pub splash: Option<String>,
    /// The hash of the discovery splash image (only with `DISCOVERABLE`).
    pub discovery_splash: Option<String>,
    /// Whether the bot is the owner (only in `GET /users/@me/guilds`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub owner: Option<bool>,
    pub owner_id: UserId,
    /// The bot's permissions (only in `GET /users/@me/guilds`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub permissions: Option<Permissions>,
    /// The voice region (deprecated; use the channel's `rtc_region`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub region: Option<String>,
    /// The AFK channel.
    pub afk_channel_id: Option<ChannelId>,
    /// The time before a member is considered AFK.
    pub afk_timeout: AfkTimeout,
    /// Whether the widget is enabled.
    #[serde(default)]
    pub widget_enabled: bool,
    /// The channel the widget invites to.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub widget_channel_id: Option<ChannelId>,
    pub verification_level: VerificationLevel,
    pub default_message_notifications: DefaultMessageNotificationLevel,
    pub explicit_content_filter: ExplicitContentFilterLevel,
    pub roles: Vec<Role>,
    pub emojis: Vec<Emoji>,
    pub features: Vec<GuildFeature>,
    /// Whether moderation requires two-factor authentication.
    pub mfa_level: MfaLevel,
    /// The application, if the server was created by a bot.
    pub application_id: Option<ApplicationId>,
    /// The channel for welcome messages and boost notifications.
    pub system_channel_id: Option<ChannelId>,
    pub system_channel_flags: SystemChannelFlags,
    /// The rules channel of a community server.
    pub rules_channel_id: Option<ChannelId>,
    /// The maximum number of presences (null except for very large servers).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_presences: Option<u32>,
    /// The maximum number of members.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_members: Option<u32>,
    /// The vanity URL code.
    pub vanity_url_code: Option<String>,
    pub description: Option<String>,
    /// The hash of the banner image.
    pub banner: Option<String>,
    /// The boost level.
    pub premium_tier: PremiumTier,
    /// The number of boosts.
    #[serde(default)]
    pub premium_subscription_count: u32,
    /// The language of a community server (defaults to en-US).
    pub preferred_locale: Locale,
    /// In a community server, the channel that receives notices from Discord.
    pub public_updates_channel_id: Option<ChannelId>,
    /// The maximum number of users in a video channel.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_video_channel_users: Option<u32>,
    /// The maximum number of users in a stage video.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_stage_video_channel_users: Option<u32>,
    /// The approximate number of members (only with `with_counts=true`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub approximate_member_count: Option<u32>,
    /// The approximate number of online members (only with `with_counts=true`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub approximate_presence_count: Option<u32>,
    /// The age restriction (NSFW) level.
    pub nsfw_level: NsfwLevel,
    /// Whether it is age-restricted.
    #[serde(default)]
    pub nsfw: bool,
    #[serde(default)]
    pub stickers: Vec<Sticker>,
    /// Whether the boost progress bar is shown.
    #[serde(default)]
    pub premium_progress_bar_enabled: bool,
    /// When a person last changed the boost progress bar setting.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub premium_progress_bar_enabled_user_updated_at: Option<Timestamp>,
    /// In a community server, the channel that receives safety alerts.
    pub safety_alerts_channel_id: Option<ChannelId>,
    /// The state of paused invites and DMs.
    pub incidents_data: Option<IncidentsData>,
    /// The hash of the server home header image.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub home_header: Option<String>,
    /// The welcome screen (for community servers; in the official docs, part of an invite's server).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub welcome_screen: Option<WelcomeScreen>,
    /// When the bot joined (only in `GUILD_CREATE`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub joined_at: Option<Timestamp>,
    /// Whether it is a large server (only in `GUILD_CREATE`).
    #[serde(default, skip_serializing_if = "crate::serde_helpers::is_false")]
    pub large: bool,
    /// Whether it is unavailable due to an outage (only in `GUILD_CREATE`).
    #[serde(default, skip_serializing_if = "crate::serde_helpers::is_false")]
    pub unavailable: bool,
    /// The number of members (only in `GUILD_CREATE`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub member_count: Option<u32>,
    /// Voice states of the users in voice channels (only in `GUILD_CREATE`; without `guild_id`).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub voice_states: Vec<VoiceState>,
    /// Members (only in `GUILD_CREATE`). For servers without the `GUILD_PRESENCES` intent or with
    /// more than 75,000 members, only the bot itself and the users in voice channels.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub members: Vec<Member>,
    /// Channels (only in `GUILD_CREATE`).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub channels: Vec<Channel>,
    /// Active threads the bot can view (only in `GUILD_CREATE`).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub threads: Vec<Channel>,
    /// Member presences (only in `GUILD_CREATE`; without `guild_id`). For large servers,
    /// only those who are not offline.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub presences: Vec<Presence>,
    /// Stage instances (only in `GUILD_CREATE`).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub stage_instances: Vec<StageInstance>,
    /// Scheduled events (only in `GUILD_CREATE`).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub guild_scheduled_events: Vec<ScheduledEvent>,
    /// Soundboard sounds (only in `GUILD_CREATE`).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub soundboard_sounds: Vec<SoundboardSound>,
}

/// A server preview (`GET /guilds/{id}/preview`). Information visible even without joining.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GuildPreview {
    pub id: GuildId,
    pub name: String,
    pub icon: Option<String>,
    pub splash: Option<String>,
    pub discovery_splash: Option<String>,
    pub emojis: Vec<Emoji>,
    pub features: Vec<GuildFeature>,
    pub approximate_member_count: u32,
    pub approximate_presence_count: u32,
    pub description: Option<String>,
    #[serde(default)]
    pub stickers: Vec<Sticker>,
    pub home_header: Option<String>,
}

/// A server the bot has joined (an element of `GET /users/@me/guilds`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CurrentUserGuild {
    pub id: GuildId,
    pub name: String,
    pub icon: Option<String>,
    pub banner: Option<String>,
    /// Whether the bot is the owner.
    pub owner: bool,
    /// The bot's permissions.
    pub permissions: Permissions,
    pub features: Vec<GuildFeature>,
    /// Only with `with_counts=true`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub approximate_member_count: Option<u32>,
    /// Only with `with_counts=true`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub approximate_presence_count: Option<u32>,
}

/// The state of paused invites and DMs.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct IncidentsData {
    /// When invites become usable again.
    pub invites_disabled_until: Option<Timestamp>,
    /// When DMs become usable again.
    pub dms_disabled_until: Option<Timestamp>,
    /// When DM spam was detected (a field only in the official docs).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dm_spam_detected_at: Option<Timestamp>,
    /// When a raid was detected (a field only in the official docs).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub raid_detected_at: Option<Timestamp>,
}

int_enum! {
    /// The time before a member is considered AFK (in seconds).
    pub enum AfkTimeout: u16 {
        OneMinute = 60,
        FiveMinutes = 300,
        FifteenMinutes = 900,
        ThirtyMinutes = 1800,
        OneHour = 3600,
    }
}

int_enum! {
    /// The verification level required of members.
    pub enum VerificationLevel: u8 {
        /// Unrestricted.
        None = 0,
        /// Must have a verified email address.
        Low = 1,
        /// Must have been registered for more than 5 minutes.
        Medium = 2,
        /// Must have been a member for more than 10 minutes.
        High = 3,
        /// Must have a verified phone number.
        VeryHigh = 4,
    }
}

int_enum! {
    /// The default notification setting for members.
    pub enum DefaultMessageNotificationLevel: u8 {
        /// All messages.
        AllMessages = 0,
        /// Only mentions.
        OnlyMentions = 1,
    }
}

int_enum! {
    /// Whose media is scanned for explicit content.
    pub enum ExplicitContentFilterLevel: u8 {
        /// No scanning.
        Disabled = 0,
        /// Only members without roles.
        MembersWithoutRoles = 1,
        /// All members.
        AllMembers = 2,
    }
}

int_enum! {
    /// Whether moderation requires two-factor authentication.
    pub enum MfaLevel: u8 {
        None = 0,
        Elevated = 1,
    }
}

int_enum! {
    /// The age restriction (NSFW) level of a server.
    pub enum NsfwLevel: u8 {
        Default = 0,
        Explicit = 1,
        Safe = 2,
        AgeRestricted = 3,
    }
}

int_enum! {
    /// The server boost level.
    pub enum PremiumTier: u8 {
        None = 0,
        Tier1 = 1,
        Tier2 = 2,
        Tier3 = 3,
    }
}

flags! {
    /// Flags that suppress notifications in the system channel.
    ///
    /// Bits from the official docs (System Channel Flags in developers/resources/guild.mdx).
    pub struct SystemChannelFlags: u64 {
        /// Suppresses join notifications.
        const SUPPRESS_JOIN_NOTIFICATIONS = 1 << 0;
        /// Suppresses boost notifications.
        const SUPPRESS_PREMIUM_SUBSCRIPTIONS = 1 << 1;
        /// Suppresses server setup tips.
        const SUPPRESS_GUILD_REMINDER_NOTIFICATIONS = 1 << 2;
        /// Hides the sticker reply buttons on join notifications.
        const SUPPRESS_JOIN_NOTIFICATION_REPLIES = 1 << 3;
        /// Suppresses role subscription purchase and renewal notifications.
        const SUPPRESS_ROLE_SUBSCRIPTION_PURCHASE_NOTIFICATIONS = 1 << 4;
        /// Hides the sticker reply buttons on role subscription notifications.
        const SUPPRESS_ROLE_SUBSCRIPTION_PURCHASE_NOTIFICATION_REPLIES = 1 << 5;
    }
}

str_enum! {
    /// A server feature.
    ///
    /// Values combine the `OpenAPI` spec (`GuildFeatures`) and the official docs (Guild Features in
    /// developers/resources/guild.mdx).
    pub enum GuildFeature {
        /// Can set an animated banner.
        AnimatedBanner = "ANIMATED_BANNER",
        /// Can set an animated icon.
        AnimatedIcon = "ANIMATED_ICON",
        /// Uses the old command permission settings.
        ApplicationCommandPermissionsV2 = "APPLICATION_COMMAND_PERMISSIONS_V2",
        /// Has auto moderation rules.
        AutoModeration = "AUTO_MODERATION",
        /// Can set a banner.
        Banner = "BANNER",
        /// A community server.
        Community = "COMMUNITY",
        /// Has monetization enabled.
        CreatorMonetizableProvisional = "CREATOR_MONETIZABLE_PROVISIONAL",
        /// Has the role subscription promo page enabled.
        CreatorStorePage = "CREATOR_STORE_PAGE",
        /// The support server of an App Directory listing.
        DeveloperSupportServer = "DEVELOPER_SUPPORT_SERVER",
        /// Listed in server discovery.
        Discoverable = "DISCOVERABLE",
        /// Can give roles gradient colors.
        EnhancedRoleColors = "ENHANCED_ROLE_COLORS",
        /// Can be featured in server discovery.
        Featurable = "FEATURABLE",
        /// Can use guest invites.
        GuestsEnabled = "GUESTS_ENABLED",
        /// Can set a server tag.
        GuildTags = "GUILD_TAGS",
        /// Has invites paused.
        InvitesDisabled = "INVITES_DISABLED",
        /// Can set an invite splash.
        InviteSplash = "INVITE_SPLASH",
        /// Has membership screening enabled.
        MemberVerificationGateEnabled = "MEMBER_VERIFICATION_GATE_ENABLED",
        /// Has more soundboard slots.
        MoreSoundboard = "MORE_SOUNDBOARD",
        /// Has more sticker slots.
        MoreStickers = "MORE_STICKERS",
        /// Can create announcement channels.
        News = "NEWS",
        /// The official server of a game.
        OfficialGameGuild = "OFFICIAL_GAME_GUILD",
        /// A partnered server.
        Partnered = "PARTNERED",
        /// Can be previewed before joining.
        PreviewEnabled = "PREVIEW_ENABLED",
        /// Restricts guild prune to administrators.
        PruneRequiresAdmin = "PRUNE_REQUIRES_ADMIN",
        /// Has raid alerts disabled.
        RaidAlertsDisabled = "RAID_ALERTS_DISABLED",
        /// Can give roles icons.
        RoleIcons = "ROLE_ICONS",
        /// Has purchasable role subscriptions.
        RoleSubscriptionsAvailableForPurchase = "ROLE_SUBSCRIPTIONS_AVAILABLE_FOR_PURCHASE",
        /// Has role subscriptions enabled.
        RoleSubscriptionsEnabled = "ROLE_SUBSCRIPTIONS_ENABLED",
        /// Has created soundboard sounds.
        Soundboard = "SOUNDBOARD",
        /// Has ticketed events enabled.
        TicketedEventsEnabled = "TICKETED_EVENTS_ENABLED",
        /// Can set a vanity URL.
        VanityUrl = "VANITY_URL",
        /// A verified server.
        Verified = "VERIFIED",
        /// Can use 384kbps in voice.
        VipRegions = "VIP_REGIONS",
        /// Has the welcome screen enabled.
        WelcomeScreenEnabled = "WELCOME_SCREEN_ENABLED",
    }
}

/// Edits server settings (`PATCH /guilds/{id}`).
///
/// Fields not set stay unchanged. Sending null for a [`Nullable`] field clears it (resets it to the default).
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct EditGuild {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub description: Nullable<String>,
    /// Deprecated.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub region: Nullable<String>,
    /// The icon (a data URI).
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub icon: Nullable<String>,
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub verification_level: Nullable<VerificationLevel>,
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub default_message_notifications: Nullable<DefaultMessageNotificationLevel>,
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub explicit_content_filter: Nullable<ExplicitContentFilterLevel>,
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub preferred_locale: Nullable<Locale>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub afk_timeout: Option<AfkTimeout>,
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub afk_channel_id: Nullable<ChannelId>,
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub system_channel_id: Nullable<ChannelId>,
    /// The invite splash (a data URI).
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub splash: Nullable<String>,
    /// The banner (a data URI).
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub banner: Nullable<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub system_channel_flags: Option<SystemChannelFlags>,
    /// The list of features (only `COMMUNITY`, `DISCOVERABLE`, `INVITES_DISABLED`, and
    /// `RAID_ALERTS_DISABLED` can be changed).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub features: Option<Vec<GuildFeature>>,
    /// The discovery splash (a data URI).
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub discovery_splash: Nullable<String>,
    /// The home header (a data URI).
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub home_header: Nullable<String>,
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub rules_channel_id: Nullable<ChannelId>,
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub safety_alerts_channel_id: Nullable<ChannelId>,
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub public_updates_channel_id: Nullable<ChannelId>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub premium_progress_bar_enabled: Option<bool>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decodes_documented_example() {
        // The Guild example from the official docs (part of a `GET /guilds/{id}?with_counts=true` response)
        let guild: Guild = serde_json::from_str(
            r#"{
              "id": "2909267986263572999",
              "name": "Mason's Test Server",
              "icon": "389030ec9db118cb5b85a732333b7c98",
              "description": null,
              "splash": "75610b05a0dd09ec2c3c7df9f6975ea0",
              "discovery_splash": null,
              "approximate_member_count": 2,
              "approximate_presence_count": 2,
              "features": ["INVITE_SPLASH", "VANITY_URL", "COMMERCE", "BANNER", "NEWS",
                           "VERIFIED", "VIP_REGIONS"],
              "emojis": [{
                "name": "ultrafastparrot",
                "roles": [],
                "id": "393564762228785161",
                "require_colons": true,
                "managed": false,
                "animated": true,
                "available": true
              }],
              "banner": "5c3cb8d1bc159937fffe7e641ec96ca7",
              "owner_id": "53908232506183680",
              "application_id": null,
              "region": null,
              "afk_channel_id": null,
              "afk_timeout": 300,
              "system_channel_id": null,
              "widget_enabled": true,
              "widget_channel_id": "639513352485470208",
              "verification_level": 0,
              "roles": [{
                "id": "2909267986263572999",
                "name": "@everyone",
                "permissions": "49794752",
                "position": 0,
                "color": 0,
                "colors": {"primary_color": 0, "secondary_color": null, "tertiary_color": null},
                "hoist": false,
                "managed": false,
                "mentionable": false,
                "icon": null,
                "unicode_emoji": null,
                "flags": 0
              }],
              "default_message_notifications": 1,
              "mfa_level": 0,
              "explicit_content_filter": 0,
              "max_presences": null,
              "max_members": 250000,
              "max_video_channel_users": 25,
              "vanity_url_code": "no",
              "premium_tier": 0,
              "premium_subscription_count": 0,
              "system_channel_flags": 0,
              "preferred_locale": "en-US",
              "rules_channel_id": null,
              "public_updates_channel_id": null,
              "safety_alerts_channel_id": null,
              "nsfw_level": 0,
              "premium_progress_bar_enabled": false,
              "incidents_data": null
            }"#,
        )
        .unwrap();
        assert_eq!(guild.afk_timeout, AfkTimeout::FiveMinutes);
        assert_eq!(guild.preferred_locale, Locale::EnglishUs);
        assert!(guild.features.contains(&GuildFeature::VanityUrl));
        // Unknown features are kept, not discarded
        assert!(
            guild
                .features
                .contains(&GuildFeature::Unknown("COMMERCE".into()))
        );
        assert_eq!(guild.roles[0].name, "@everyone");
        assert!(guild.emojis[0].animated);
        assert_eq!(guild.max_members, Some(250_000));
        assert_eq!(guild.approximate_member_count, Some(2));
    }
}
