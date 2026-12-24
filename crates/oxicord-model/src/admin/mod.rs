//! Types for server administration.
//!
//! - `audit_log`: audit logs.
//! - `auto_moderation`: auto moderation.
//! - `ban`: bans, guild prune, and pausing invites and DMs.
//! - `integration`: server integrations.
//! - `invite`: invites and vanity URLs.
//! - `join_request`: requests to join a server and the questions answered before joining.
//! - `onboarding`: onboarding.
//! - `scheduled_event`: server scheduled events.
//! - `soundboard`: the soundboard.
//! - `stage`: stage instances.
//! - `template`: server templates.
//! - `voice_region`: voice regions.
//! - `webhook`: webhooks.
//! - `webhook_compat`: bodies sent to a webhook in the same shape as Slack and GitHub.
//! - `welcome`: the welcome screen and the home settings for new members.
//! - `widget`: server widgets.

mod audit_log;
mod auto_moderation;
mod ban;
mod integration;
mod invite;
mod join_request;
mod onboarding;
mod scheduled_event;
mod soundboard;
mod stage;
mod template;
mod voice_region;
mod webhook;
mod webhook_compat;
mod welcome;
mod widget;

pub use audit_log::{AuditLog, AuditLogChange, AuditLogEntry, AuditLogEvent, AuditLogOptions};
pub use auto_moderation::{
    AutoModerationAction, AutoModerationActionExecution, AutoModerationActionMetadata,
    AutoModerationActionType, AutoModerationEventType, AutoModerationKeywordPreset,
    AutoModerationRule, AutoModerationTriggerMetadata, AutoModerationTriggerType,
    CreateAutoModerationRule, EditAutoModerationRule,
};
pub use ban::{
    Ban, BeginPrune, BulkBan, BulkBanResult, CreateBan, PruneCount, UpdateIncidentActions,
};
pub use integration::{Integration, IntegrationExpireBehavior, IntegrationExpireGracePeriod};
pub use invite::{
    CreateInvite, Invite, InviteChannel, InviteChannelRecipient, InviteFlags, InviteGuild,
    InviteRole, InviteStageInstance, InviteTargetType, InviteTargetUsers, InviteType,
    TargetUsersJobStatus, TargetUsersJobStatusType, VanityUrl, VanityUrlError,
};
pub use join_request::{
    ActionJoinRequest, JoinRequest, JoinRequestStatus, JoinRequests, VerificationFormField,
    VerificationFormFieldType, VerificationFormResponse,
};
pub use onboarding::{
    EditOnboarding, Onboarding, OnboardingMode, OnboardingPrompt, OnboardingPromptOption,
    OnboardingPromptType,
};
pub use scheduled_event::{
    CreateScheduledEvent, CreateScheduledEventException, EditScheduledEvent,
    EditScheduledEventException, RecurrenceFrequency, RecurrenceMonth, RecurrenceNWeekday,
    RecurrenceRule, RecurrenceWeekday, ScheduledEvent, ScheduledEventEntityMetadata,
    ScheduledEventEntityType, ScheduledEventException, ScheduledEventPrivacyLevel,
    ScheduledEventRsvp, ScheduledEventStatus, ScheduledEventUser, ScheduledEventUserCounts,
};
pub use soundboard::{
    CreateSoundboardSound, EditSoundboardSound, SendSoundboardSound, SoundboardSound,
    SoundboardSounds,
};
pub use stage::{CreateStageInstance, EditStageInstance, StageInstance, StagePrivacyLevel};
pub use template::{
    CreateGuildTemplate, EditGuildTemplate, GuildTemplate, TemplateChannel, TemplateForumTag,
    TemplateGuild, TemplateRole,
};
pub use voice_region::VoiceRegion;
pub use webhook::{
    CreateWebhook, EditWebhook, ExecuteWebhook, FollowChannel, FollowedChannel, Webhook,
    WebhookSourceChannel, WebhookSourceGuild, WebhookToken, WebhookType,
};
pub use webhook_compat::{
    GithubAuthor, GithubCheckApp, GithubCheckPullRequest, GithubCheckRun, GithubCheckRunOutput,
    GithubCheckSuite, GithubComment, GithubCommit, GithubDiscussion, GithubIssue, GithubRelease,
    GithubRepository, GithubReview, GithubUser, GithubWebhook, SlackAttachment,
    SlackAttachmentField, SlackWebhook,
};
pub use welcome::{
    EditWelcomeScreen, GuildHomeSettings, NewMemberAction, NewMemberActionType, ResourceChannel,
    WelcomeMessage, WelcomeScreen, WelcomeScreenChannel,
};
pub use widget::{
    EditWidgetSettings, Widget, WidgetActivity, WidgetChannel, WidgetDiscriminator, WidgetMember,
    WidgetSettings, WidgetStyle,
};

#[cfg(test)]
mod tests;
