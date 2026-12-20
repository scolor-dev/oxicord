//! 分野: `guild_admin` (監査ログ・自動モデレーション・イベント・連携・招待・Webhook・BAN・
//! ウィジェット・ようこそ画面・オンボーディング・テンプレート・サウンドボード・ステージなど)

use discord_model::*;

use crate::registry::Registry;

pub fn register(r: &mut Registry) {
    // 監査ログ
    r.object::<AuditLog>("GuildAuditLogResponse");
    r.object::<AuditLogEntry>("AuditLogEntryResponse");
    r.object::<AuditLogChange>("AuditLogObjectChangeResponse");
    r.enumeration::<AuditLogEvent>("AuditLogActionTypes");

    // 自動モデレーション (ルールの種類ごとの型を 1 つの型で。調べ方の設定・処置も)
    r.object::<AutoModerationRule>("DefaultKeywordRuleResponse");
    r.object::<AutoModerationRule>("KeywordRuleResponse");
    r.object::<AutoModerationRule>("MLSpamRuleResponse");
    r.object::<AutoModerationRule>("MentionSpamRuleResponse");
    r.object::<AutoModerationRule>("UserProfileRuleResponse");
    r.object::<CreateAutoModerationRule>("DefaultKeywordListUpsertRequest");
    r.object::<CreateAutoModerationRule>("KeywordUpsertRequest");
    r.object::<CreateAutoModerationRule>("MLSpamUpsertRequest");
    r.object::<CreateAutoModerationRule>("MentionSpamUpsertRequest");
    r.object::<CreateAutoModerationRule>("UserProfileUpsertRequest");
    r.object::<EditAutoModerationRule>("DefaultKeywordListUpsertRequestPartial");
    r.object::<EditAutoModerationRule>("KeywordUpsertRequestPartial");
    r.object::<EditAutoModerationRule>("MLSpamUpsertRequestPartial");
    r.object::<EditAutoModerationRule>("MentionSpamUpsertRequestPartial");
    r.object::<EditAutoModerationRule>("UserProfileUpsertRequestPartial");
    for name in [
        "DefaultKeywordListTriggerMetadata",
        "DefaultKeywordListTriggerMetadataResponse",
        "KeywordTriggerMetadata",
        "KeywordTriggerMetadataResponse",
        "MLSpamTriggerMetadata",
        "MLSpamTriggerMetadataResponse",
        "MentionSpamTriggerMetadata",
        "MentionSpamTriggerMetadataResponse",
        "UserProfileMetadata",
        "UserProfileMetadataResponse",
    ] {
        r.object::<AutoModerationTriggerMetadata>(name);
    }
    for name in [
        "BlockMessageAction",
        "BlockMessageActionResponse",
        "FlagToChannelAction",
        "FlagToChannelActionResponse",
        "QuarantineUserAction",
        "QuarantineUserActionResponse",
        "UserCommunicationDisabledAction",
        "UserCommunicationDisabledActionResponse",
    ] {
        r.object::<AutoModerationAction>(name);
    }
    for name in [
        "BlockMessageActionMetadata",
        "BlockMessageActionMetadataResponse",
        "FlagToChannelActionMetadata",
        "FlagToChannelActionMetadataResponse",
        "QuarantineUserActionMetadata",
        "QuarantineUserActionMetadataResponse",
        "UserCommunicationDisabledActionMetadata",
        "UserCommunicationDisabledActionMetadataResponse",
    ] {
        r.object::<AutoModerationActionMetadata>(name);
    }
    r.enumeration::<AutoModerationActionType>("AutomodActionType");
    r.enumeration::<AutoModerationEventType>("AutomodEventType");
    r.enumeration::<AutoModerationKeywordPreset>("AutomodKeywordPresetType");
    r.enumeration::<AutoModerationTriggerType>("AutomodTriggerType");

    // イベント (開催場所の種類ごとの型を 1 つの型で。作る・変えるも)
    r.object::<ScheduledEvent>("ScheduledEventResponse");
    r.object::<ScheduledEvent>("ExternalScheduledEventResponse");
    r.object::<ScheduledEvent>("StageScheduledEventResponse");
    r.object::<ScheduledEvent>("VoiceScheduledEventResponse");
    r.object::<CreateScheduledEvent>("ExternalScheduledEventCreateRequest");
    r.object::<CreateScheduledEvent>("StageScheduledEventCreateRequest");
    r.object::<CreateScheduledEvent>("VoiceScheduledEventCreateRequest");
    r.object::<EditScheduledEvent>("ExternalScheduledEventPatchRequestPartial");
    r.object::<EditScheduledEvent>("StageScheduledEventPatchRequestPartial");
    r.object::<EditScheduledEvent>("VoiceScheduledEventPatchRequestPartial");
    for name in [
        "EntityMetadataExternal",
        "EntityMetadataExternalResponse",
        "EntityMetadataStageInstance",
        "EntityMetadataStageInstanceResponse",
        "EntityMetadataVoice",
        "EntityMetadataVoiceResponse",
    ] {
        r.object::<ScheduledEventEntityMetadata>(name);
    }
    r.enumeration::<ScheduledEventEntityType>("GuildScheduledEventEntityTypes");
    r.enumeration::<ScheduledEventPrivacyLevel>("GuildScheduledEventPrivacyLevels");
    r.enumeration::<ScheduledEventStatus>("GuildScheduledEventStatuses");
    // 繰り返し (受け取る形と送る形で同じ型)
    r.object::<RecurrenceRule>("RecurrenceRule");
    r.object::<RecurrenceRule>("RecurrenceRuleResponse");
    r.object::<RecurrenceNWeekday>("ByNWeekday");
    r.object::<RecurrenceNWeekday>("ByNWeekdayResponse");
    r.enumeration::<RecurrenceFrequency>("RecurrenceRuleFrequencies");
    r.enumeration::<RecurrenceMonth>("RecurrenceRuleMonths");
    r.enumeration::<RecurrenceWeekday>("RecurrenceRuleWeekdays");
    // 繰り返すイベントの回ごとの例外
    r.object::<ScheduledEventException>("GuildScheduledEventExceptionResponse");
    r.object::<CreateScheduledEventException>("GuildScheduledEventExceptionCreateRequest");
    r.object::<EditScheduledEventException>("GuildScheduledEventExceptionPatchRequestPartial");
    // 興味ありにした人
    r.object::<ScheduledEventUser>("ScheduledEventUserResponse");
    r.enumeration::<ScheduledEventRsvp>("GuildScheduledEventUserResponses");
    r.object::<ScheduledEventUserCounts>("ScheduledEventUserCountResponse");

    // 連携 (種類ごとの型と、監査ログの一部の項目だけの型を 1 つの型で。アカウントと種類は
    // application の分野の IntegrationAccount / IntegrationType、アプリは Application)
    r.object::<Integration>("DiscordIntegrationResponse");
    r.object::<Integration>("ExternalConnectionIntegrationResponse");
    r.object::<Integration>("GuildSubscriptionIntegrationResponse");
    r.object::<Integration>("PartialDiscordIntegrationResponse");
    r.object::<Integration>("PartialExternalConnectionIntegrationResponse");
    r.object::<Integration>("PartialGuildSubscriptionIntegrationResponse");
    r.object::<Application>("IntegrationApplicationResponse");
    r.enumeration::<IntegrationExpireBehavior>("IntegrationExpireBehaviorTypes");
    r.enumeration::<IntegrationExpireGracePeriod>("IntegrationExpireGracePeriodTypes");

    // 招待 (サーバー・グループ DM・フレンドの招待を 1 つの型で。作るのも)
    r.object::<Invite>("GuildInviteResponse");
    r.object::<Invite>("GroupDMInviteResponse");
    r.object::<Invite>("FriendInviteResponse");
    r.object::<InviteGuild>("InviteGuildResponse");
    r.object::<InviteChannel>("InviteChannelResponse");
    r.object::<InviteChannelRecipient>("InviteChannelRecipientResponse");
    r.object::<InviteRole>("InviteGuildRoleResponse");
    r.object::<Application>("InviteApplicationResponse");
    r.enumeration::<InviteType>("InviteTypes");
    r.enumeration::<InviteTargetType>("InviteTargetTypes");
    r.object::<CreateInvite>("CreateGuildInviteRequest");
    r.object::<CreateInvite>("CreateGroupDMInviteRequest");
    r.object::<TargetUsersJobStatus>("TargetUsersJobStatusResponse");
    r.enumeration::<TargetUsersJobStatusType>("TargetUsersJobStatusTypes");
    r.object::<VanityUrl>("VanityURLResponse");
    r.object::<VanityUrlError>("VanityURLErrorResponse");

    // Webhook (種類ごとの型を 1 つの型で)
    r.object::<Webhook>("GuildIncomingWebhookResponse");
    r.object::<Webhook>("ChannelFollowerWebhookResponse");
    r.object::<Webhook>("ApplicationIncomingWebhookResponse");
    r.enumeration::<WebhookType>("WebhookTypes");
    r.object::<WebhookSourceGuild>("WebhookSourceGuildResponse");
    r.object::<WebhookSourceChannel>("WebhookSourceChannelResponse");
    r.object::<FollowedChannel>("ChannelFollowerResponse");
    // 送る (メッセージの中身は CreateMessage を埋め込む)。送ったものの編集は EditMessage
    r.object::<ExecuteWebhook>("IncomingWebhookRequestPartial");
    r.object::<EditMessage>("IncomingWebhookUpdateRequestPartial");
    // Slack・GitHub と同じ形で送る
    r.object::<SlackWebhook>("SlackWebhook");
    r.object::<SlackAttachment>("WebhookSlackEmbed");
    r.object::<SlackAttachmentField>("WebhookSlackEmbedField");
    r.object::<GithubWebhook>("GithubWebhook");
    r.object::<GithubAuthor>("GithubAuthor");
    r.object::<GithubCheckApp>("GithubCheckApp");
    r.object::<GithubCheckPullRequest>("GithubCheckPullRequest");
    r.object::<GithubCheckRun>("GithubCheckRun");
    r.object::<GithubCheckRunOutput>("GithubCheckRunOutput");
    r.object::<GithubCheckSuite>("GithubCheckSuite");
    r.object::<GithubComment>("GithubComment");
    r.object::<GithubCommit>("GithubCommit");
    r.object::<GithubDiscussion>("GithubDiscussion");
    r.object::<GithubIssue>("GithubIssue");
    r.object::<GithubRelease>("GithubRelease");
    r.object::<GithubRepository>("GithubRepository");
    r.object::<GithubReview>("GithubReview");
    r.object::<GithubUser>("GithubUser");

    // BAN・一括削除・招待や DM を止める操作
    r.object::<Ban>("GuildBanResponse");
    r.object::<CreateBan>("BanUserFromGuildRequest");
    r.object::<BulkBan>("BulkBanUsersRequest");
    r.object::<BulkBanResult>("BulkBanUsersResponse");
    r.object::<PruneCount>("GuildPruneResponse");
    r.object::<BeginPrune>("PruneGuildRequest");
    r.object::<UpdateIncidentActions>("GuildIncidentActionsRequest");

    // ウィジェット
    r.object::<WidgetSettings>("WidgetSettingsResponse");
    r.object::<Widget>("WidgetResponse");
    r.object::<WidgetChannel>("WidgetChannel");
    r.object::<WidgetMember>("WidgetMember");
    r.object::<WidgetActivity>("WidgetActivity");
    r.enumeration::<WidgetDiscriminator>("WidgetUserDiscriminator");
    r.enumeration::<WidgetStyle>("WidgetImageStyles");

    // ようこそ画面 (チャンネルは受け取る形と送る形で同じ型)
    r.object::<WelcomeScreen>("GuildWelcomeScreenResponse");
    r.object::<WelcomeScreenChannel>("GuildWelcomeScreenChannelResponse");
    r.object::<WelcomeScreenChannel>("GuildWelcomeChannel");
    r.object::<EditWelcomeScreen>("WelcomeScreenPatchRequestPartial");
    // 新しいメンバー向けのホーム
    r.object::<GuildHomeSettings>("GuildHomeSettingsResponse");
    r.object::<WelcomeMessage>("WelcomeMessageResponse");
    r.object::<NewMemberAction>("NewMemberActionResponse");
    r.enumeration::<NewMemberActionType>("NewMemberActionType");
    r.object::<ResourceChannel>("ResourceChannelResponse");

    // オンボーディング (質問と選択肢は受け取る形と送る形で同じ型)
    r.object::<Onboarding>("GuildOnboardingResponse");
    r.object::<Onboarding>("UserGuildOnboardingResponse");
    r.object::<EditOnboarding>("UpdateGuildOnboardingRequest");
    r.object::<OnboardingPrompt>("OnboardingPromptResponse");
    r.object::<OnboardingPrompt>("UpdateOnboardingPromptRequest");
    r.object::<OnboardingPromptOption>("OnboardingPromptOptionResponse");
    r.object::<OnboardingPromptOption>("OnboardingPromptOptionRequest");
    r.enumeration::<OnboardingMode>("GuildOnboardingMode");
    r.enumeration::<OnboardingPromptType>("OnboardingPromptType");

    // 参加申請と参加の前の質問 (質問の種類ごとの型を 1 つの型で)
    r.object::<JoinRequest>("GuildJoinRequestResponse");
    r.object::<JoinRequests>("GuildJoinRequestsListResponse");
    r.enumeration::<JoinRequestStatus>("GuildJoinRequestApplicationStatus");
    r.object::<VerificationFormField>("MultipleChoiceFormFieldResponse");
    r.object::<VerificationFormField>("ParagraphFormFieldResponse");
    r.object::<VerificationFormField>("TermsFormFieldResponse");
    r.object::<VerificationFormField>("TextInputFormFieldResponse");
    r.enumeration::<VerificationFormFieldType>("GuildMemberVerificationFormFieldType");

    // テンプレート
    r.object::<GuildTemplate>("GuildTemplateResponse");
    r.object::<TemplateGuild>("GuildTemplateSnapshotResponse");
    r.object::<TemplateRole>("GuildTemplateRoleResponse");
    r.object::<RoleColors>("GuildTemplateRoleColorsResponse");
    r.object::<TemplateChannel>("GuildTemplateChannelResponse");
    r.object::<TemplateForumTag>("GuildTemplateChannelTags");

    // サウンドボード
    r.object::<SoundboardSound>("SoundboardSoundResponse");
    r.object::<SoundboardSounds>("ListGuildSoundboardSoundsResponse");
    r.object::<CreateSoundboardSound>("SoundboardCreateRequest");
    r.object::<EditSoundboardSound>("SoundboardPatchRequestPartial");
    r.object::<SendSoundboardSound>("SoundboardSoundSendRequest");

    // ステージ・ボイスのリージョン
    r.object::<StageInstance>("StageInstanceResponse");
    r.enumeration::<StagePrivacyLevel>("StageInstancesPrivacyLevels");
    r.object::<VoiceRegion>("VoiceRegionResponse");

    // Gateway の Dispatch のイベント名 (仕様ではどこからも参照されていない列挙。
    // 型は gateway.rs に置いた)
    r.enumeration::<DispatchEventName>("ActionTypes");
}
