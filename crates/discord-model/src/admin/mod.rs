//! サーバーの管理まわり (監査ログ・自動モデレーション・イベント・連携・招待・Webhook・BAN・ウィジェット・ようこそ画面・オンボーディング・テンプレート・サウンドボード・ステージなど)。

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

#[cfg(test)]
mod tests;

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

/// ID の一覧を、配列とカンマ区切りの文字列のどちらでも読む。
///
/// 仕様では `include_roles` (メンバーの一括削除) や `role_ids` (招待) が、ID の配列のほかに
/// カンマ区切りの文字列 (`multipart/form-data` で送るとき) も取る。書き出すときは配列にする。
/// `#[serde(default, with = "crate::admin::id_list")]` で使う。
pub(crate) mod id_list {
    use std::fmt;
    use std::marker::PhantomData;

    use serde::de::{self, SeqAccess, Visitor};
    use serde::{Deserializer, Serialize, Serializer};

    use crate::id::Id;

    #[allow(clippy::ref_option)]
    pub fn serialize<S: Serializer, T>(
        value: &Option<Vec<Id<T>>>,
        serializer: S,
    ) -> Result<S::Ok, S::Error> {
        value.serialize(serializer)
    }

    pub fn deserialize<'de, D: Deserializer<'de>, T>(
        deserializer: D,
    ) -> Result<Option<Vec<Id<T>>>, D::Error> {
        struct IdsVisitor<T>(PhantomData<fn() -> T>);

        impl<'de, T> Visitor<'de> for IdsVisitor<T> {
            type Value = Option<Vec<Id<T>>>;

            fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str("an array of snowflakes or a comma-separated string")
            }

            fn visit_none<E: de::Error>(self) -> Result<Self::Value, E> {
                Ok(None)
            }

            fn visit_unit<E: de::Error>(self) -> Result<Self::Value, E> {
                Ok(None)
            }

            fn visit_str<E: de::Error>(self, v: &str) -> Result<Self::Value, E> {
                v.split(',')
                    .map(str::trim)
                    .filter(|s| !s.is_empty())
                    .map(|s| s.parse().map_err(E::custom))
                    .collect::<Result<Vec<_>, _>>()
                    .map(Some)
            }

            fn visit_seq<A: SeqAccess<'de>>(self, mut seq: A) -> Result<Self::Value, A::Error> {
                let mut out = Vec::new();
                while let Some(id) = seq.next_element()? {
                    out.push(id);
                }
                Ok(Some(out))
            }
        }

        deserializer.deserialize_any(IdsVisitor(PhantomData))
    }
}

/// 配列の中の null を読み飛ばす (仕様で要素に null を許す配列に使う)。
pub(crate) fn skip_nulls<'de, D, T>(deserializer: D) -> Result<Vec<T>, D::Error>
where
    D: serde::Deserializer<'de>,
    T: serde::Deserialize<'de>,
{
    let items: Option<Vec<Option<T>>> = serde::Deserialize::deserialize(deserializer)?;
    Ok(items.unwrap_or_default().into_iter().flatten().collect())
}
