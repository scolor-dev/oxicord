//! サーバー (guild)。

use serde::{Deserialize, Serialize};

use crate::{
    ApplicationId, Channel, ChannelId, Emoji, GuildId, Locale, Member, Nullable, Permissions,
    Presence, Role, ScheduledEvent, SoundboardSound, StageInstance, Sticker, Timestamp, UserId,
    VoiceState, WelcomeScreen,
};

/// サーバー。
///
/// `GET /guilds/{id}` (`with_counts=true` なら `approximate_*` も入る)、`PATCH /guilds/{id}`、
/// Gateway の `GUILD_CREATE` / `GUILD_UPDATE` で届く。
/// `GUILD_CREATE` だけにある項目 (`joined_at`, `members`, `channels` など) もこの型で読む
/// (ほかでは `None` や空)。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Guild {
    pub id: GuildId,
    /// 名前 (2-100 文字)。
    pub name: String,
    /// アイコンの画像のハッシュ。
    pub icon: Option<String>,
    /// アイコンの画像のハッシュ (テンプレートのとき)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub icon_hash: Option<String>,
    /// 招待の背景の画像のハッシュ。
    pub splash: Option<String>,
    /// サーバー発見の背景の画像のハッシュ (`DISCOVERABLE` のときだけ)。
    pub discovery_splash: Option<String>,
    /// 自分が所有者か (`GET /users/@me/guilds` のときだけ)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub owner: Option<bool>,
    pub owner_id: UserId,
    /// 自分の権限 (`GET /users/@me/guilds` のときだけ)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub permissions: Option<Permissions>,
    /// ボイスのリージョン (非推奨。チャンネルの `rtc_region` を使う)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub region: Option<String>,
    /// AFK チャンネル。
    pub afk_channel_id: Option<ChannelId>,
    /// AFK とみなすまでの時間。
    pub afk_timeout: AfkTimeout,
    /// ウィジェットが有効か。
    #[serde(default)]
    pub widget_enabled: bool,
    /// ウィジェットの招待先。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub widget_channel_id: Option<ChannelId>,
    pub verification_level: VerificationLevel,
    pub default_message_notifications: DefaultMessageNotificationLevel,
    pub explicit_content_filter: ExplicitContentFilterLevel,
    pub roles: Vec<Role>,
    pub emojis: Vec<Emoji>,
    pub features: Vec<GuildFeature>,
    /// モデレーションに二段階認証が要るか。
    pub mfa_level: MfaLevel,
    /// bot が作ったサーバーなら、そのアプリケーション。
    pub application_id: Option<ApplicationId>,
    /// 参加メッセージやブーストの通知を出すチャンネル。
    pub system_channel_id: Option<ChannelId>,
    pub system_channel_flags: SystemChannelFlags,
    /// コミュニティサーバーのルールのチャンネル。
    pub rules_channel_id: Option<ChannelId>,
    /// オンラインの人数の上限 (巨大なサーバー以外は null)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_presences: Option<u32>,
    /// メンバーの人数の上限。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_members: Option<u32>,
    /// バニティ URL のコード。
    pub vanity_url_code: Option<String>,
    pub description: Option<String>,
    /// バナーの画像のハッシュ。
    pub banner: Option<String>,
    /// ブーストのレベル。
    pub premium_tier: PremiumTier,
    /// ブーストの数。
    #[serde(default)]
    pub premium_subscription_count: u32,
    /// コミュニティサーバーの言語 (既定は en-US)。
    pub preferred_locale: Locale,
    /// コミュニティサーバーで、Discord からのお知らせを受け取るチャンネル。
    pub public_updates_channel_id: Option<ChannelId>,
    /// ビデオチャンネルの人数の上限。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_video_channel_users: Option<u32>,
    /// ステージのビデオの人数の上限。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_stage_video_channel_users: Option<u32>,
    /// メンバーの人数のおおよそ (`with_counts=true` のときだけ)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub approximate_member_count: Option<u32>,
    /// オンラインの人数のおおよそ (`with_counts=true` のときだけ)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub approximate_presence_count: Option<u32>,
    /// 年齢制限のレベル。
    pub nsfw_level: NsfwLevel,
    /// 年齢制限があるか。
    #[serde(default)]
    pub nsfw: bool,
    #[serde(default)]
    pub stickers: Vec<Sticker>,
    /// ブーストの進み具合のバーを出すか。
    #[serde(default)]
    pub premium_progress_bar_enabled: bool,
    /// ブーストの進み具合のバーの設定を人が最後に変えた時刻。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub premium_progress_bar_enabled_user_updated_at: Option<Timestamp>,
    /// コミュニティサーバーで、安全の警告を受け取るチャンネル。
    pub safety_alerts_channel_id: Option<ChannelId>,
    /// 招待や DM を止めている状態。
    pub incidents_data: Option<IncidentsData>,
    /// サーバーのホームのヘッダーの画像のハッシュ。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub home_header: Option<String>,
    /// ようこそ画面 (コミュニティサーバーのとき。公式ドキュメントでは招待のサーバーに入る)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub welcome_screen: Option<WelcomeScreen>,
    /// 自分が参加した時刻 (`GUILD_CREATE` だけ)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub joined_at: Option<Timestamp>,
    /// 大きいサーバーか (`GUILD_CREATE` だけ)。
    #[serde(default, skip_serializing_if = "crate::serde_helpers::is_false")]
    pub large: bool,
    /// 障害で使えないか (`GUILD_CREATE` だけ)。
    #[serde(default, skip_serializing_if = "crate::serde_helpers::is_false")]
    pub unavailable: bool,
    /// メンバーの人数 (`GUILD_CREATE` だけ)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub member_count: Option<u32>,
    /// ボイスチャンネルにいる人の状態 (`GUILD_CREATE` だけ。`guild_id` はない)。
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub voice_states: Vec<VoiceState>,
    /// メンバー (`GUILD_CREATE` だけ)。`GUILD_PRESENCES` Intent がないか 7.5 万人を超える
    /// サーバーでは、自分とボイスチャンネルにいる人だけ。
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub members: Vec<Member>,
    /// チャンネル (`GUILD_CREATE` だけ)。
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub channels: Vec<Channel>,
    /// 見られる進行中のスレッド (`GUILD_CREATE` だけ)。
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub threads: Vec<Channel>,
    /// メンバーのプレゼンス (`GUILD_CREATE` だけ。`guild_id` はない)。大きいサーバーでは
    /// オフラインでない人だけ。
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub presences: Vec<Presence>,
    /// ステージ (`GUILD_CREATE` だけ)。
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub stage_instances: Vec<StageInstance>,
    /// イベント (`GUILD_CREATE` だけ)。
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub guild_scheduled_events: Vec<ScheduledEvent>,
    /// サウンドボードの音 (`GUILD_CREATE` だけ)。
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub soundboard_sounds: Vec<SoundboardSound>,
}

