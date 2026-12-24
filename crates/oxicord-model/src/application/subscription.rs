//! Subscriptions (recurring payments for an SKU).
//!
//! Fields and values are from the `OpenAPI` spec and the official docs (developers/resources/subscription.mdx).

use serde::{Deserialize, Serialize};

use crate::{EntitlementId, SkuId, SubscriptionId, Timestamp, UserId};

/// A subscription (`GET /skus/{id}/subscriptions`).
///
/// Whether to grant benefits is decided by entitlements, not `status`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Subscription {
    /// The ID (the start time can also be derived from it).
    pub id: SubscriptionId,
    /// The paying user.
    pub user_id: UserId,
    /// The SKUs being paid for.
    pub sku_ids: Vec<SkuId>,
    /// The SKUs it switches to on renewal.
    pub renewal_sku_ids: Option<Vec<SkuId>>,
    /// The entitlements granted by this subscription.
    pub entitlement_ids: Vec<EntitlementId>,
    /// The start of the current period.
    pub current_period_start: Timestamp,
    /// The end of the current period.
    pub current_period_end: Timestamp,
    pub status: SubscriptionStatus,
    /// When it was canceled.
    pub canceled_at: Option<Timestamp>,
    /// The country of the payment source (ISO 3166-1 alpha-2; only when requested with a restricted `OAuth2` scope).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub country: Option<String>,
}

int_enum! {
    /// A subscription status.
    pub enum SubscriptionStatus: u8 {
        /// Active and will renew.
        Active = 0,
        /// Not active and not being charged.
        Inactive = 1,
        /// Active but will not renew (canceled).
        Ending = 2,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decodes_documented_example() {
        // The Subscription example from the official docs
        let sub: Subscription = serde_json::from_str(
            r#"{
              "id": "1278078770116427839",
              "user_id": "1088605110638227537",
              "sku_ids": ["1158857122189168803"],
              "entitlement_ids": [],
              "renewal_sku_ids": null,
              "current_period_start": "2024-08-27T19:48:44.406602+00:00",
              "current_period_end": "2024-09-27T19:48:44.406602+00:00",
              "status": 0,
              "canceled_at": null
            }"#,
        )
        .unwrap();
        assert_eq!(sub.id, SubscriptionId::new(1_278_078_770_116_427_839));
        assert_eq!(sub.sku_ids, vec![SkuId::new(1_158_857_122_189_168_803)]);
        assert!(sub.entitlement_ids.is_empty());
        assert_eq!(sub.renewal_sku_ids, None);
        assert_eq!(sub.status, SubscriptionStatus::Active);
        assert!(sub.current_period_start < sub.current_period_end);
        assert_eq!(sub.canceled_at, None);
        assert_eq!(sub.country, None);
    }
}
