//! SKU subscriptions.

use oxicord_model::{SkuId, Subscription, SubscriptionId, UserId};

use crate::route::route;
use crate::{Query, Request, Route};

/// `GET /skus/{sku_id}/subscriptions`: Lists the SKU's subscriptions (up to 100 per request).
///
/// `user_id` is required when called by a bot.
#[derive(Debug, Clone, Copy)]
pub struct GetSkuSubscriptions {
    pub sku_id: SkuId,
    /// Subscriptions before this ID.
    pub before: Option<SubscriptionId>,
    /// Subscriptions after this ID.
    pub after: Option<SubscriptionId>,
    /// Number of results (1-100, default 50).
    pub limit: Option<u32>,
    /// Only subscriptions of this user.
    pub user_id: Option<UserId>,
}

impl GetSkuSubscriptions {
    #[must_use]
    pub fn new(sku_id: SkuId) -> Self {
        Self {
            sku_id,
            before: None,
            after: None,
            limit: None,
            user_id: None,
        }
    }
}

optional_setters!(GetSkuSubscriptions {
    before: SubscriptionId,
    after: SubscriptionId,
    limit: u32,
    user_id: UserId,
});

impl Request for GetSkuSubscriptions {
    type Response = Vec<Subscription>;

    fn route(&self) -> Route {
        route!(GET "/skus/{sku_id}/subscriptions", sku_id = self.sku_id)
    }

    fn query(&self, query: &mut Query) {
        query.push("before", &self.before);
        query.push("after", &self.after);
        query.push("limit", &self.limit);
        query.push("user_id", &self.user_id);
    }
}

/// `GET /skus/{sku_id}/subscriptions/{subscription_id}`: Gets a subscription.
#[derive(Debug, Clone, Copy)]
pub struct GetSkuSubscription {
    pub sku_id: SkuId,
    pub subscription_id: SubscriptionId,
    /// Only subscriptions of this user (only in the `OpenAPI` spec).
    pub user_id: Option<UserId>,
}

impl GetSkuSubscription {
    #[must_use]
    pub fn new(sku_id: SkuId, subscription_id: SubscriptionId) -> Self {
        Self {
            sku_id,
            subscription_id,
            user_id: None,
        }
    }
}

optional_setters!(GetSkuSubscription { user_id: UserId });

impl Request for GetSkuSubscription {
    type Response = Subscription;

    fn route(&self) -> Route {
        route!(
            GET "/skus/{sku_id}/subscriptions/{subscription_id}",
            sku_id = self.sku_id,
            subscription_id = self.subscription_id,
        )
    }

    fn query(&self, query: &mut Query) {
        query.push("user_id", &self.user_id);
    }
}
