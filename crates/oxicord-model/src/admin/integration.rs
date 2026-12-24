//! Server integrations (Integration in developers/resources/guild.mdx).

use serde::{Deserialize, Serialize};

use crate::{
    Application, ApplicationId, GuildId, IntegrationAccount, IntegrationId, IntegrationType,
    OAuth2Scope, RoleId, Timestamp, User,
};

/// A server integration (`GET /guilds/{id}/integrations`, and the audit log's `integrations`).
///
/// The spec has separate types per kind (Discord application, external service, server subscription)
/// plus one with only some fields for the audit log, but they are combined into one type.
/// Fields that do not apply to a kind are `None`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Integration {
    pub id: IntegrationId,
    #[serde(rename = "type")]
    pub kind: IntegrationType,
    pub name: Option<String>,
    /// The integration's account.
    pub account: IntegrationAccount,
    /// Whether it is enabled (absent in the audit log).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub enabled: Option<bool>,
    /// The integrated application (for Discord applications).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub application: Option<Application>,
    /// The integrated application (in the audit log, for Discord applications).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub application_id: Option<ApplicationId>,
    /// The scopes the application was authorized for (for Discord applications).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub scopes: Vec<OAuth2Scope>,
    /// The user who added the integration (may be absent for old integrations).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub user: Option<User>,
    /// Whether it is syncing (for external services).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub syncing: Option<bool>,
    /// The role given to subscribers (for external services).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub role_id: Option<RoleId>,
    /// Whether emojis are synced (for Twitch).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub enable_emoticons: Option<bool>,
    /// What happens to users whose subscription expires (for external services).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub expire_behavior: Option<IntegrationExpireBehavior>,
    /// The grace period between a subscription expiring and the action (for external services).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub expire_grace_period: Option<IntegrationExpireGracePeriod>,
    /// When it was last synced (for external services).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub synced_at: Option<Timestamp>,
    /// The number of subscribers (for external services).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subscriber_count: Option<u32>,
    /// Whether it was revoked (for external services).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub revoked: Option<bool>,
    /// The server (only in the Gateway's `INTEGRATION_CREATE` / `INTEGRATION_UPDATE`.
    /// Only in the official docs).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub guild_id: Option<GuildId>,
}

int_enum! {
    /// What happens to users whose subscription expires.
    pub enum IntegrationExpireBehavior: u8 {
        /// Removes the role.
        RemoveRole = 0,
        /// Kicks the user.
        Kick = 1,
    }
}

int_enum! {
    /// The grace period between a subscription expiring and the action (in days).
    pub enum IntegrationExpireGracePeriod: u8 {
        OneDay = 1,
        ThreeDays = 3,
        SevenDays = 7,
        FourteenDays = 14,
        ThirtyDays = 30,
    }
}
