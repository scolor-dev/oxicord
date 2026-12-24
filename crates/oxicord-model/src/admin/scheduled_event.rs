//! Server scheduled events (developers/resources/guild-scheduled-event.mdx).
//!
//! The spec has separate types per entity type (external, stage, voice), but they differ only in
//! the contents of `entity_metadata`, so they are combined into one type.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::{
    ChannelId, GenericId, GuildId, Member, Nullable, ScheduledEventExceptionId, ScheduledEventId,
    Timestamp, User, UserId,
};

/// A server scheduled event.
///
/// Delivered by `GET /guilds/{id}/scheduled-events` and similar endpoints, an invite's `guild_scheduled_event`,
/// the audit log, and the Gateway's `GUILD_SCHEDULED_EVENT_*`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ScheduledEvent {
    pub id: ScheduledEventId,
    pub guild_id: GuildId,
    /// The channel where it takes place (null for `EXTERNAL`).
    pub channel_id: Option<ChannelId>,
    /// The creator (null for events created before 2021-10-25).
    pub creator_id: Option<UserId>,
    /// The name (1-100 characters).
    pub name: String,
    /// The description (1-1000 characters).
    pub description: Option<String>,
    pub scheduled_start_time: Timestamp,
    /// When it ends (always present for `EXTERNAL`).
    pub scheduled_end_time: Option<Timestamp>,
    pub privacy_level: ScheduledEventPrivacyLevel,
    pub status: ScheduledEventStatus,
    /// The entity type (where it takes place).
    pub entity_type: ScheduledEventEntityType,
    /// The entity tied to the location (a stage instance and so on).
    pub entity_id: Option<GenericId>,
    /// Information about the location (for `EXTERNAL`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub entity_metadata: Option<ScheduledEventEntityMetadata>,
    /// The creator.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub creator: Option<User>,
    /// The number of users interested (with `with_user_count=true`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub user_count: Option<u32>,
    /// The hash of the cover image.
    pub image: Option<String>,
    /// The recurrence rule.
    pub recurrence_rule: Option<RecurrenceRule>,
    /// The bot's RSVP (only in the spec).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub user_rsvp: Option<ScheduledEventUser>,
    /// Per-occurrence exceptions of a recurring event (only in the spec).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub guild_scheduled_event_exceptions: Vec<ScheduledEventException>,
}

/// Information about the location of an event.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct ScheduledEventEntityMetadata {
    /// The location (1-100 characters; required for `EXTERNAL`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub location: Option<String>,
}

/// The recurrence rule of an event (a subset of the iCalendar RRULE). The same type is used for receiving and sending.
///
/// The following limitations currently apply (System limitations in the official docs).
/// - `count`, `end`, and `by_year_day` cannot be sent.
/// - `by_weekday`, `by_n_weekday`, and `by_month` + `by_month_day` cannot be combined.
/// - `by_weekday` is only for `DAILY` and `WEEKLY`. Only one for `WEEKLY`. Only fixed sets for `DAILY`
///   (Mon-Fri, Tue-Sat, Sun-Thu, Fri-Sat, Sat-Sun, Sun-Mon).
/// - `by_n_weekday` is only for `MONTHLY`, and only one.
/// - `by_month` and `by_month_day` are only for `YEARLY`, and exactly one of each is required.
/// - `interval` can be 2 only for `WEEKLY` (every other week). Otherwise 1.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RecurrenceRule {
    /// When the recurrence starts.
    pub start: Timestamp,
    /// When the recurrence ends (cannot be sent).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub end: Option<Timestamp>,
    pub frequency: RecurrenceFrequency,
    /// The interval (in units of `frequency`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub interval: Option<u32>,
    /// Days of the week (up to 7).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub by_weekday: Option<Vec<RecurrenceWeekday>>,
    /// Days of the week in the n-th week (up to 7).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub by_n_weekday: Option<Vec<RecurrenceNWeekday>>,
    /// Months (up to 12).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub by_month: Option<Vec<RecurrenceMonth>>,
    /// Days of the month (-1-31).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub by_month_day: Option<Vec<i8>>,
    /// Days of the year (-1-365; cannot be sent).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub by_year_day: Option<Vec<i16>>,
    /// The number of occurrences (cannot be sent).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub count: Option<u32>,
}

/// A day of the week in the n-th week.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct RecurrenceNWeekday {
    /// Which week (1-5).
    pub n: u8,
    pub day: RecurrenceWeekday,
}

int_enum! {
    /// The unit of recurrence.
    pub enum RecurrenceFrequency: u8 {
        Yearly = 0,
        Monthly = 1,
        Weekly = 2,
        Daily = 3,
    }
}

int_enum! {
    /// A day of the week.
    pub enum RecurrenceWeekday: u8 {
        Monday = 0,
        Tuesday = 1,
        Wednesday = 2,
        Thursday = 3,
        Friday = 4,
        Saturday = 5,
        Sunday = 6,
    }
}

int_enum! {
    /// A month.
    pub enum RecurrenceMonth: u8 {
        January = 1,
        February = 2,
        March = 3,
        April = 4,
        May = 5,
        June = 6,
        July = 7,
        August = 8,
        September = 9,
        October = 10,
        November = 11,
        December = 12,
    }
}

int_enum! {
    /// Who can see the event.
    pub enum ScheduledEventPrivacyLevel: u8 {
        /// Only server members.
        GuildOnly = 2,
    }
}

