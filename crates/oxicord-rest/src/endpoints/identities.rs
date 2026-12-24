//! Social SDK のアプリの身元 (Application Identity) とプロフィール。
//!
//! どれも仕様 (`OpenAPI`) になく、公式ドキュメント (application-identity-profile.mdx) から作る。
//! どれも bot のトークンで呼ぶ (自分のアプリの身元だけ)。相手のユーザーは、
//! `application_identities.write` のスコープでアプリを認可している必要がある。
//!
//! パスの `provider_type` と `provider_issued_user_id` は外部のシステムの文字列なので、
//! URL に入れるときに `%XX` にする。

use oxicord_model::{
    self as model, ApplicationId, ApplicationIdentities, ApplicationIdentityProfile, UserId,
};

use crate::request::percent_encode;
use crate::route::route;
use crate::{Body, Query, Request, Route};

/// `PATCH /applications/{application_id}/users/{user_id}/identities/{provider_issued_user_id}/profile`:
/// ユーザーのアプリの身元のプロフィール (ゲームの成績) を変える。
///
/// 身元がまだなければ、プロバイダーの種類が `NONE` の身元を作る (応答は 201 とプロフィール)。
/// あれば変える (応答は 204 で本文がない。None になる)。
/// 本文の `data` を入れると、前の `data` はまるごと置き換わる。
#[derive(Debug, Clone)]
pub struct UpdateApplicationIdentityProfile {
    pub application_id: ApplicationId,
    pub user_id: UserId,
    pub provider_issued_user_id: String,
    pub body: model::EditApplicationIdentityProfile,
}

impl UpdateApplicationIdentityProfile {
    #[must_use]
    pub fn new(
        application_id: ApplicationId,
        user_id: UserId,
        provider_issued_user_id: impl Into<String>,
        body: model::EditApplicationIdentityProfile,
    ) -> Self {
        Self {
            application_id,
            user_id,
            provider_issued_user_id: provider_issued_user_id.into(),
            body,
        }
    }
}

impl Request for UpdateApplicationIdentityProfile {
    type Response = Option<ApplicationIdentityProfile>;

    fn route(&self) -> Route {
        route!(
            PATCH "/applications/{application_id}/users/{user_id}/identities/{provider_issued_user_id}/profile",
            application_id = self.application_id,
            user_id = self.user_id,
            provider_issued_user_id = percent_encode(&self.provider_issued_user_id),
        )
    }

    fn body(&self) -> Result<Body, serde_json::Error> {
        Body::json(&self.body)
    }
}

/// `GET /applications/{application_id}/users/{user_id}/identities/{provider_issued_user_id}/profile`:
/// ユーザーのアプリの身元のプロフィール。
#[derive(Debug, Clone)]
pub struct GetApplicationIdentityProfile {
    pub application_id: ApplicationId,
    pub user_id: UserId,
    pub provider_issued_user_id: String,
}

impl GetApplicationIdentityProfile {
    #[must_use]
    pub fn new(
        application_id: ApplicationId,
        user_id: UserId,
        provider_issued_user_id: impl Into<String>,
    ) -> Self {
        Self {
            application_id,
            user_id,
            provider_issued_user_id: provider_issued_user_id.into(),
        }
    }
}

impl Request for GetApplicationIdentityProfile {
    type Response = ApplicationIdentityProfile;

    fn route(&self) -> Route {
        route!(
            GET "/applications/{application_id}/users/{user_id}/identities/{provider_issued_user_id}/profile",
            application_id = self.application_id,
            user_id = self.user_id,
            provider_issued_user_id = percent_encode(&self.provider_issued_user_id),
        )
    }
}

/// `GET /users/{user_id}/application-identities/{application_id}`: ユーザーのアプリの身元の一覧
/// (外部の ID を調べる。プロフィールは入らない)。
#[derive(Debug, Clone, Copy)]
pub struct GetApplicationIdentitiesByUserId {
    pub user_id: UserId,
    pub application_id: ApplicationId,
}

