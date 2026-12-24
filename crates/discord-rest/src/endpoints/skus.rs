//! アプリの SKU。

use discord_model::{ApplicationId, Sku};

use crate::route::route;
use crate::{Request, Route};

/// `GET /applications/{application_id}/skus`: アプリの SKU の一覧。
///
/// 仕様 (`OpenAPI`) になく、公式ドキュメント (sku.mdx の List SKUs) から作る。
/// サブスクリプションには 2 つの SKU が見える。エンタイトルメントのテストなどには
/// `type` が `Subscription` (5) の方を使う。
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
