//! Bans, guild prune, and pausing invites and DMs (developers/resources/guild.mdx).

use serde::{Deserialize, Serialize};

use crate::{Nullable, RoleId, Timestamp, User, UserId};

/// A ban (`GET /guilds/{id}/bans`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Ban {
    /// The banned user.
    pub user: User,
    /// The reason.
    pub reason: Option<String>,
}

/// Bans a user (`PUT /guilds/{id}/bans/{user_id}`).
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct CreateBan {
    /// How many seconds of messages to delete (0-604800; 0 if omitted).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub delete_message_seconds: Option<u32>,
    /// How many days of messages to delete (0-7; deprecated; use `delete_message_seconds`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub delete_message_days: Option<u8>,
}

/// Bans users in bulk (`POST /guilds/{id}/bulk-ban`).
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct BulkBan {
    /// The users to ban (up to 200).
    pub user_ids: Vec<UserId>,
    /// How many seconds of messages to delete (0-604800; 0 if omitted).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub delete_message_seconds: Option<u32>,
}

/// The result of a bulk ban.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BulkBanResult {
    /// The users that were banned.
    pub banned_users: Vec<UserId>,
    /// The users that could not be banned (including those already banned).
    pub failed_users: Vec<UserId>,
}

/// The guild prune count (`GET` / `POST /guilds/{id}/prune`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct PruneCount {
    /// The number of members to remove (or removed). Null when `compute_prune_count` is `false`.
    pub pruned: Option<u32>,
}

/// Removes inactive members in bulk (`POST /guilds/{id}/prune`).
///
/// When only counting (`GET`), the same fields go in the query.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct BeginPrune {
    /// How many days of inactivity before a member is removed (1-30; 7 if omitted).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub days: Option<u8>,
    /// Whether to return the number removed (`true` if omitted; `false` is recommended for large servers).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub compute_prune_count: Option<bool>,
    /// Roles to include in the prune (up to 100; if omitted, members with roles are not removed).
    /// The spec also accepts a comma-separated string.
    #[serde(
        default,
        with = "crate::serde_helpers::id_list",
        skip_serializing_if = "Option::is_none"
    )]
    pub include_roles: Option<Vec<RoleId>>,
    /// The reason (deprecated; use `X-Audit-Log-Reason`; only in the official docs).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
}

/// Pauses invites and DMs (`PUT /guilds/{id}/incident-actions`). The response is [`IncidentsData`](crate::IncidentsData).
///
/// Both can be set up to 24 hours ahead. Sending null lifts that action.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct UpdateIncidentActions {
    /// When invites become usable again.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub invites_disabled_until: Nullable<Timestamp>,
    /// When DMs become usable again.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub dms_disabled_until: Nullable<Timestamp>,
}
