//! SKU (アプリが売る有料の商品)。
//!
//! 公式の仕様には SKU の型がないので、項目と値は公式ドキュメント
//! (developers/resources/sku.mdx) から。構造の表にない項目は、ドキュメントの例から足した。

use serde::{Deserialize, Serialize};

use crate::{ApplicationId, GenericId, SkuId};

/// SKU (`GET /applications/{id}/skus`)。
///
/// サブスクリプションには、`Subscription` と `SubscriptionGroup` の 2 つの SKU が見える。
/// エンタイトルメントなどには `Subscription` の方を使う。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Sku {
    pub id: SkuId,
    #[serde(rename = "type")]
    pub kind: SkuType,
    /// 持ち主のアプリ。
    pub application_id: ApplicationId,
    /// 買う人に見せる名前。
    pub name: String,
    /// 名前から作られた URL の一部。
    pub slug: String,
    #[serde(default)]
    pub flags: SkuFlags,
    /// 依存する SKU (ドキュメントの例にだけある)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dependent_sku_id: Option<SkuId>,
    /// ドキュメントの例にだけある項目 (意味は書かれていない)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub manifest_labels: Option<Vec<GenericId>>,
    /// ドキュメントの例にだけある項目 (意味は書かれていない)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub access_type: Option<u8>,
    /// ドキュメントの例にだけある項目 (意味は書かれていない)。
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub features: Vec<u32>,
    /// 発売日 (ドキュメントの例にだけある)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub release_date: Option<String>,
    /// ドキュメントの例にだけある項目 (意味は書かれていない)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub premium: Option<bool>,
    /// 年齢の確認を出すか (ドキュメントの例にだけある)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub show_age_gate: Option<bool>,
}

int_enum! {
    /// SKU の種類。
    pub enum SkuType: u8 {
        /// 一度買えばずっと使えるもの。
        Durable = 2,
        /// 使い切るもの。
        Consumable = 3,
        /// 定期的に払うサブスクリプション。
        Subscription = 5,
        /// サブスクリプションごとに自動で作られるグループ (今は使わない)。
        SubscriptionGroup = 6,
    }
}

flags! {
    /// SKU のフラグ。
    pub struct SkuFlags: u64 {
        /// 買える。
        const AVAILABLE = 1 << 2;
        /// サーバーのサブスクリプション (買った人が 1 つのサーバーに適用し、そのサーバーの全員が使える)。
        const GUILD_SUBSCRIPTION = 1 << 7;
        /// ユーザーのサブスクリプション (買った人がすべてのサーバーで使える)。
        const USER_SUBSCRIPTION = 1 << 8;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decodes_documented_example() {
        // 公式ドキュメントの SKU の例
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
