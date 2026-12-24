//! Guild scheduled events, and their exceptions and users.

use oxicord_model::{
    CreateScheduledEvent, CreateScheduledEventException, EditScheduledEvent,
    EditScheduledEventException, GuildId, ScheduledEvent, ScheduledEventException,
    ScheduledEventExceptionId, ScheduledEventId, ScheduledEventUser, ScheduledEventUserCounts,
    UserId,
};

use crate::route::route;
use crate::{Body, Query, Request, Route};

/// `GET /guilds/{guild_id}/scheduled-events`: Lists the guild's scheduled events.
#[derive(Debug, Clone, Copy)]
pub struct ListGuildScheduledEvents {
    pub guild_id: GuildId,
    /// Whether to include the number of interested users (`user_count`).
    pub with_user_count: Option<bool>,
}

impl ListGuildScheduledEvents {
    #[must_use]
    pub fn new(guild_id: GuildId) -> Self {
        Self {
            guild_id,
            with_user_count: None,
        }
    }
}

optional_setters!(ListGuildScheduledEvents {
    with_user_count: bool,
});

impl Request for ListGuildScheduledEvents {
    type Response = Vec<ScheduledEvent>;

    fn route(&self) -> Route {
        route!(GET "/guilds/{guild_id}/scheduled-events", guild_id = self.guild_id)
    }

    fn query(&self, query: &mut Query) {
        query.push("with_user_count", &self.with_user_count);
    }
}

/// `POST /guilds/{guild_id}/scheduled-events`: Creates a scheduled event (requires
/// `CREATE_EVENTS`).
#[derive(Debug, Clone)]
pub struct CreateGuildScheduledEvent {
    pub guild_id: GuildId,
    pub body: CreateScheduledEvent,
    pub reason: Option<String>,
}

impl CreateGuildScheduledEvent {
    #[must_use]
    pub fn new(guild_id: GuildId, body: CreateScheduledEvent) -> Self {
        Self {
            guild_id,
            body,
            reason: None,
        }
    }
}

audit_log_reason!(CreateGuildScheduledEvent);

impl Request for CreateGuildScheduledEvent {
    type Response = ScheduledEvent;

    fn route(&self) -> Route {
        route!(POST "/guilds/{guild_id}/scheduled-events", guild_id = self.guild_id)
    }

    fn body(&self) -> Result<Body, serde_json::Error> {
        Body::json(&self.body)
    }

    fn audit_log_reason(&self) -> Option<&str> {
        self.reason.as_deref()
    }
}

/// `GET /guilds/{guild_id}/scheduled-events/{guild_scheduled_event_id}`: Gets a scheduled event.
#[derive(Debug, Clone, Copy)]
pub struct GetGuildScheduledEvent {
    pub guild_id: GuildId,
    pub guild_scheduled_event_id: ScheduledEventId,
    /// Whether to include the number of interested users (`user_count`).
    pub with_user_count: Option<bool>,
}

impl GetGuildScheduledEvent {
    #[must_use]
    pub fn new(guild_id: GuildId, guild_scheduled_event_id: ScheduledEventId) -> Self {
        Self {
            guild_id,
            guild_scheduled_event_id,
            with_user_count: None,
        }
    }
}

optional_setters!(GetGuildScheduledEvent {
    with_user_count: bool,
});

impl Request for GetGuildScheduledEvent {
    type Response = ScheduledEvent;

    fn route(&self) -> Route {
        route!(
            GET "/guilds/{guild_id}/scheduled-events/{guild_scheduled_event_id}",
            guild_id = self.guild_id,
            guild_scheduled_event_id = self.guild_scheduled_event_id,
        )
    }

    fn query(&self, query: &mut Query) {
        query.push("with_user_count", &self.with_user_count);
    }
}

/// `PATCH /guilds/{guild_id}/scheduled-events/{guild_scheduled_event_id}`: Updates a
/// scheduled event (also used to start, end, or cancel it).
#[derive(Debug, Clone)]
pub struct UpdateGuildScheduledEvent {
    pub guild_id: GuildId,
    pub guild_scheduled_event_id: ScheduledEventId,
    pub body: EditScheduledEvent,
    pub reason: Option<String>,
}

impl UpdateGuildScheduledEvent {
    #[must_use]
    pub fn new(
        guild_id: GuildId,
        guild_scheduled_event_id: ScheduledEventId,
        body: EditScheduledEvent,
    ) -> Self {
        Self {
            guild_id,
            guild_scheduled_event_id,
            body,
            reason: None,
        }
    }
}

audit_log_reason!(UpdateGuildScheduledEvent);

impl Request for UpdateGuildScheduledEvent {
    type Response = ScheduledEvent;

    fn route(&self) -> Route {
        route!(
            PATCH "/guilds/{guild_id}/scheduled-events/{guild_scheduled_event_id}",
            guild_id = self.guild_id,
            guild_scheduled_event_id = self.guild_scheduled_event_id,
        )
    }

    fn body(&self) -> Result<Body, serde_json::Error> {
        Body::json(&self.body)
    }

    fn audit_log_reason(&self) -> Option<&str> {
        self.reason.as_deref()
    }
}

