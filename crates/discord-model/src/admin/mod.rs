//! サーバーの管理まわりの型。
//!
//! - `audit_log`: 監査ログ。
//! - `auto_moderation`: 自動モデレーション。
//! - `ban`: BAN・メンバーの一括削除・招待や DM を止める操作。
//! - `integration`: サーバーの連携。
//! - `invite`: 招待とバニティ URL。
//! - `join_request`: サーバーへの参加申請と、参加の前に答える質問。
//! - `onboarding`: オンボーディング。
//! - `scheduled_event`: サーバーのイベント。
//! - `soundboard`: サウンドボード。
//! - `stage`: ステージのインスタンス。
//! - `template`: サーバーのテンプレート。
//! - `voice_region`: ボイスのリージョン。
//! - `webhook`: Webhook。
//! - `webhook_compat`: Slack・GitHub と同じ形で Webhook に送る本文。
//! - `welcome`: ようこそ画面と、新しいメンバー向けのホームの設定。
//! - `widget`: サーバーのウィジェット。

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
