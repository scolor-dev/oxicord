//! Entitlements (rights to purchased or granted application offerings).

use oxicord_model::{
    ApplicationId, CreateTestEntitlement, Entitlement, EntitlementId, GuildId, SkuId, UserId,
};

use crate::route::route;
use crate::{Auth, BearerToken, Body, Query, Request, Route};

/// `GET /applications/{application_id}/entitlements`: Lists the application's entitlements
/// (up to 100 per request).
#[derive(Debug, Clone)]
pub struct GetEntitlements {
    pub application_id: ApplicationId,
    /// Only entitlements of this user.
    pub user_id: Option<UserId>,
    /// Only entitlements for these SKUs (sent joined with `,`).
    pub sku_ids: Option<Vec<SkuId>>,
    /// Only entitlements of this guild.
    pub guild_id: Option<GuildId>,
    /// Entitlements before this ID.
    pub before: Option<EntitlementId>,
    /// Entitlements after this ID.
    pub after: Option<EntitlementId>,
    /// Number of results (1-100, default 100).
    pub limit: Option<u32>,
    /// Whether to exclude ended entitlements.
    pub exclude_ended: Option<bool>,
    /// Whether to exclude deleted entitlements (default true).
    pub exclude_deleted: Option<bool>,
    /// Whether to return only currently active entitlements (only in the `OpenAPI` spec).
    pub only_active: Option<bool>,
}

impl GetEntitlements {
    #[must_use]
    pub fn new(application_id: ApplicationId) -> Self {
        Self {
            application_id,
            user_id: None,
            sku_ids: None,
            guild_id: None,
            before: None,
            after: None,
            limit: None,
            exclude_ended: None,
            exclude_deleted: None,
            only_active: None,
        }
    }
}

optional_setters!(GetEntitlements {
    user_id: UserId,
    sku_ids: Vec<SkuId>,
    guild_id: GuildId,
    before: EntitlementId,
    after: EntitlementId,
    limit: u32,
    exclude_ended: bool,
    exclude_deleted: bool,
    only_active: bool,
});

impl Request for GetEntitlements {
    type Response = Vec<Entitlement>;

    fn route(&self) -> Route {
        route!(
            GET "/applications/{application_id}/entitlements",
            application_id = self.application_id,
        )
    }

    fn query(&self, query: &mut Query) {
        query.push("user_id", &self.user_id);
        query.push_joined("sku_ids", self.sku_ids.as_deref());
        query.push("guild_id", &self.guild_id);
        query.push("before", &self.before);
        query.push("after", &self.after);
        query.push("limit", &self.limit);
        query.push("exclude_ended", &self.exclude_ended);
        query.push("exclude_deleted", &self.exclude_deleted);
        query.push("only_active", &self.only_active);
    }
}

/// `POST /applications/{application_id}/entitlements`: Creates a test entitlement.
#[derive(Debug, Clone)]
pub struct CreateEntitlement {
    pub application_id: ApplicationId,
    pub body: CreateTestEntitlement,
}

impl CreateEntitlement {
    #[must_use]
    pub fn new(application_id: ApplicationId, body: CreateTestEntitlement) -> Self {
        Self {
            application_id,
            body,
        }
    }
}

impl Request for CreateEntitlement {
    type Response = Entitlement;

    fn route(&self) -> Route {
        route!(
            POST "/applications/{application_id}/entitlements",
            application_id = self.application_id,
        )
    }

    fn body(&self) -> Result<Body, serde_json::Error> {
        Body::json(&self.body)
    }
}

/// `GET /applications/{application_id}/entitlements/{entitlement_id}`: Gets an entitlement.
#[derive(Debug, Clone, Copy)]
pub struct GetEntitlement {
    pub application_id: ApplicationId,
    pub entitlement_id: EntitlementId,
}

impl GetEntitlement {
    #[must_use]
    pub fn new(application_id: ApplicationId, entitlement_id: EntitlementId) -> Self {
        Self {
            application_id,
            entitlement_id,
        }
    }
}

impl Request for GetEntitlement {
    type Response = Entitlement;

    fn route(&self) -> Route {
        route!(
            GET "/applications/{application_id}/entitlements/{entitlement_id}",
            application_id = self.application_id,
            entitlement_id = self.entitlement_id,
        )
    }
}

/// `DELETE /applications/{application_id}/entitlements/{entitlement_id}`:
/// Deletes a test entitlement.
#[derive(Debug, Clone, Copy)]
pub struct DeleteEntitlement {
    pub application_id: ApplicationId,
    pub entitlement_id: EntitlementId,
}

impl DeleteEntitlement {
    #[must_use]
    pub fn new(application_id: ApplicationId, entitlement_id: EntitlementId) -> Self {
        Self {
            application_id,
            entitlement_id,
        }
    }
}

impl Request for DeleteEntitlement {
    type Response = ();

    fn route(&self) -> Route {
        route!(
            DELETE "/applications/{application_id}/entitlements/{entitlement_id}",
            application_id = self.application_id,
            entitlement_id = self.entitlement_id,
        )
    }
}

/// `POST /applications/{application_id}/entitlements/{entitlement_id}/consume`:
/// Marks a consumable entitlement as consumed.
#[derive(Debug, Clone, Copy)]
pub struct ConsumeEntitlement {
    pub application_id: ApplicationId,
    pub entitlement_id: EntitlementId,
}

impl ConsumeEntitlement {
    #[must_use]
    pub fn new(application_id: ApplicationId, entitlement_id: EntitlementId) -> Self {
        Self {
            application_id,
            entitlement_id,
        }
    }
}

impl Request for ConsumeEntitlement {
    type Response = ();

    fn route(&self) -> Route {
        route!(
            POST "/applications/{application_id}/entitlements/{entitlement_id}/consume",
            application_id = self.application_id,
            entitlement_id = self.entitlement_id,
        )
    }
}

/// `GET /users/@me/applications/{application_id}/entitlements`: Lists the user's entitlements
/// for the application (only in the `OpenAPI` spec; `OAuth2` only).
#[derive(Debug, Clone)]
pub struct GetCurrentUserApplicationEntitlements {
    pub application_id: ApplicationId,
    /// Only entitlements for these SKUs (sent joined with `,`).
    pub sku_ids: Option<Vec<SkuId>>,
    /// Whether to exclude consumed entitlements.
    pub exclude_consumed: Option<bool>,
    pub token: BearerToken,
}

impl GetCurrentUserApplicationEntitlements {
    #[must_use]
    pub fn new(application_id: ApplicationId, token: impl Into<BearerToken>) -> Self {
        Self {
            application_id,
            sku_ids: None,
            exclude_consumed: None,
            token: token.into(),
        }
    }
}

optional_setters!(GetCurrentUserApplicationEntitlements {
    sku_ids: Vec<SkuId>,
    exclude_consumed: bool,
});

impl Request for GetCurrentUserApplicationEntitlements {
    type Response = Vec<Entitlement>;

    fn route(&self) -> Route {
        route!(
            GET "/users/@me/applications/{application_id}/entitlements",
            application_id = self.application_id,
        )
    }

    fn query(&self, query: &mut Query) {
        query.push_joined("sku_ids", self.sku_ids.as_deref());
        query.push("exclude_consumed", &self.exclude_consumed);
    }

    fn auth(&self) -> Auth<'_> {
        Auth::Bearer(&self.token)
    }
}