/// `DELETE /guilds/{guild_id}/scheduled-events/{guild_scheduled_event_id}`: Deletes a scheduled
/// event.
#[derive(Debug, Clone, Copy)]
pub struct DeleteGuildScheduledEvent {
    pub guild_id: GuildId,
    pub guild_scheduled_event_id: ScheduledEventId,
}

impl DeleteGuildScheduledEvent {
    #[must_use]
    pub fn new(guild_id: GuildId, guild_scheduled_event_id: ScheduledEventId) -> Self {
        Self {
            guild_id,
            guild_scheduled_event_id,
        }
    }
}

impl Request for DeleteGuildScheduledEvent {
    type Response = ();

    fn route(&self) -> Route {
        route!(
            DELETE "/guilds/{guild_id}/scheduled-events/{guild_scheduled_event_id}",
            guild_id = self.guild_id,
            guild_scheduled_event_id = self.guild_scheduled_event_id,
        )
    }
}

/// `POST /guilds/{guild_id}/scheduled-events/{guild_scheduled_event_id}/exceptions`:
/// Modifies or cancels one occurrence of a recurring event.
#[derive(Debug, Clone)]
pub struct CreateGuildScheduledEventException {
    pub guild_id: GuildId,
    pub guild_scheduled_event_id: ScheduledEventId,
    pub body: CreateScheduledEventException,
}

impl CreateGuildScheduledEventException {
    #[must_use]
    pub fn new(
        guild_id: GuildId,
        guild_scheduled_event_id: ScheduledEventId,
        body: CreateScheduledEventException,
    ) -> Self {
        Self {
            guild_id,
            guild_scheduled_event_id,
            body,
        }
    }
}

impl Request for CreateGuildScheduledEventException {
    type Response = ScheduledEventException;

    fn route(&self) -> Route {
        route!(
            POST "/guilds/{guild_id}/scheduled-events/{guild_scheduled_event_id}/exceptions",
            guild_id = self.guild_id,
            guild_scheduled_event_id = self.guild_scheduled_event_id,
        )
    }

    fn body(&self) -> Result<Body, serde_json::Error> {
        Body::json(&self.body)
    }
}

/// `PATCH /guilds/{guild_id}/scheduled-events/{guild_scheduled_event_id}/exceptions/{exception_id}`:
/// Updates the change to one occurrence of a recurring event.
#[derive(Debug, Clone)]
pub struct UpdateGuildScheduledEventException {
    pub guild_id: GuildId,
    pub guild_scheduled_event_id: ScheduledEventId,
    pub exception_id: ScheduledEventExceptionId,
    pub body: EditScheduledEventException,
}

impl UpdateGuildScheduledEventException {
    #[must_use]
    pub fn new(
        guild_id: GuildId,
        guild_scheduled_event_id: ScheduledEventId,
        exception_id: ScheduledEventExceptionId,
        body: EditScheduledEventException,
    ) -> Self {
        Self {
            guild_id,
            guild_scheduled_event_id,
            exception_id,
            body,
        }
    }
}

impl Request for UpdateGuildScheduledEventException {
    type Response = ScheduledEventException;

    fn route(&self) -> Route {
        route!(
            PATCH "/guilds/{guild_id}/scheduled-events/{guild_scheduled_event_id}/exceptions/{exception_id}",
            guild_id = self.guild_id,
            guild_scheduled_event_id = self.guild_scheduled_event_id,
            exception_id = self.exception_id,
        )
    }

    fn body(&self) -> Result<Body, serde_json::Error> {
        Body::json(&self.body)
    }
}

/// `DELETE /guilds/{guild_id}/scheduled-events/{guild_scheduled_event_id}/exceptions/{exception_id}`:
/// Deletes the change to one occurrence of a recurring event (restoring it).
#[derive(Debug, Clone, Copy)]
pub struct DeleteGuildScheduledEventException {
    pub guild_id: GuildId,
    pub guild_scheduled_event_id: ScheduledEventId,
    pub exception_id: ScheduledEventExceptionId,
}

impl DeleteGuildScheduledEventException {
    #[must_use]
    pub fn new(
        guild_id: GuildId,
        guild_scheduled_event_id: ScheduledEventId,
        exception_id: ScheduledEventExceptionId,
    ) -> Self {
        Self {
            guild_id,
            guild_scheduled_event_id,
            exception_id,
        }
    }
}

impl Request for DeleteGuildScheduledEventException {
    type Response = ();

    fn route(&self) -> Route {
        route!(
            DELETE "/guilds/{guild_id}/scheduled-events/{guild_scheduled_event_id}/exceptions/{exception_id}",
            guild_id = self.guild_id,
            guild_scheduled_event_id = self.guild_scheduled_event_id,
            exception_id = self.exception_id,
        )
    }
}

