//! Entitlements (a user or guild having access to an app's paid SKU).
//!
//! Fields and values are from the `OpenAPI` spec and the official docs (developers/resources/entitlement.mdx).

use serde::{Deserialize, Serialize};

use crate::{
    ApplicationId, EntitlementId, GenericId, GuildId, SkuId, SubscriptionId, Timestamp, UserId,
};

/// An entitlement.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Entitlement {
    pub id: EntitlementId,
    pub sku_id: SkuId,
    pub application_id: ApplicationId,
    /// The user with access.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub user_id: Option<UserId>,
    /// The guild with access.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub guild_id: Option<GuildId>,
    #[serde(rename = "type")]
    pub kind: EntitlementType,
    /// Whether it was deleted.
    #[serde(default)]
    pub deleted: bool,
    /// When access starts.
    pub starts_at: Option<Timestamp>,
    /// When access ends.
    pub ends_at: Option<Timestamp>,
    /// For a consumable, whether it has been consumed.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub consumed: Option<bool>,
    /// When fulfillment completed (not in the official docs).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fulfilled_at: Option<Timestamp>,
    /// The fulfillment status (not in the official docs).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fulfillment_status: Option<EntitlementFulfillmentStatus>,
    /// The user who gifted it (not in the official docs).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub gifter_user_id: Option<UserId>,
    /// The source entitlement (not in the official docs).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub parent_id: Option<EntitlementId>,
    /// For a subscription, that subscription (only in the official docs' example).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subscription_id: Option<SubscriptionId>,
    /// The promotion (only in the official docs' example).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub promotion_id: Option<GenericId>,
    /// Gift code flags (only in the official docs' example; contents not documented).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub gift_code_flags: Option<u64>,
}

int_enum! {
    /// The type of an entitlement.
    ///
    /// Values are from the `OpenAPI` spec and the official docs (Entitlement Types)
    /// (`QUEST_REWARD` is only in the `OpenAPI` spec, 1-7 only in the docs).
    pub enum EntitlementType: u8 {
        /// Purchased by the user.
        Purchase = 1,
        /// Discord Nitro.
        PremiumSubscription = 2,
        /// Gifted by the developer.
        DeveloperGift = 3,
        /// Purchased by the developer in test mode.
        TestModePurchase = 4,
        /// Granted because the SKU is free.
        FreePurchase = 5,
        /// Gifted by another user.
        UserGift = 6,
        /// Claimed for free as a Nitro perk.
        PremiumPurchase = 7,
        /// Purchased as an app subscription.
        ApplicationSubscription = 8,
        /// A quest reward.
        QuestReward = 10,
    }
}

/// Creates a test entitlement (`POST /applications/{id}/entitlements`).
///
/// Grants access to an SKU without payment.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CreateTestEntitlement {
    /// The SKU to grant access to.
    pub sku_id: SkuId,
    /// The guild or user to grant access to (indicated by `owner_type`).
    pub owner_id: GenericId,
    pub owner_type: EntitlementOwnerType,
}

int_enum! {
    /// The kind of owner a test entitlement is granted to.
    pub enum EntitlementOwnerType: u8 {
        /// A guild (guild subscription).
        Guild = 1,
        /// A user (user subscription).
        User = 2,
    }
}

int_enum! {
    /// The fulfillment status of an entitlement (not in the official docs).
    pub enum EntitlementFulfillmentStatus: u8 {
        /// Unknown (`UNKNOWN` in the `OpenAPI` spec).
        Unspecified = 0,
        FulfillmentNotNeeded = 1,
        FulfillmentNeeded = 2,
        Fulfilled = 3,
        FulfillmentFailed = 4,
        UnfulfillmentNeeded = 5,
        Unfulfilled = 6,
        UnfulfillmentFailed = 7,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decodes_documented_example() {
        // The Entitlement example from the official docs
        let e: Entitlement = serde_json::from_str(
            r#"{
              "id": "1019653849998299136",
              "sku_id": "1019475255913222144",
              "application_id": "1019370614521200640",
              "user_id": "771129655544643584",
              "promotion_id": null,
              "type": 8,
              "deleted": false,
              "gift_code_flags": 0,
              "consumed": false,
              "starts_at": "2022-09-14T17:00:18.704163+00:00",
              "ends_at": "2022-10-14T17:00:18.704163+00:00",
              "guild_id": "1015034326372454400",
              "subscription_id": "1019653835926409216"
            }"#,
        )
        .unwrap();
        assert_eq!(e.kind, EntitlementType::ApplicationSubscription);
        assert_eq!(e.user_id, Some(UserId::new(771_129_655_544_643_584)));
        assert_eq!(e.consumed, Some(false));
        assert_eq!(e.gift_code_flags, Some(0));
        assert!(e.starts_at.is_some() && e.ends_at.is_some());
        assert_eq!(
            e.subscription_id,
            Some(SubscriptionId::new(1_019_653_835_926_409_216))
        );
    }

    #[test]
    fn encodes_test_entitlement_request() {
        let body = CreateTestEntitlement {
            sku_id: SkuId::new(1),
            owner_id: GenericId::new(2),
            owner_type: EntitlementOwnerType::User,
        };
        assert_eq!(
            serde_json::to_value(&body).unwrap(),
            serde_json::json!({"sku_id": "1", "owner_id": "2", "owner_type": 2})
        );
    }
}