/// サーバーのプレビュー (`GET /guilds/{id}/preview`)。参加していなくても見られる情報。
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

/// 自分が参加しているサーバー (`GET /users/@me/guilds` の要素)。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CurrentUserGuild {
    pub id: GuildId,
    pub name: String,
    pub icon: Option<String>,
    pub banner: Option<String>,
    /// 自分が所有者か。
    pub owner: bool,
    /// 自分の権限。
    pub permissions: Permissions,
    pub features: Vec<GuildFeature>,
    /// `with_counts=true` のときだけ。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub approximate_member_count: Option<u32>,
    /// `with_counts=true` のときだけ。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub approximate_presence_count: Option<u32>,
}

/// 招待や DM を止めている状態。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct IncidentsData {
    /// 招待が再び使えるようになる時刻。
    pub invites_disabled_until: Option<Timestamp>,
    /// DM が再び使えるようになる時刻。
    pub dms_disabled_until: Option<Timestamp>,
    /// DM のスパムを見つけた時刻 (公式ドキュメントにだけある項目)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dm_spam_detected_at: Option<Timestamp>,
    /// 荒らしの集団参加を見つけた時刻 (公式ドキュメントにだけある項目)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub raid_detected_at: Option<Timestamp>,
}

int_enum! {
    /// AFK とみなすまでの時間 (秒)。
    pub enum AfkTimeout: u16 {
        OneMinute = 60,
        FiveMinutes = 300,
        FifteenMinutes = 900,
        ThirtyMinutes = 1800,
        OneHour = 3600,
    }
}