int_enum! {
    /// The status of an event. Once it becomes `COMPLETED` or `CANCELED`, it can no longer be changed.
    ///
    /// The only allowed changes are `SCHEDULED` → `ACTIVE` → `COMPLETED` and `SCHEDULED` → `CANCELED`.
    pub enum ScheduledEventStatus: u8 {
        Scheduled = 1,
        Active = 2,
        Completed = 3,
        Canceled = 4,
    }
}

int_enum! {
    /// The entity type of an event (where it takes place).
    pub enum ScheduledEventEntityType: u8 {
        /// None (only in the spec).
        None = 0,
        /// A stage channel.
        StageInstance = 1,
        /// A voice channel.
        Voice = 2,
        /// Outside Discord.
        External = 3,
    }
}

/// A user interested in an event
/// (an element of `GET /guilds/{id}/scheduled-events/{id}/users`, and an event's `user_rsvp`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ScheduledEventUser {
    pub guild_scheduled_event_id: ScheduledEventId,
    /// A specific occurrence of a recurring event (only in the spec).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub guild_scheduled_event_exception_id: Option<ScheduledEventExceptionId>,
    pub user_id: UserId,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub user: Option<User>,
    /// The member information (with `with_member=true`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub member: Option<Member>,
    /// Whether the user is interested (only in the spec).
    pub response: ScheduledEventRsvp,
}

int_enum! {
    /// An RSVP to an event (only in the spec).
    pub enum ScheduledEventRsvp: u8 {
        /// Not interested.
        Uninterested = 0,
        /// Interested.
        Interested = 1,
    }
}

/// The number of interested users (`GET /guilds/{id}/scheduled-events/{id}/users/counts`; only in the spec).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ScheduledEventUserCounts {
    /// The count for the whole event.
    pub guild_scheduled_event_count: u32,
    /// The counts per occurrence.
    #[serde(default)]
    pub guild_scheduled_event_exception_counts: BTreeMap<ScheduledEventExceptionId, u32>,
}

/// A change to or cancellation of one occurrence of a recurring event (only in the spec).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ScheduledEventException {
    pub event_id: ScheduledEventId,
    pub event_exception_id: ScheduledEventExceptionId,
    /// When this occurrence starts.
    pub scheduled_start_time: Option<Timestamp>,
    /// When this occurrence ends.
    pub scheduled_end_time: Option<Timestamp>,
    /// Whether this occurrence is canceled.
    pub is_canceled: bool,
}

/// Changes or cancels one occurrence of a recurring event
/// (`POST /guilds/{id}/scheduled-events/{id}/exceptions`; only in the spec).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CreateScheduledEventException {
    /// Which occurrence (its original start time).
    pub original_scheduled_start_time: Timestamp,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub scheduled_start_time: Option<Timestamp>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub scheduled_end_time: Option<Timestamp>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_canceled: Option<bool>,
}

/// Edits the exception for one occurrence of a recurring event
/// (`PATCH /guilds/{id}/scheduled-events/{id}/exceptions/{id}`; only in the spec).
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct EditScheduledEventException {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub scheduled_start_time: Option<Timestamp>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub scheduled_end_time: Option<Timestamp>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_canceled: Option<bool>,
}

/// Creates an event (`POST /guilds/{id}/scheduled-events`).
///
/// Rules per entity type:
///
/// | `entity_type` | `channel_id` | `entity_metadata` | `scheduled_end_time` |
/// |-|-|-|-|
/// | `STAGE_INSTANCE` | required | not set | optional |
/// | `VOICE` | required | not set | optional |
/// | `EXTERNAL` | not set | `location` required | required |
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CreateScheduledEvent {
    /// The name (up to 100 characters).
    pub name: String,
    pub privacy_level: ScheduledEventPrivacyLevel,
    pub scheduled_start_time: Timestamp,
    pub entity_type: ScheduledEventEntityType,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub channel_id: Option<ChannelId>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub entity_metadata: Option<ScheduledEventEntityMetadata>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub scheduled_end_time: Option<Timestamp>,
    /// The description (up to 1000 characters).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// The cover image (a data URI).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub image: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub recurrence_rule: Option<RecurrenceRule>,
}

/// Edits an event (`PATCH /guilds/{id}/scheduled-events/{id}`). Fields not set stay unchanged.
///
/// To start or end it, change `status`. To change it to `EXTERNAL`, set `channel_id` to null,
/// `entity_metadata` to a `location`, and `scheduled_end_time`.
/// `entity_metadata` is ignored for events that are not `EXTERNAL`.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct EditScheduledEvent {
    /// The channel where it takes place (null when changing to `EXTERNAL`).
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub channel_id: Nullable<ChannelId>,
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub entity_metadata: Nullable<ScheduledEventEntityMetadata>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub privacy_level: Option<ScheduledEventPrivacyLevel>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub scheduled_start_time: Option<Timestamp>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub scheduled_end_time: Option<Timestamp>,
    /// The description (null clears it).
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub description: Nullable<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub entity_type: Option<ScheduledEventEntityType>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<ScheduledEventStatus>,
    /// The cover image (a data URI; null clears it).
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub image: Nullable<String>,
    /// The recurrence rule (null stops recurrence).
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub recurrence_rule: Nullable<RecurrenceRule>,
}
