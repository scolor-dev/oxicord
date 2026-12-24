//! エンタイトルメント (アプリの購入・利用の権利)。

use discord_model::{
    ApplicationId, CreateTestEntitlement, Entitlement, EntitlementId, GuildId, SkuId, UserId,
};

use crate::route::route;
use crate::{Auth, BearerToken, Body, Query, Request, Route};

/// `GET /applications/{application_id}/entitlements`: アプリのエンタイトルメント
/// (1 回に 100 件まで)。
#[derive(Debug, Clone)]
pub struct GetEntitlements {
    pub application_id: ApplicationId,
    /// このユーザーのものだけ。
    pub user_id: Option<UserId>,
    /// この SKU のものだけ (`,` で繋いで送る)。
    pub sku_ids: Option<Vec<SkuId>>,
    /// このサーバーのものだけ。
    pub guild_id: Option<GuildId>,
    /// この ID より前のもの。
    pub before: Option<EntitlementId>,
    /// この ID より後のもの。
    pub after: Option<EntitlementId>,
    /// 件数 (1-100。既定は 100)。
    pub limit: Option<u32>,
    /// 終わったものを除くか。
    pub exclude_ended: Option<bool>,
    /// 消されたものを除くか (既定は true)。
    pub exclude_deleted: Option<bool>,
    /// 今有効なものだけにするか (仕様にだけある)。
    pub only_active: Option<bool>,
}

impl GetEntitlements {
    #[must_use]
    pub fn new(application_id: ApplicationId) -> Self {
        Self {
            application_id,
            user_id: None,
            sku_ids: None,
            guild_id: None,
            before: None,
            after: None,
            limit: None,
            exclude_ended: None,
            exclude_deleted: None,
            only_active: None,
        }
    }
}

optional_setters!(GetEntitlements {
    user_id: UserId,
    sku_ids: Vec<SkuId>,
    guild_id: GuildId,
    before: EntitlementId,
    after: EntitlementId,
    limit: u32,
    exclude_ended: bool,
    exclude_deleted: bool,
    only_active: bool,
});

impl Request for GetEntitlements {
    type Response = Vec<Entitlement>;

    fn route(&self) -> Route {
        route!(
            GET "/applications/{application_id}/entitlements",
            application_id = self.application_id,
        )
    }

    fn query(&self, query: &mut Query) {
        query.push("user_id", &self.user_id);
        query.push_joined("sku_ids", self.sku_ids.as_deref());
        query.push("guild_id", &self.guild_id);
        query.push("before", &self.before);
        query.push("after", &self.after);
        query.push("limit", &self.limit);
        query.push("exclude_ended", &self.exclude_ended);
        query.push("exclude_deleted", &self.exclude_deleted);
        query.push("only_active", &self.only_active);
    }
}

/// `POST /applications/{application_id}/entitlements`: テスト用のエンタイトルメントを作る。
#[derive(Debug, Clone)]
pub struct CreateEntitlement {
    pub application_id: ApplicationId,
    pub body: CreateTestEntitlement,
}

impl CreateEntitlement {
    #[must_use]
    pub fn new(application_id: ApplicationId, body: CreateTestEntitlement) -> Self {
        Self {
            application_id,
            body,
        }
    }
}

impl Request for CreateEntitlement {
    type Response = Entitlement;

    fn route(&self) -> Route {
        route!(
            POST "/applications/{application_id}/entitlements",
            application_id = self.application_id,
        )
    }

    fn body(&self) -> Result<Body, serde_json::Error> {
        Body::json(&self.body)
    }
}

/// `GET /applications/{application_id}/entitlements/{entitlement_id}`: エンタイトルメントの情報。
#[derive(Debug, Clone, Copy)]
pub struct GetEntitlement {
    pub application_id: ApplicationId,
    pub entitlement_id: EntitlementId,
}

impl GetEntitlement {
    #[must_use]
    pub fn new(application_id: ApplicationId, entitlement_id: EntitlementId) -> Self {
        Self {
            application_id,
            entitlement_id,
        }
    }
}

impl Request for GetEntitlement {
    type Response = Entitlement;

    fn route(&self) -> Route {
        route!(
            GET "/applications/{application_id}/entitlements/{entitlement_id}",
            application_id = self.application_id,
            entitlement_id = self.entitlement_id,
        )
    }
}

/// `DELETE /applications/{application_id}/entitlements/{entitlement_id}`:
/// テスト用のエンタイトルメントを消す。
#[derive(Debug, Clone, Copy)]
pub struct DeleteEntitlement {
    pub application_id: ApplicationId,
    pub entitlement_id: EntitlementId,
}

impl DeleteEntitlement {
    #[must_use]
    pub fn new(application_id: ApplicationId, entitlement_id: EntitlementId) -> Self {
        Self {
            application_id,
            entitlement_id,
        }
    }
}

impl Request for DeleteEntitlement {
    type Response = ();

    fn route(&self) -> Route {
        route!(
            DELETE "/applications/{application_id}/entitlements/{entitlement_id}",
            application_id = self.application_id,
            entitlement_id = self.entitlement_id,
        )
    }
}

/// `POST /applications/{application_id}/entitlements/{entitlement_id}/consume`:
/// 消費型のエンタイトルメントを使ったことにする。
#[derive(Debug, Clone, Copy)]
pub struct ConsumeEntitlement {
    pub application_id: ApplicationId,
    pub entitlement_id: EntitlementId,
}

impl ConsumeEntitlement {
    #[must_use]
    pub fn new(application_id: ApplicationId, entitlement_id: EntitlementId) -> Self {
        Self {
            application_id,
            entitlement_id,
        }
    }
}

impl Request for ConsumeEntitlement {
    type Response = ();

    fn route(&self) -> Route {
        route!(
            POST "/applications/{application_id}/entitlements/{entitlement_id}/consume",
            application_id = self.application_id,
            entitlement_id = self.entitlement_id,
        )
    }
}

/// `GET /users/@me/applications/{application_id}/entitlements`: ユーザーのアプリでの
/// エンタイトルメント (仕様にだけある。`OAuth2` だけ)。
#[derive(Debug, Clone)]
pub struct GetCurrentUserApplicationEntitlements {
    pub application_id: ApplicationId,
    /// この SKU のものだけ (`,` で繋いで送る)。
    pub sku_ids: Option<Vec<SkuId>>,
    /// 消費済みのものを除くか。
    pub exclude_consumed: Option<bool>,
    pub token: BearerToken,
}

impl GetCurrentUserApplicationEntitlements {
    #[must_use]
    pub fn new(application_id: ApplicationId, token: impl Into<BearerToken>) -> Self {
        Self {
            application_id,
            sku_ids: None,
            exclude_consumed: None,
            token: token.into(),
        }
    }
}

optional_setters!(GetCurrentUserApplicationEntitlements {
    sku_ids: Vec<SkuId>,
    exclude_consumed: bool,
});

impl Request for GetCurrentUserApplicationEntitlements {
    type Response = Vec<Entitlement>;

    fn route(&self) -> Route {
        route!(
            GET "/users/@me/applications/{application_id}/entitlements",
            application_id = self.application_id,
        )
    }

    fn query(&self, query: &mut Query) {
        query.push_joined("sku_ids", self.sku_ids.as_deref());
        query.push("exclude_consumed", &self.exclude_consumed);
    }

    fn auth(&self) -> Auth<'_> {
        Auth::Bearer(&self.token)
    }
}
