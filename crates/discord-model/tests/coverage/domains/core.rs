//! 分野: core (ユーザー・メンバー・ロール・サーバー・チャンネル・絵文字・スタンプ・ID など)

use discord_model::*;

use crate::registry::Registry;

pub fn register(r: &mut Registry) {
    // 値の形
    r.object::<GenericId>("SnowflakeType");
    r.object::<i64>("Int53Type");
    r.object::<u32>("UInt32Type");
    r.enumeration::<Locale>("AvailableLocalesEnum");

    // Gateway
    r.object::<Gateway>("GatewayResponse");
    r.object::<GatewayBot>("GatewayBotResponse");
    r.object::<SessionStartLimit>("GatewayBotSessionStartLimitResponse");

    // ユーザー (他人の情報と、自分の情報 (PII を含む) を 1 つの型で)
    r.object::<User>("UserResponse");
    r.object::<User>("UserPIIResponse");
    r.enumeration::<PremiumType>("PremiumTypes");
    r.object::<AvatarDecorationData>("UserAvatarDecorationResponse");
    r.object::<Collectibles>("UserCollectiblesResponse");
    r.object::<Nameplate>("UserNameplateResponse");
    r.enumeration::<NameplatePalette>("NameplatePalette");
    r.object::<PrimaryGuild>("UserPrimaryGuildResponse");

    // メンバー (user のないもの・権限つきのものも同じ型)
    r.object::<Member>("GuildMemberResponse");
    r.object::<Member>("PrivateGuildMemberResponse");
    r.object::<Member>("BasicGuildMemberResponse");

    // 権限とロール
    r.object::<ComputedPermissions>("PermissionsResponse");
    r.object::<Role>("GuildRoleResponse");
    r.object::<RoleColors>("GuildRoleColorsResponse");
    r.object::<RoleColors>("RoleColors");
    r.object::<RoleTags>("GuildRoleTagsResponse");
    r.object::<EditRole>("CreateRoleRequest");
    r.object::<EditRole>("UpdateRoleRequestPartial");
    r.object::<UpdateRolePosition>("UpdateRolePositionsRequest");

    // サーバー
    r.object::<Guild>("GuildResponse");
    r.object::<Guild>("GuildWithCountsResponse");
    r.object::<GuildPreview>("GuildPreviewResponse");
    r.object::<CurrentUserGuild>("MyGuildResponse");
    r.object::<IncidentsData>("GuildIncidentsDataResponse");
    r.object::<UpdateGuild>("GuildPatchRequestPartial");
    r.enumeration::<AfkTimeout>("AfkTimeouts");
    r.enumeration::<VerificationLevel>("VerificationLevels");
    r.enumeration::<DefaultMessageNotificationLevel>("UserNotificationSettings");
    r.enumeration::<ExplicitContentFilterLevel>("GuildExplicitContentFilterTypes");
    r.enumeration::<MfaLevel>("GuildMFALevel");
    r.enumeration::<NsfwLevel>("GuildNSFWContentLevel");
    r.enumeration::<PremiumTier>("PremiumGuildTiers");
    r.enumeration::<GuildFeature>("GuildFeatures");
    r.exclude(
        "UnbanUserFromGuildRequest",
        "項目のない空の本文 (BAN の解除は送るものがない)",
    );

    // チャンネル (サーバーのチャンネル・スレッド・DM・グループ DM を 1 つの型で)
    r.object::<Channel>("GuildChannelResponse");
    r.object::<Channel>("ThreadResponse");
    r.object::<Channel>("CreatedThreadResponse");
    r.object::<Channel>("PrivateChannelResponse");
    r.object::<Channel>("PrivateGroupChannelResponse");
    r.enumeration::<ChannelType>("ChannelTypes");
    r.enumeration::<VideoQualityMode>("VideoQualityModes");
    r.enumeration::<ForumSortOrder>("ThreadSortOrder");
    r.enumeration::<ForumLayout>("ForumLayout");
    r.enumeration::<ThreadSearchTagSetting>("ThreadSearchTagSetting");
    r.enumeration::<AutoArchiveDuration>("ThreadAutoArchiveDuration");
    r.object::<PermissionOverwrite>("ChannelPermissionOverwriteResponse");
    r.object::<PermissionOverwrite>("ChannelPermissionOverwriteRequest");
    r.enumeration::<PermissionOverwriteType>("ChannelPermissionOverwrites");
    r.object::<ThreadMetadata>("ThreadMetadataResponse");
    r.object::<ThreadMember>("ThreadMemberResponse");
    r.object::<DefaultReaction>("DefaultReactionEmojiResponse");
    r.object::<DefaultReaction>("UpdateDefaultReactionEmojiRequest");
    r.object::<ForumTag>("ForumTagResponse");
    r.object::<ForumTag>("CreateOrUpdateThreadTagRequest");
    r.object::<ForumTag>("UpdateThreadTagRequest");
    r.object::<CreateGuildChannel>("CreateGuildChannelRequest");
    // PATCH /channels/{id} の本文は、チャンネルの種類ごとの形を 1 つの型で
    r.object::<UpdateChannel>("UpdateGuildChannelRequestPartial");
    r.object::<UpdateChannel>("UpdateThreadRequestPartial");
    r.object::<UpdateChannel>("UpdateDMRequestPartial");
    r.object::<UpdateChannel>("UpdateGroupDMRequestPartial");
    r.object::<CreateThread>("CreateTextThreadWithMessageRequest");
    r.object::<CreateThread>("CreateTextThreadWithoutMessageRequest");
    r.object::<CreatePrivateChannel>("CreatePrivateChannelRequest");

    // 検索の並べ方
    r.enumeration::<SortingMode>("SortingMode");
    r.enumeration::<SortingOrder>("SortingOrder");
    r.enumeration::<ThreadSortingMode>("ThreadSortingMode");

    // セレクトメニューの初期値 (ユーザー・ロール・チャンネルで同じ形)
    r.object::<SelectDefaultValue>("UserSelectDefaultValue");
    r.object::<SelectDefaultValue>("UserSelectDefaultValueResponse");
    r.object::<SelectDefaultValue>("RoleSelectDefaultValue");
    r.object::<SelectDefaultValue>("RoleSelectDefaultValueResponse");
    r.object::<SelectDefaultValue>("ChannelSelectDefaultValue");
    r.object::<SelectDefaultValue>("ChannelSelectDefaultValueResponse");
    r.enumeration::<SelectDefaultValueType>("SnowflakeSelectDefaultValueTypes");

    // 絵文字とスタンプ
    r.object::<Emoji>("EmojiResponse");
    r.object::<PartialEmoji>("SettingsEmojiResponse");
    r.object::<ApplicationEmojis>("ListApplicationEmojisResponse");
    r.object::<Sticker>("GuildStickerResponse");
    r.object::<Sticker>("StandardStickerResponse");
    r.enumeration::<StickerType>("StickerTypes");
    r.enumeration::<StickerFormatType>("StickerFormatTypes");
    r.object::<StickerPack>("StickerPackResponse");
    r.object::<StickerPacks>("StickerPackCollectionResponse");

    // ボイス
    r.object::<VoiceState>("VoiceStateResponse");
    r.object::<UpdateVoiceState>("UpdateSelfVoiceStateRequestPartial");
    r.object::<UpdateVoiceState>("UpdateVoiceStateRequestPartial");

    // REST のエラー本文は discord-rest が持つ (Error が code / message / errors を読む)
    r.exclude("Error", "REST のエラー本文。discord-rest の Error が持つ");
    r.exclude(
        "InnerErrors",
        "REST のエラー本文。discord-rest の Error が持つ",
    );
    r.exclude(
        "ErrorDetails",
        "REST のエラー本文。discord-rest の Error が持つ",
    );
    r.exclude(
        "ErrorResponse",
        "REST のエラー本文。discord-rest の Error が持つ",
    );
    r.exclude(
        "RatelimitedResponse",
        "429 の本文。discord-rest のレート制限が読む",
    );
}