/// `GET /guilds/{guild_id}/scheduled-events/{guild_scheduled_event_id}/users`:
/// Lists the users interested in the event (ordered by user ID; paginate with `before` / `after`).
#[derive(Debug, Clone, Copy)]
pub struct ListGuildScheduledEventUsers {
    pub guild_id: GuildId,
    pub guild_scheduled_event_id: ScheduledEventId,
    /// Whether to include member information (`member`).
    pub with_member: Option<bool>,
    /// Maximum number of users (1-100; 100 if omitted).
    pub limit: Option<u32>,
    /// Users before this user.
    pub before: Option<UserId>,
    /// Users after this user.
    pub after: Option<UserId>,
}

impl ListGuildScheduledEventUsers {
    #[must_use]
    pub fn new(guild_id: GuildId, guild_scheduled_event_id: ScheduledEventId) -> Self {
        Self {
            guild_id,
            guild_scheduled_event_id,
            with_member: None,
            limit: None,
            before: None,
            after: None,
        }
    }
}

optional_setters!(ListGuildScheduledEventUsers {
    with_member: bool,
    limit: u32,
    before: UserId,
    after: UserId,
});

impl Request for ListGuildScheduledEventUsers {
    type Response = Vec<ScheduledEventUser>;

    fn route(&self) -> Route {
        route!(
            GET "/guilds/{guild_id}/scheduled-events/{guild_scheduled_event_id}/users",
            guild_id = self.guild_id,
            guild_scheduled_event_id = self.guild_scheduled_event_id,
        )
    }

    fn query(&self, query: &mut Query) {
        query.push("with_member", &self.with_member);
        query.push("limit", &self.limit);
        query.push("before", &self.before);
        query.push("after", &self.after);
    }
}

/// `GET /guilds/{guild_id}/scheduled-events/{guild_scheduled_event_id}/users/counts`:
/// Gets the number of users interested in the event (also per occurrence of a recurring event).
#[derive(Debug, Clone)]
pub struct CountGuildScheduledEventUsers {
    pub guild_id: GuildId,
    pub guild_scheduled_event_id: ScheduledEventId,
    /// The occurrences to count (up to 10).
    pub guild_scheduled_event_exception_ids: Option<Vec<ScheduledEventExceptionId>>,
}

impl CountGuildScheduledEventUsers {
    #[must_use]
    pub fn new(guild_id: GuildId, guild_scheduled_event_id: ScheduledEventId) -> Self {
        Self {
            guild_id,
            guild_scheduled_event_id,
            guild_scheduled_event_exception_ids: None,
        }
    }
}

optional_setters!(CountGuildScheduledEventUsers {
    guild_scheduled_event_exception_ids: Vec<ScheduledEventExceptionId>,
});

impl Request for CountGuildScheduledEventUsers {
    type Response = ScheduledEventUserCounts;

    fn route(&self) -> Route {
        route!(
            GET "/guilds/{guild_id}/scheduled-events/{guild_scheduled_event_id}/users/counts",
            guild_id = self.guild_id,
            guild_scheduled_event_id = self.guild_scheduled_event_id,
        )
    }

    fn query(&self, query: &mut Query) {
        query.push(
            "guild_scheduled_event_exception_ids",
            &self.guild_scheduled_event_exception_ids,
        );
    }
}

/// `GET /guilds/{guild_id}/scheduled-events/{guild_scheduled_event_id}/{guild_scheduled_event_exception_id}/users`:
/// Lists the users interested in one occurrence of a recurring event.
#[derive(Debug, Clone, Copy)]
pub struct ListGuildScheduledEventExceptionUsers {
    pub guild_id: GuildId,
    pub guild_scheduled_event_id: ScheduledEventId,
    pub guild_scheduled_event_exception_id: ScheduledEventExceptionId,
    /// Whether to include member information (`member`).
    pub with_member: Option<bool>,
    /// Maximum number of users (1-100).
    pub limit: Option<u32>,
    /// Users before this user.
    pub before: Option<UserId>,
    /// Users after this user.
    pub after: Option<UserId>,
}

impl ListGuildScheduledEventExceptionUsers {
    #[must_use]
    pub fn new(
        guild_id: GuildId,
        guild_scheduled_event_id: ScheduledEventId,
        guild_scheduled_event_exception_id: ScheduledEventExceptionId,
    ) -> Self {
        Self {
            guild_id,
            guild_scheduled_event_id,
            guild_scheduled_event_exception_id,
            with_member: None,
            limit: None,
            before: None,
            after: None,
        }
    }
}

optional_setters!(ListGuildScheduledEventExceptionUsers {
    with_member: bool,
    limit: u32,
    before: UserId,
    after: UserId,
});

impl Request for ListGuildScheduledEventExceptionUsers {
    type Response = Vec<ScheduledEventUser>;

    fn route(&self) -> Route {
        route!(
            GET "/guilds/{guild_id}/scheduled-events/{guild_scheduled_event_id}/{guild_scheduled_event_exception_id}/users",
            guild_id = self.guild_id,
            guild_scheduled_event_id = self.guild_scheduled_event_id,
            guild_scheduled_event_exception_id = self.guild_scheduled_event_exception_id,
        )
    }

    fn query(&self, query: &mut Query) {
        query.push("with_member", &self.with_member);
        query.push("limit", &self.limit);
        query.push("before", &self.before);
        query.push("after", &self.after);
    }
}