int_enum! {
    /// 参加者に求める認証のレベル。
    pub enum VerificationLevel: u8 {
        /// 制限なし。
        None = 0,
        /// メールアドレスの確認が済んでいる。
        Low = 1,
        /// 登録から 5 分以上たっている。
        Medium = 2,
        /// 参加から 10 分以上たっている。
        High = 3,
        /// 電話番号の確認が済んでいる。
        VeryHigh = 4,
    }
}

int_enum! {
    /// メンバーの通知の既定。
    pub enum DefaultMessageNotificationLevel: u8 {
        /// すべてのメッセージ。
        AllMessages = 0,
        /// メンションだけ。
        OnlyMentions = 1,
    }
}

int_enum! {
    /// 不適切なメディアの検査の対象。
    pub enum ExplicitContentFilterLevel: u8 {
        /// 検査しない。
        Disabled = 0,
        /// ロールのないメンバーのものだけ。
        MembersWithoutRoles = 1,
        /// すべてのメンバー。
        AllMembers = 2,
    }
}

int_enum! {
    /// モデレーションに二段階認証を求めるか。
    pub enum MfaLevel: u8 {
        None = 0,
        Elevated = 1,
    }
}

int_enum! {
    /// サーバーの年齢制限のレベル。
    pub enum NsfwLevel: u8 {
        Default = 0,
        Explicit = 1,
        Safe = 2,
        AgeRestricted = 3,
    }
}

int_enum! {
    /// サーバーブーストのレベル。
    pub enum PremiumTier: u8 {
        None = 0,
        Tier1 = 1,
        Tier2 = 2,
        Tier3 = 3,
    }
}

flags! {
    /// システムチャンネルに出す通知を止めるフラグ。
    ///
    /// ビットは公式ドキュメント (developers/resources/guild.mdx の System Channel Flags) から。
    pub struct SystemChannelFlags: u64 {
        /// 参加の通知を出さない。
        const SUPPRESS_JOIN_NOTIFICATIONS = 1 << 0;
        /// ブーストの通知を出さない。
        const SUPPRESS_PREMIUM_SUBSCRIPTIONS = 1 << 1;
        /// サーバーの設定のヒントを出さない。
        const SUPPRESS_GUILD_REMINDER_NOTIFICATIONS = 1 << 2;
        /// 参加の通知に、スタンプで返信するボタンを出さない。
        const SUPPRESS_JOIN_NOTIFICATION_REPLIES = 1 << 3;
        /// ロールのサブスクリプションの購入・更新の通知を出さない。
        const SUPPRESS_ROLE_SUBSCRIPTION_PURCHASE_NOTIFICATIONS = 1 << 4;
        /// ロールのサブスクリプションの通知に、スタンプで返信するボタンを出さない。
        const SUPPRESS_ROLE_SUBSCRIPTION_PURCHASE_NOTIFICATION_REPLIES = 1 << 5;
    }
}

