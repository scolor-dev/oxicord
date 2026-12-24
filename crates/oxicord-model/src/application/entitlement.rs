//! エンタイトルメント (ユーザーやサーバーが、アプリの有料の SKU を使えること)。
//!
//! 項目と値は公式の仕様と公式ドキュメント (developers/resources/entitlement.mdx) から。

use serde::{Deserialize, Serialize};

use crate::{
    ApplicationId, EntitlementId, GenericId, GuildId, SkuId, SubscriptionId, Timestamp, UserId,
};

/// エンタイトルメント。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Entitlement {
    pub id: EntitlementId,
    pub sku_id: SkuId,
    pub application_id: ApplicationId,
    /// 使えるユーザー。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub user_id: Option<UserId>,
    /// 使えるサーバー。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub guild_id: Option<GuildId>,
    #[serde(rename = "type")]
    pub kind: EntitlementType,
    /// 消されたか。
    #[serde(default)]
    pub deleted: bool,
    /// 使えるようになる時刻。
    pub starts_at: Option<Timestamp>,
    /// 使えなくなる時刻。
    pub ends_at: Option<Timestamp>,
    /// 使い切るもののとき、使い切ったか。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub consumed: Option<bool>,
    /// 引き渡しが済んだ時刻 (公式ドキュメントにない)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fulfilled_at: Option<Timestamp>,
    /// 引き渡しの状態 (公式ドキュメントにない)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fulfillment_status: Option<EntitlementFulfillmentStatus>,
    /// 贈ったユーザー (公式ドキュメントにない)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub gifter_user_id: Option<UserId>,
    /// もとのエンタイトルメント (公式ドキュメントにない)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub parent_id: Option<EntitlementId>,
    /// サブスクリプションのとき、そのサブスクリプション (公式ドキュメントの例にだけある)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subscription_id: Option<SubscriptionId>,
    /// プロモーション (公式ドキュメントの例にだけある)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub promotion_id: Option<GenericId>,
    /// ギフトコードのフラグ (公式ドキュメントの例にだけある。中身は書かれていない)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub gift_code_flags: Option<u64>,
}

int_enum! {
    /// エンタイトルメントの種類。
    ///
    /// 値は公式の仕様と公式ドキュメント (Entitlement Types) から
    /// (`QUEST_REWARD` は仕様だけ、1-7 はドキュメントだけにある)。
    pub enum EntitlementType: u8 {
        /// ユーザーが買った。
        Purchase = 1,
        /// Discord Nitro。
        PremiumSubscription = 2,
        /// 開発者が贈った。
        DeveloperGift = 3,
        /// 開発者がテストモードで買った。
        TestModePurchase = 4,
        /// SKU が無料のときに得た。
        FreePurchase = 5,
        /// ほかのユーザーが贈った。
        UserGift = 6,
        /// Nitro の特典として無料で得た。
        PremiumPurchase = 7,
        /// アプリのサブスクリプションで買った。
        ApplicationSubscription = 8,
        /// クエストの報酬。
        QuestReward = 10,
    }
}

/// テスト用のエンタイトルメントを作る (`POST /applications/{id}/entitlements`)。
///
/// 支払いなしで SKU を使えるようにする。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CreateTestEntitlement {
    /// 使えるようにする SKU。
    pub sku_id: SkuId,
    /// 使えるようにするサーバーかユーザー (`owner_type` で分かる)。
    pub owner_id: GenericId,
    pub owner_type: EntitlementOwnerType,
}

int_enum! {
    /// テスト用のエンタイトルメントを与える相手の種類。
    pub enum EntitlementOwnerType: u8 {
        /// サーバー (サーバーのサブスクリプション)。
        Guild = 1,
        /// ユーザー (ユーザーのサブスクリプション)。
        User = 2,
    }
}

int_enum! {
    /// エンタイトルメントの引き渡しの状態 (公式ドキュメントにない)。
    pub enum EntitlementFulfillmentStatus: u8 {
        /// 分からない (仕様では `UNKNOWN`)。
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
        // 公式ドキュメントの Entitlement の例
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
