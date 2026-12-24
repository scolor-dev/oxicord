//! Domain: core (users, members, roles, guilds, channels, emojis, stickers, IDs and so on)

use oxicord_model::*;

use crate::registry::Registry;

pub fn register(r: &mut Registry) {
    // Value shapes
    r.object::<GenericId>("SnowflakeType");
    r.object::<i64>("Int53Type");
    r.object::<u32>("UInt32Type");
    r.enumeration::<Locale>("AvailableLocalesEnum");

    // Gateway
    r.object::<Gateway>("GatewayResponse");
    r.object::<GatewayBot>("GatewayBotResponse");
    r.object::<SessionStartLimit>("GatewayBotSessionStartLimitResponse");

    // Users (other users' info and your own info (including PII) in one type)
    r.object::<User>("UserResponse");
    r.object::<User>("UserPIIResponse");
    r.enumeration::<PremiumType>("PremiumTypes");
    r.object::<AvatarDecorationData>("UserAvatarDecorationResponse");
    r.object::<Collectibles>("UserCollectiblesResponse");
    r.object::<Nameplate>("UserNameplateResponse");
    r.enumeration::<NameplatePalette>("NameplatePalette");
    r.object::<PrimaryGuild>("UserPrimaryGuildResponse");

    // Members (those without user and those with permissions use the same type)
    r.object::<Member>("GuildMemberResponse");
    r.object::<Member>("PrivateGuildMemberResponse");
    r.object::<Member>("BasicGuildMemberResponse");

    // Permissions and roles
    r.object::<ComputedPermissions>("PermissionsResponse");
    r.object::<Role>("GuildRoleResponse");
    r.object::<RoleColors>("GuildRoleColorsResponse");
    r.object::<RoleColors>("RoleColors");
    r.object::<RoleTags>("GuildRoleTagsResponse");
    r.object::<EditRole>("CreateRoleRequest");
    r.object::<EditRole>("UpdateRoleRequestPartial");
    r.object::<UpdateRolePosition>("UpdateRolePositionsRequest");

    // Guilds
    r.object::<Guild>("GuildResponse");
    r.object::<Guild>("GuildWithCountsResponse");
    r.object::<GuildPreview>("GuildPreviewResponse");
    r.object::<CurrentUserGuild>("MyGuildResponse");
    r.object::<IncidentsData>("GuildIncidentsDataResponse");
    r.object::<EditGuild>("GuildPatchRequestPartial");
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
        "an empty body with no fields (unbanning sends nothing)",
    );

    // Channels (guild channels, threads, DMs and group DMs in one type)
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
    // The PATCH /channels/{id} body covers the shape for each channel kind in one type
    r.object::<EditChannel>("UpdateGuildChannelRequestPartial");
    r.object::<EditChannel>("UpdateThreadRequestPartial");
    r.object::<EditChannel>("UpdateDMRequestPartial");
    r.object::<EditChannel>("UpdateGroupDMRequestPartial");
    r.object::<CreateThread>("CreateTextThreadWithMessageRequest");
    r.object::<CreateThread>("CreateTextThreadWithoutMessageRequest");
    r.object::<CreatePrivateChannel>("CreatePrivateChannelRequest");

    // Search sort order
    r.enumeration::<SortingMode>("SortingMode");
    r.enumeration::<SortingOrder>("SortingOrder");
    r.enumeration::<ThreadSortingMode>("ThreadSortingMode");

    // Select menu default values (the same shape for users, roles and channels)
    r.object::<SelectDefaultValue>("UserSelectDefaultValue");
    r.object::<SelectDefaultValue>("UserSelectDefaultValueResponse");
    r.object::<SelectDefaultValue>("RoleSelectDefaultValue");
    r.object::<SelectDefaultValue>("RoleSelectDefaultValueResponse");
    r.object::<SelectDefaultValue>("ChannelSelectDefaultValue");
    r.object::<SelectDefaultValue>("ChannelSelectDefaultValueResponse");
    r.enumeration::<SelectDefaultValueType>("SnowflakeSelectDefaultValueTypes");

    // Emojis and stickers
    r.object::<Emoji>("EmojiResponse");
    r.object::<PartialEmoji>("SettingsEmojiResponse");
    r.object::<ApplicationEmojis>("ListApplicationEmojisResponse");
    r.object::<Sticker>("GuildStickerResponse");
    r.object::<Sticker>("StandardStickerResponse");
    r.enumeration::<StickerType>("StickerTypes");
    r.enumeration::<StickerFormatType>("StickerFormatTypes");
    r.object::<StickerPack>("StickerPackResponse");
    r.object::<StickerPacks>("StickerPackCollectionResponse");

    // Voice
    r.object::<VoiceState>("VoiceStateResponse");
    r.object::<EditVoiceState>("UpdateSelfVoiceStateRequestPartial");
    r.object::<EditVoiceState>("UpdateVoiceStateRequestPartial");

    // REST error bodies belong to oxicord-rest (its Error reads code / message / errors)
    r.exclude("Error", "a REST error body; owned by Error in oxicord-rest");
    r.exclude(
        "InnerErrors",
        "a REST error body; owned by Error in oxicord-rest",
    );
    r.exclude(
        "ErrorDetails",
        "a REST error body; owned by Error in oxicord-rest",
    );
    r.exclude(
        "ErrorResponse",
        "a REST error body; owned by Error in oxicord-rest",
    );
    r.exclude(
        "RatelimitedResponse",
        "the body of a 429; read by the rate limiter in oxicord-rest",
    );
}
