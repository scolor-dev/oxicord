//! SKUs (paid products an app sells).
//!
//! The `OpenAPI` spec has no SKU type, so fields and values are from the official docs
//! (developers/resources/sku.mdx). Fields not in the structure table were added from the docs' example.

use serde::{Deserialize, Serialize};

use crate::{ApplicationId, GenericId, SkuId};

/// An SKU (`GET /applications/{id}/skus`).
///
/// A subscription shows two SKUs: `Subscription` and `SubscriptionGroup`.
/// Use the `Subscription` one for entitlements and the like.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Sku {
    pub id: SkuId,
    #[serde(rename = "type")]
    pub kind: SkuType,
    /// The owning app.
    pub application_id: ApplicationId,
    /// The name shown to buyers.
    pub name: String,
    /// A URL slug generated from the name.
    pub slug: String,
    #[serde(default)]
    pub flags: SkuFlags,
    /// SKUs it depends on (only in the docs' example).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dependent_sku_id: Option<SkuId>,
    /// A field only in the docs' example (its meaning is not documented).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub manifest_labels: Option<Vec<GenericId>>,
    /// A field only in the docs' example (its meaning is not documented).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub access_type: Option<u8>,
    /// A field only in the docs' example (its meaning is not documented).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub features: Vec<u32>,
    /// The release date (only in the docs' example).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub release_date: Option<String>,
    /// A field only in the docs' example (its meaning is not documented).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub premium: Option<bool>,
    /// Whether an age check is shown (only in the docs' example).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub show_age_gate: Option<bool>,
}

int_enum! {
    /// The type of an SKU.
    pub enum SkuType: u8 {
        /// A one-time purchase usable forever.
        Durable = 2,
        /// A consumable.
        Consumable = 3,
        /// A recurring subscription.
        Subscription = 5,
        /// A group generated automatically for each subscription (currently unused).
        SubscriptionGroup = 6,
    }
}

flags! {
    /// SKU flags.
    pub struct SkuFlags: u64 {
        /// Available for purchase.
        const AVAILABLE = 1 << 2;
        /// A guild subscription (the buyer applies it to one guild, and everyone in that guild can use it).
        const GUILD_SUBSCRIPTION = 1 << 7;
        /// A user subscription (the buyer can use it in every guild).
        const USER_SUBSCRIPTION = 1 << 8;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decodes_documented_example() {
        // The SKU example from the official docs
        let sku: Sku = serde_json::from_str(
            r#"{
              "id": "1088510058284990888",
              "type": 5,
              "dependent_sku_id": null,
              "application_id": "788708323867885999",
              "manifest_labels": null,
              "access_type": 1,
              "name": "Test Premium",
              "features": [],
              "release_date": null,
              "premium": false,
              "slug": "test-premium",
              "flags": 128,
              "show_age_gate": false
            }"#,
        )
        .unwrap();
        assert_eq!(sku.id, SkuId::new(1_088_510_058_284_990_888));
        assert_eq!(sku.kind, SkuType::Subscription);
        assert_eq!(sku.flags, SkuFlags::GUILD_SUBSCRIPTION);
        assert_eq!(sku.slug, "test-premium");
        assert_eq!(sku.dependent_sku_id, None);
        assert_eq!(sku.access_type, Some(1));
    }
}
