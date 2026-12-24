//! Role connections (the application's requirements and per-user values).

use oxicord_model::{ApplicationId, ApplicationRoleConnection, ApplicationRoleConnectionMetadata};

use crate::route::route;
use crate::{Auth, BearerToken, Body, Request, Route};

/// `GET /applications/{application_id}/role-connections/metadata`: Lists the role connection
/// requirements (metadata records).
#[derive(Debug, Clone, Copy)]
pub struct GetApplicationRoleConnectionsMetadata {
    pub application_id: ApplicationId,
}

impl GetApplicationRoleConnectionsMetadata {
    #[must_use]
    pub fn new(application_id: ApplicationId) -> Self {
        Self { application_id }
    }
}

impl Request for GetApplicationRoleConnectionsMetadata {
    type Response = Vec<ApplicationRoleConnectionMetadata>;

    fn route(&self) -> Route {
        route!(
            GET "/applications/{application_id}/role-connections/metadata",
            application_id = self.application_id,
        )
    }
}

/// `PUT /applications/{application_id}/role-connections/metadata`: Replaces all role
/// connection requirements (up to 5).
#[derive(Debug, Clone)]
pub struct UpdateApplicationRoleConnectionsMetadata {
    pub application_id: ApplicationId,
    pub body: Vec<ApplicationRoleConnectionMetadata>,
}

impl UpdateApplicationRoleConnectionsMetadata {
    #[must_use]
    pub fn new(
        application_id: ApplicationId,
        body: Vec<ApplicationRoleConnectionMetadata>,
    ) -> Self {
        Self {
            application_id,
            body,
        }
    }
}

impl Request for UpdateApplicationRoleConnectionsMetadata {
    type Response = Vec<ApplicationRoleConnectionMetadata>;

    fn route(&self) -> Route {
        route!(
            PUT "/applications/{application_id}/role-connections/metadata",
            application_id = self.application_id,
        )
    }

    fn body(&self) -> Result<Body, serde_json::Error> {
        Body::json(&self.body)
    }
}

/// `GET /users/@me/applications/{application_id}/role-connection`: Gets the user's role
/// connection with the application (`role_connections.write` scope; cannot be called by a bot).
#[derive(Debug, Clone)]
pub struct GetApplicationUserRoleConnection {
    pub application_id: ApplicationId,
    pub token: BearerToken,
}

impl GetApplicationUserRoleConnection {
    #[must_use]
    pub fn new(application_id: ApplicationId, token: impl Into<BearerToken>) -> Self {
        Self {
            application_id,
            token: token.into(),
        }
    }
}

impl Request for GetApplicationUserRoleConnection {
    type Response = ApplicationRoleConnection;

    fn route(&self) -> Route {
        route!(
            GET "/users/@me/applications/{application_id}/role-connection",
            application_id = self.application_id,
        )
    }

    fn auth(&self) -> Auth<'_> {
        Auth::Bearer(&self.token)
    }
}

/// `PUT /users/@me/applications/{application_id}/role-connection`: Updates the user's role
/// connection with the application (`role_connections.write` scope; cannot be called by a bot).
#[derive(Debug, Clone)]
pub struct UpdateApplicationUserRoleConnection {
    pub application_id: ApplicationId,
    pub body: ApplicationRoleConnection,
    pub token: BearerToken,
}

impl UpdateApplicationUserRoleConnection {
    #[must_use]
    pub fn new(
        application_id: ApplicationId,
        body: ApplicationRoleConnection,
        token: impl Into<BearerToken>,
    ) -> Self {
        Self {
            application_id,
            body,
            token: token.into(),
        }
    }
}

impl Request for UpdateApplicationUserRoleConnection {
    type Response = ApplicationRoleConnection;

    fn route(&self) -> Route {
        route!(
            PUT "/users/@me/applications/{application_id}/role-connection",
            application_id = self.application_id,
        )
    }

    fn body(&self) -> Result<Body, serde_json::Error> {
        Body::json(&self.body)
    }

    fn auth(&self) -> Auth<'_> {
        Auth::Bearer(&self.token)
    }
}

/// `DELETE /users/@me/applications/{application_id}/role-connection`: Deletes the user's
/// role connection with the application (`role_connections.write` scope; cannot be called by a
/// bot).
#[derive(Debug, Clone)]
pub struct DeleteApplicationUserRoleConnection {
    pub application_id: ApplicationId,
    pub token: BearerToken,
}

impl DeleteApplicationUserRoleConnection {
    #[must_use]
    pub fn new(application_id: ApplicationId, token: impl Into<BearerToken>) -> Self {
        Self {
            application_id,
            token: token.into(),
        }
    }
}

impl Request for DeleteApplicationUserRoleConnection {
    type Response = ();

    fn route(&self) -> Route {
        route!(
            DELETE "/users/@me/applications/{application_id}/role-connection",
            application_id = self.application_id,
        )
    }

    fn auth(&self) -> Auth<'_> {
        Auth::Bearer(&self.token)
    }
}
