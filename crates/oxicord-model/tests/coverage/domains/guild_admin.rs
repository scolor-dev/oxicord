//! Domain: `guild_admin` (audit logs, auto moderation, scheduled events, integrations, invites,
//! webhooks, bans, widgets, welcome screens, onboarding, templates, soundboard, stages and so on)

use oxicord_model::*;

use crate::registry::Registry;

pub fn register(r: &mut Registry) {
    // Audit logs
    r.object::<AuditLog>("GuildAuditLogResponse");
    r.object::<AuditLogEntry>("AuditLogEntryResponse");
    r.object::<AuditLogChange>("AuditLogObjectChangeResponse");
    r.enumeration::<AuditLogEvent>("AuditLogActionTypes");

    // Auto moderation (the per-trigger-kind rule types in one type; trigger metadata and actions
    // too)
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

    // Scheduled events (the per-entity-kind types in one type; creating and editing too)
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
    // Recurrence (the same type for the received and sent shapes)
    r.object::<RecurrenceRule>("RecurrenceRule");
    r.object::<RecurrenceRule>("RecurrenceRuleResponse");
    r.object::<RecurrenceNWeekday>("ByNWeekday");
    r.object::<RecurrenceNWeekday>("ByNWeekdayResponse");
    r.enumeration::<RecurrenceFrequency>("RecurrenceRuleFrequencies");
    r.enumeration::<RecurrenceMonth>("RecurrenceRuleMonths");
    r.enumeration::<RecurrenceWeekday>("RecurrenceRuleWeekdays");
    // Per-occurrence exceptions of recurring events
    r.object::<ScheduledEventException>("GuildScheduledEventExceptionResponse");
    r.object::<CreateScheduledEventException>("GuildScheduledEventExceptionCreateRequest");
    r.object::<EditScheduledEventException>("GuildScheduledEventExceptionPatchRequestPartial");
    // Users who marked themselves interested
    r.object::<ScheduledEventUser>("ScheduledEventUserResponse");
    r.enumeration::<ScheduledEventRsvp>("GuildScheduledEventUserResponses");
    r.object::<ScheduledEventUserCounts>("ScheduledEventUserCountResponse");

    // Integrations (the per-kind types and the partial audit log type in one type; the account
    // and kind are IntegrationAccount / IntegrationType from the application domain, the app is
    // Application)
    r.object::<Integration>("DiscordIntegrationResponse");
    r.object::<Integration>("ExternalConnectionIntegrationResponse");
    r.object::<Integration>("GuildSubscriptionIntegrationResponse");
    r.object::<Integration>("PartialDiscordIntegrationResponse");
    r.object::<Integration>("PartialExternalConnectionIntegrationResponse");
    r.object::<Integration>("PartialGuildSubscriptionIntegrationResponse");
    r.object::<Application>("IntegrationApplicationResponse");
    r.enumeration::<IntegrationExpireBehavior>("IntegrationExpireBehaviorTypes");
    r.enumeration::<IntegrationExpireGracePeriod>("IntegrationExpireGracePeriodTypes");

    // Invites (guild, group DM and friend invites in one type; creating too)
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

    // Webhooks (the per-kind types in one type)
    r.object::<Webhook>("GuildIncomingWebhookResponse");
    r.object::<Webhook>("ChannelFollowerWebhookResponse");
    r.object::<Webhook>("ApplicationIncomingWebhookResponse");
    r.enumeration::<WebhookType>("WebhookTypes");
    r.object::<WebhookSourceGuild>("WebhookSourceGuildResponse");
    r.object::<WebhookSourceChannel>("WebhookSourceChannelResponse");
    r.object::<FollowedChannel>("ChannelFollowerResponse");
    // Executing (the message content embeds CreateMessage). Editing what was sent uses EditMessage
    r.object::<ExecuteWebhook>("IncomingWebhookRequestPartial");
    r.object::<EditMessage>("IncomingWebhookUpdateRequestPartial");
    // Executing in the Slack- and GitHub-compatible shapes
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

    // Bans, bulk deletion, and pausing invites and DMs
    r.object::<Ban>("GuildBanResponse");
    r.object::<CreateBan>("BanUserFromGuildRequest");
    r.object::<BulkBan>("BulkBanUsersRequest");
    r.object::<BulkBanResult>("BulkBanUsersResponse");
    r.object::<PruneCount>("GuildPruneResponse");
    r.object::<BeginPrune>("PruneGuildRequest");
    r.object::<UpdateIncidentActions>("GuildIncidentActionsRequest");

    // Widgets
    r.object::<WidgetSettings>("WidgetSettingsResponse");
    r.object::<Widget>("WidgetResponse");
    r.object::<WidgetChannel>("WidgetChannel");
    r.object::<WidgetMember>("WidgetMember");
    r.object::<WidgetActivity>("WidgetActivity");
    r.enumeration::<WidgetDiscriminator>("WidgetUserDiscriminator");
    r.enumeration::<WidgetStyle>("WidgetImageStyles");

    // Welcome screens (channels use the same type for the received and sent shapes)
    r.object::<WelcomeScreen>("GuildWelcomeScreenResponse");
    r.object::<WelcomeScreenChannel>("GuildWelcomeScreenChannelResponse");
    r.object::<WelcomeScreenChannel>("GuildWelcomeChannel");
    r.object::<EditWelcomeScreen>("WelcomeScreenPatchRequestPartial");
    // The new member home
    r.object::<GuildHomeSettings>("GuildHomeSettingsResponse");
    r.object::<WelcomeMessage>("WelcomeMessageResponse");
    r.object::<NewMemberAction>("NewMemberActionResponse");
    r.enumeration::<NewMemberActionType>("NewMemberActionType");
    r.object::<ResourceChannel>("ResourceChannelResponse");

    // Onboarding (prompts and options use the same type for the received and sent shapes)
    r.object::<Onboarding>("GuildOnboardingResponse");
    r.object::<Onboarding>("UserGuildOnboardingResponse");
    r.object::<EditOnboarding>("UpdateGuildOnboardingRequest");
    r.object::<OnboardingPrompt>("OnboardingPromptResponse");
    r.object::<OnboardingPrompt>("UpdateOnboardingPromptRequest");
    r.object::<OnboardingPromptOption>("OnboardingPromptOptionResponse");
    r.object::<OnboardingPromptOption>("OnboardingPromptOptionRequest");
    r.enumeration::<OnboardingMode>("GuildOnboardingMode");
    r.enumeration::<OnboardingPromptType>("OnboardingPromptType");

    // Join requests and pre-join questions (the per-question-kind types in one type)
    r.object::<JoinRequest>("GuildJoinRequestResponse");
    r.object::<JoinRequests>("GuildJoinRequestsListResponse");
    r.enumeration::<JoinRequestStatus>("GuildJoinRequestApplicationStatus");
    r.object::<VerificationFormField>("MultipleChoiceFormFieldResponse");
    r.object::<VerificationFormField>("ParagraphFormFieldResponse");
    r.object::<VerificationFormField>("TermsFormFieldResponse");
    r.object::<VerificationFormField>("TextInputFormFieldResponse");
    r.enumeration::<VerificationFormFieldType>("GuildMemberVerificationFormFieldType");

    // Templates
    r.object::<GuildTemplate>("GuildTemplateResponse");
    r.object::<TemplateGuild>("GuildTemplateSnapshotResponse");
    r.object::<TemplateRole>("GuildTemplateRoleResponse");
    r.object::<RoleColors>("GuildTemplateRoleColorsResponse");
    r.object::<TemplateChannel>("GuildTemplateChannelResponse");
    r.object::<TemplateForumTag>("GuildTemplateChannelTags");

    // Soundboard
    r.object::<SoundboardSound>("SoundboardSoundResponse");
    r.object::<SoundboardSounds>("ListGuildSoundboardSoundsResponse");
    r.object::<CreateSoundboardSound>("SoundboardCreateRequest");
    r.object::<EditSoundboardSound>("SoundboardPatchRequestPartial");
    r.object::<SendSoundboardSound>("SoundboardSoundSendRequest");

    // Stages and voice regions
    r.object::<StageInstance>("StageInstanceResponse");
    r.enumeration::<StagePrivacyLevel>("StageInstancesPrivacyLevels");
    r.object::<VoiceRegion>("VoiceRegionResponse");

    // Gateway Dispatch event names (an enum the spec references from nowhere;
    // the type lives in gateway.rs)
    r.enumeration::<DispatchEventName>("ActionTypes");
}