impl GetApplicationIdentitiesByUserId {
    #[must_use]
    pub fn new(user_id: UserId, application_id: ApplicationId) -> Self {
        Self {
            user_id,
            application_id,
        }
    }
}

impl Request for GetApplicationIdentitiesByUserId {
    type Response = ApplicationIdentities;

    fn route(&self) -> Route {
        route!(
            GET "/users/{user_id}/application-identities/{application_id}",
            user_id = self.user_id,
            application_id = self.application_id,
        )
    }
}

/// `GET /applications/{application_id}/application-identities/{provider_type}/{provider_issued_user_id}`:
/// 外部の ID から、アプリの身元の一覧を引く (Discord のユーザーの ID を知るため)。
/// 合うものがなければ `identities` は空。
#[derive(Debug, Clone)]
pub struct GetApplicationIdentitiesByExternalId {
    pub application_id: ApplicationId,
    pub provider_type: String,
    pub provider_issued_user_id: String,
    /// 同じ種類の提供元を見分ける ID。
    pub provider_id: Option<String>,
}

impl GetApplicationIdentitiesByExternalId {
    #[must_use]
    pub fn new(
        application_id: ApplicationId,
        provider_type: impl Into<String>,
        provider_issued_user_id: impl Into<String>,
    ) -> Self {
        Self {
            application_id,
            provider_type: provider_type.into(),
            provider_issued_user_id: provider_issued_user_id.into(),
            provider_id: None,
        }
    }
}

optional_setters!(GetApplicationIdentitiesByExternalId {
    provider_id: into String,
});

impl Request for GetApplicationIdentitiesByExternalId {
    type Response = ApplicationIdentities;

    fn route(&self) -> Route {
        route!(
            GET "/applications/{application_id}/application-identities/{provider_type}/{provider_issued_user_id}",
            application_id = self.application_id,
            provider_type = percent_encode(&self.provider_type),
            provider_issued_user_id = percent_encode(&self.provider_issued_user_id),
        )
    }

    fn query(&self, query: &mut Query) {
        query.push("provider_id", &self.provider_id);
    }
}

/// `POST /users/{user_id}/application-identities/{application_id}/{provider_type}/{provider_issued_user_id}/delete`:
/// アプリの身元を 1 つと、そのプロフィールを消す。
///
/// アカウントを結びつける最後の身元は消せない。プロフィールだけの `NONE` の身元は消せる。
#[derive(Debug, Clone)]
pub struct DeleteApplicationIdentity {
    pub user_id: UserId,
    pub application_id: ApplicationId,
    pub provider_type: String,
    pub provider_issued_user_id: String,
    /// 同じ種類の提供元を見分ける ID (本文の `provider_id`。None なら本文を送らない)。
    pub provider_id: Option<String>,
}

impl DeleteApplicationIdentity {
    #[must_use]
    pub fn new(
        user_id: UserId,
        application_id: ApplicationId,
        provider_type: impl Into<String>,
        provider_issued_user_id: impl Into<String>,
    ) -> Self {
        Self {
            user_id,
            application_id,
            provider_type: provider_type.into(),
            provider_issued_user_id: provider_issued_user_id.into(),
            provider_id: None,
        }
    }
}

optional_setters!(DeleteApplicationIdentity {
    provider_id: into String,
});

impl Request for DeleteApplicationIdentity {
    type Response = ();

    fn route(&self) -> Route {
        route!(
            POST "/users/{user_id}/application-identities/{application_id}/{provider_type}/{provider_issued_user_id}/delete",
            user_id = self.user_id,
            application_id = self.application_id,
            provider_type = percent_encode(&self.provider_type),
            provider_issued_user_id = percent_encode(&self.provider_issued_user_id),
        )
    }

    fn body(&self) -> Result<Body, serde_json::Error> {
        if self.provider_id.is_none() {
            return Ok(Body::Empty);
        }
        let mut body = model::DeleteApplicationIdentity::default();
        body.provider_id.clone_from(&self.provider_id);
        Body::json(&body)
    }
}
