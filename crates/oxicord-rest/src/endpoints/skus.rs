//! Application SKUs.

use oxicord_model::{ApplicationId, Sku};

use crate::route::route;
use crate::{Request, Route};

/// `GET /applications/{application_id}/skus`: Lists the application's SKUs.
///
/// Not in the `OpenAPI` spec; built from the official docs (sku.mdx, List SKUs).
/// A subscription shows up as two SKUs. For testing entitlements and the like, use the one whose
/// `type` is `Subscription` (5).
#[derive(Debug, Clone, Copy)]
pub struct ListSkus {
    pub application_id: ApplicationId,
}

impl ListSkus {
    #[must_use]
    pub fn new(application_id: ApplicationId) -> Self {
        Self { application_id }
    }
}

impl Request for ListSkus {
    type Response = Vec<Sku>;

    fn route(&self) -> Route {
        route!(GET "/applications/{application_id}/skus", application_id = self.application_id)
    }
}
