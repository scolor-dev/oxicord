//! Social SDK application identities and their profiles.
//!
//! None of these are in the `OpenAPI` spec; they are built from the official docs
//! (application-identity-profile.mdx). All are called with the bot token (for the bot's own
//! application's identities only). The target user must have authorized the application with the
//! `application_identities.write` scope.
//!
//! `provider_type` and `provider_issued_user_id` in the path are strings from an external
//! system, so they are percent-encoded (`%XX`) when put into the URL.

use oxicord_model::{
    self as model, ApplicationId, ApplicationIdentities, ApplicationIdentityProfile, UserId,
};

use crate::request::percent_encode;
use crate::route::route;
use crate::{Body, Query, Request, Route};

/// `PATCH /applications/{application_id}/users/{user_id}/identities/{provider_issued_user_id}/profile`:
/// Updates the profile (game stats) of a user's application identity.
///
/// If the identity does not exist yet, creates an identity whose provider type is `NONE` (the
/// response is 201 with the profile). If it exists, updates it (the response is 204 with no body,
/// which becomes `None`). Setting `data` in the body replaces the previous `data` entirely.
#[derive(Debug, Clone)]
pub struct UpdateApplicationIdentityProfile {
    pub application_id: ApplicationId,
    pub user_id: UserId,
    pub provider_issued_user_id: String,
    pub body: model::EditApplicationIdentityProfile,
}

impl UpdateApplicationIdentityProfile {
    #[must_use]
    pub fn new(
        application_id: ApplicationId,
        user_id: UserId,
        provider_issued_user_id: impl Into<String>,
        body: model::EditApplicationIdentityProfile,
    ) -> Self {
        Self {
            application_id,
            user_id,
            provider_issued_user_id: provider_issued_user_id.into(),
            body,
        }
    }
}

impl Request for UpdateApplicationIdentityProfile {
    type Response = Option<ApplicationIdentityProfile>;

    fn route(&self) -> Route {
        route!(
            PATCH "/applications/{application_id}/users/{user_id}/identities/{provider_issued_user_id}/profile",
            application_id = self.application_id,
            user_id = self.user_id,
            provider_issued_user_id = percent_encode(&self.provider_issued_user_id),
        )
    }

    fn body(&self) -> Result<Body, serde_json::Error> {
        Body::json(&self.body)
    }
}

/// `GET /applications/{application_id}/users/{user_id}/identities/{provider_issued_user_id}/profile`:
/// Gets the profile of a user's application identity.
#[derive(Debug, Clone)]
pub struct GetApplicationIdentityProfile {
    pub application_id: ApplicationId,
    pub user_id: UserId,
    pub provider_issued_user_id: String,
}

impl GetApplicationIdentityProfile {
    #[must_use]
    pub fn new(
        application_id: ApplicationId,
        user_id: UserId,
        provider_issued_user_id: impl Into<String>,
    ) -> Self {
        Self {
            application_id,
            user_id,
            provider_issued_user_id: provider_issued_user_id.into(),
        }
    }
}

impl Request for GetApplicationIdentityProfile {
    type Response = ApplicationIdentityProfile;

    fn route(&self) -> Route {
        route!(
            GET "/applications/{application_id}/users/{user_id}/identities/{provider_issued_user_id}/profile",
            application_id = self.application_id,
            user_id = self.user_id,
            provider_issued_user_id = percent_encode(&self.provider_issued_user_id),
        )
    }
}

/// `GET /users/{user_id}/application-identities/{application_id}`: Lists a user's
/// application identities (to look up external IDs; profiles are not included).
#[derive(Debug, Clone, Copy)]
pub struct GetApplicationIdentitiesByUserId {
    pub user_id: UserId,
    pub application_id: ApplicationId,
}

impl GetApplicationIdentitiesByUserId {
    #[must_use]
    pub fn new(user_id: UserId, application_id: ApplicationId) -> Self {
        Self {
            user_id,
            application_id,
        }
    }
}

impl Request for GetApplicationIdentitiesByUserId {
    type Response = ApplicationIdentities;

    fn route(&self) -> Route {
        route!(
            GET "/users/{user_id}/application-identities/{application_id}",
            user_id = self.user_id,
            application_id = self.application_id,
        )
    }
}

/// `GET /applications/{application_id}/application-identities/{provider_type}/{provider_issued_user_id}`:
/// Looks up application identities by external ID (to find the Discord user ID).
/// `identities` is empty if nothing matches.
#[derive(Debug, Clone)]
pub struct GetApplicationIdentitiesByExternalId {
    pub application_id: ApplicationId,
    pub provider_type: String,
    pub provider_issued_user_id: String,
    /// ID that distinguishes providers of the same type.
    pub provider_id: Option<String>,
}

impl GetApplicationIdentitiesByExternalId {
    #[must_use]
    pub fn new(
        application_id: ApplicationId,
        provider_type: impl Into<String>,
        provider_issued_user_id: impl Into<String>,
    ) -> Self {
        Self {
            application_id,
            provider_type: provider_type.into(),
            provider_issued_user_id: provider_issued_user_id.into(),
            provider_id: None,
        }
    }
}

optional_setters!(GetApplicationIdentitiesByExternalId {
    provider_id: into String,
});

impl Request for GetApplicationIdentitiesByExternalId {
    type Response = ApplicationIdentities;

    fn route(&self) -> Route {
        route!(
            GET "/applications/{application_id}/application-identities/{provider_type}/{provider_issued_user_id}",
            application_id = self.application_id,
            provider_type = percent_encode(&self.provider_type),
            provider_issued_user_id = percent_encode(&self.provider_issued_user_id),
        )
    }

    fn query(&self, query: &mut Query) {
        query.push("provider_id", &self.provider_id);
    }
}

/// `POST /users/{user_id}/application-identities/{application_id}/{provider_type}/{provider_issued_user_id}/delete`:
/// Deletes one application identity and its profile.
///
/// The last identity linking the account cannot be deleted. A profile-only `NONE` identity can be
/// deleted.
#[derive(Debug, Clone)]
pub struct DeleteApplicationIdentity {
    pub user_id: UserId,
    pub application_id: ApplicationId,
    pub provider_type: String,
    pub provider_issued_user_id: String,
    /// ID that distinguishes providers of the same type (`provider_id` in the body; if `None`, no
    /// body is sent).
    pub provider_id: Option<String>,
}

impl DeleteApplicationIdentity {
    #[must_use]
    pub fn new(
        user_id: UserId,
        application_id: ApplicationId,
        provider_type: impl Into<String>,
        provider_issued_user_id: impl Into<String>,
    ) -> Self {
        Self {
            user_id,
            application_id,
            provider_type: provider_type.into(),
            provider_issued_user_id: provider_issued_user_id.into(),
            provider_id: None,
        }
    }
}

optional_setters!(DeleteApplicationIdentity {
    provider_id: into String,
});

impl Request for DeleteApplicationIdentity {
    type Response = ();

    fn route(&self) -> Route {
        route!(
            POST "/users/{user_id}/application-identities/{application_id}/{provider_type}/{provider_issued_user_id}/delete",
            user_id = self.user_id,
            application_id = self.application_id,
            provider_type = percent_encode(&self.provider_type),
            provider_issued_user_id = percent_encode(&self.provider_issued_user_id),
        )
    }

    fn body(&self) -> Result<Body, serde_json::Error> {
        if self.provider_id.is_none() {
            return Ok(Body::Empty);
        }
        let mut body = model::DeleteApplicationIdentity::default();
        body.provider_id.clone_from(&self.provider_id);
        Body::json(&body)
    }
}