str_enum! {
    /// サーバーの機能。
    ///
    /// 値は公式の仕様 (`GuildFeatures`) と公式ドキュメント (developers/resources/guild.mdx の
    /// Guild Features) を合わせたもの。
    pub enum GuildFeature {
        /// 動くバナーを設定できる。
        AnimatedBanner = "ANIMATED_BANNER",
        /// 動くアイコンを設定できる。
        AnimatedIcon = "ANIMATED_ICON",
        /// 古いコマンドの権限の設定を使っている。
        ApplicationCommandPermissionsV2 = "APPLICATION_COMMAND_PERMISSIONS_V2",
        /// 自動モデレーションのルールがある。
        AutoModeration = "AUTO_MODERATION",
        /// バナーを設定できる。
        Banner = "BANNER",
        /// コミュニティサーバー。
        Community = "COMMUNITY",
        /// 収益化を有効にしている。
        CreatorMonetizableProvisional = "CREATOR_MONETIZABLE_PROVISIONAL",
        /// ロールのサブスクリプションの紹介ページを有効にしている。
        CreatorStorePage = "CREATOR_STORE_PAGE",
        /// App Directory のサポートサーバー。
        DeveloperSupportServer = "DEVELOPER_SUPPORT_SERVER",
        /// サーバー発見に載る。
        Discoverable = "DISCOVERABLE",
        /// ロールにグラデーションの色を付けられる。
        EnhancedRoleColors = "ENHANCED_ROLE_COLORS",
        /// サーバー発見で特集できる。
        Featurable = "FEATURABLE",
        /// ゲストの招待を使える。
        GuestsEnabled = "GUESTS_ENABLED",
        /// サーバータグを設定できる。
        GuildTags = "GUILD_TAGS",
        /// 招待を止めている。
        InvitesDisabled = "INVITES_DISABLED",
        /// 招待の背景を設定できる。
        InviteSplash = "INVITE_SPLASH",
        /// メンバーシップスクリーニングを有効にしている。
        MemberVerificationGateEnabled = "MEMBER_VERIFICATION_GATE_ENABLED",
        /// サウンドボードの枠が増えている。
        MoreSoundboard = "MORE_SOUNDBOARD",
        /// スタンプの枠が増えている。
        MoreStickers = "MORE_STICKERS",
        /// アナウンスチャンネルを作れる。
        News = "NEWS",
        /// ゲームの公式サーバー。
        OfficialGameGuild = "OFFICIAL_GAME_GUILD",
        /// パートナーサーバー。
        Partnered = "PARTNERED",
        /// 参加前にプレビューできる。
        PreviewEnabled = "PREVIEW_ENABLED",
        /// メンバーの一括削除を管理者に限っている。
        PruneRequiresAdmin = "PRUNE_REQUIRES_ADMIN",
        /// 集団参加の警告を止めている。
        RaidAlertsDisabled = "RAID_ALERTS_DISABLED",
        /// ロールにアイコンを付けられる。
        RoleIcons = "ROLE_ICONS",
        /// 購入できるロールのサブスクリプションがある。
        RoleSubscriptionsAvailableForPurchase = "ROLE_SUBSCRIPTIONS_AVAILABLE_FOR_PURCHASE",
        /// ロールのサブスクリプションを有効にしている。
        RoleSubscriptionsEnabled = "ROLE_SUBSCRIPTIONS_ENABLED",
        /// サウンドボードの音を作った。
        Soundboard = "SOUNDBOARD",
        /// チケット制のイベントを有効にしている。
        TicketedEventsEnabled = "TICKETED_EVENTS_ENABLED",
        /// バニティ URL を設定できる。
        VanityUrl = "VANITY_URL",
        /// 認証済みのサーバー。
        Verified = "VERIFIED",
        /// ボイスで 384kbps を使える。
        VipRegions = "VIP_REGIONS",
        /// ようこそ画面を有効にしている。
        WelcomeScreenEnabled = "WELCOME_SCREEN_ENABLED",
    }
}

/// サーバーの設定を変える (`PATCH /guilds/{id}`)。
///
/// 入れなかった項目はそのまま。[`Nullable`] の項目は null を送ると消える (既定に戻る)。
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct UpdateGuild {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub description: Nullable<String>,
    /// 非推奨。
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub region: Nullable<String>,
    /// アイコン (data URI)。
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
    /// 招待の背景 (data URI)。
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub splash: Nullable<String>,
    /// バナー (data URI)。
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub banner: Nullable<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub system_channel_flags: Option<SystemChannelFlags>,
    /// 機能の一覧 (変えられるのは `COMMUNITY`, `DISCOVERABLE`, `INVITES_DISABLED`,
    /// `RAID_ALERTS_DISABLED` だけ)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub features: Option<Vec<GuildFeature>>,
    /// サーバー発見の背景 (data URI)。
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub discovery_splash: Nullable<String>,
    /// ホームのヘッダー (data URI)。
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
        // 公式ドキュメントの Guild の例 (`GET /guilds/{id}?with_counts=true` の応答から一部)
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
        // 知らない機能も捨てずに持つ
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
