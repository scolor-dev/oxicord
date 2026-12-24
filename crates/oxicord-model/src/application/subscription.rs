//! サブスクリプション (SKU への定期的な支払い)。
//!
//! 項目と値は公式の仕様と公式ドキュメント (developers/resources/subscription.mdx) から。

use serde::{Deserialize, Serialize};

use crate::{EntitlementId, SkuId, SubscriptionId, Timestamp, UserId};

/// サブスクリプション (`GET /skus/{id}/subscriptions`)。
///
/// 特典を与えるかどうかは `status` ではなく、エンタイトルメントで決める。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Subscription {
    /// ID (始まった時刻もここから分かる)。
    pub id: SubscriptionId,
    /// 払っているユーザー。
    pub user_id: UserId,
    /// 払っている SKU。
    pub sku_ids: Vec<SkuId>,
    /// 更新のときに切り替わる SKU。
    pub renewal_sku_ids: Option<Vec<SkuId>>,
    /// このサブスクリプションで得たエンタイトルメント。
    pub entitlement_ids: Vec<EntitlementId>,
    /// 今の期間の始まり。
    pub current_period_start: Timestamp,
    /// 今の期間の終わり。
    pub current_period_end: Timestamp,
    pub status: SubscriptionStatus,
    /// 解約した時刻。
    pub canceled_at: Option<Timestamp>,
    /// 支払いに使ったものの国 (ISO 3166-1 alpha-2。限られた `OAuth2` のスコープで頼んだときだけ)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub country: Option<String>,
}

int_enum! {
    /// サブスクリプションの状態。
    pub enum SubscriptionStatus: u8 {
        /// 有効で、更新される。
        Active = 0,
        /// 有効でなく、請求もされない。
        Inactive = 1,
        /// 有効だが、更新されない (解約した)。
        Ending = 2,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decodes_documented_example() {
        // 公式ドキュメントの Subscription の例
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
