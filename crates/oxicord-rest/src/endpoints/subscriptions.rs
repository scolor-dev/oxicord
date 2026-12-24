//! SKU のサブスクリプション。

use oxicord_model::{SkuId, Subscription, SubscriptionId, UserId};

use crate::route::route;
use crate::{Query, Request, Route};

/// `GET /skus/{sku_id}/subscriptions`: SKU のサブスクリプション (1 回に 100 件まで)。
///
/// bot で呼ぶときは `user_id` が要る。
#[derive(Debug, Clone, Copy)]
pub struct GetSkuSubscriptions {
    pub sku_id: SkuId,
    /// この ID より前のもの。
    pub before: Option<SubscriptionId>,
    /// この ID より後のもの。
    pub after: Option<SubscriptionId>,
    /// 件数 (1-100。既定は 50)。
    pub limit: Option<u32>,
    /// このユーザーのものだけ。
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

/// `GET /skus/{sku_id}/subscriptions/{subscription_id}`: サブスクリプションの情報。
#[derive(Debug, Clone, Copy)]
pub struct GetSkuSubscription {
    pub sku_id: SkuId,
    pub subscription_id: SubscriptionId,
    /// このユーザーのものだけ (仕様にだけある)。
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
