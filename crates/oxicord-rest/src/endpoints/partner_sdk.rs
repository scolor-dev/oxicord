//! Social SDK のパートナー向けのエンドポイント (仮アカウント・外部のモデレーション)。

use std::collections::BTreeMap;

use oxicord_model::{
    AccessToken, BotProvisionalAccountToken, BotUnmergeProvisionalAccount, MessageId,
    ProvisionalAccountToken, UserId,
};

use crate::route::route;
use crate::{Auth, Body, Request, Route};

/// `PUT /partner-sdk/dms/{user_id_1}/{user_id_2}/messages/{message_id}/moderation-metadata`:
/// Social SDK の DM のメッセージにモデレーションの情報を付ける (5 つまで)。
#[derive(Debug, Clone)]
pub struct UpdateUserMessageExternalModerationMetadata {
    pub user_id_1: UserId,
    pub user_id_2: UserId,
    pub message_id: MessageId,
    pub body: BTreeMap<String, String>,
}

impl UpdateUserMessageExternalModerationMetadata {
    #[must_use]
    pub fn new(
        user_id_1: UserId,
        user_id_2: UserId,
        message_id: MessageId,
        body: BTreeMap<String, String>,
    ) -> Self {
        Self {
            user_id_1,
            user_id_2,
            message_id,
            body,
        }
    }
}

impl Request for UpdateUserMessageExternalModerationMetadata {
    type Response = ();

    fn route(&self) -> Route {
        route!(
            PUT "/partner-sdk/dms/{user_id_1}/{user_id_2}/messages/{message_id}/moderation-metadata",
            user_id_1 = self.user_id_1,
            user_id_2 = self.user_id_2,
            message_id = self.message_id,
        )
    }

    fn body(&self) -> Result<Body, serde_json::Error> {
        Body::json(&self.body)
    }
}

/// `POST /partner-sdk/provisional-accounts/unmerge`: 外部の認証で、仮アカウントを
/// Discord のアカウントから切り離す (本文のクライアントの情報で認証する。bot のトークンは送らない)。
#[derive(Debug, Clone)]
pub struct PartnerSdkUnmergeProvisionalAccount {
    pub body: ProvisionalAccountToken,
}

impl PartnerSdkUnmergeProvisionalAccount {
    #[must_use]
    pub fn new(body: ProvisionalAccountToken) -> Self {
        Self { body }
    }
}

impl Request for PartnerSdkUnmergeProvisionalAccount {
    type Response = ();

    fn route(&self) -> Route {
        route!(POST "/partner-sdk/provisional-accounts/unmerge")
    }

    fn body(&self) -> Result<Body, serde_json::Error> {
        Body::json(&self.body)
    }

    fn auth(&self) -> Auth<'_> {
        Auth::None
    }
}

/// `POST /partner-sdk/provisional-accounts/unmerge/bot`: bot のトークンで、仮アカウントを
/// Discord のアカウントから切り離す。
#[derive(Debug, Clone)]
pub struct BotPartnerSdkUnmergeProvisionalAccount {
    pub body: BotUnmergeProvisionalAccount,
}

impl BotPartnerSdkUnmergeProvisionalAccount {
    #[must_use]
    pub fn new(body: BotUnmergeProvisionalAccount) -> Self {
        Self { body }
    }
}

impl Request for BotPartnerSdkUnmergeProvisionalAccount {
    type Response = ();

    fn route(&self) -> Route {
        route!(POST "/partner-sdk/provisional-accounts/unmerge/bot")
    }

    fn body(&self) -> Result<Body, serde_json::Error> {
        Body::json(&self.body)
    }
}

/// `POST /partner-sdk/token`: 外部の認証で、仮アカウントのアクセストークンを得る
/// (本文のクライアントの情報で認証する。bot のトークンは送らない)。
#[derive(Debug, Clone)]
pub struct PartnerSdkToken {
    pub body: ProvisionalAccountToken,
}

impl PartnerSdkToken {
    #[must_use]
    pub fn new(body: ProvisionalAccountToken) -> Self {
        Self { body }
    }
}

impl Request for PartnerSdkToken {
    type Response = AccessToken;

    fn route(&self) -> Route {
        route!(POST "/partner-sdk/token")
    }

    fn body(&self) -> Result<Body, serde_json::Error> {
        Body::json(&self.body)
    }

    fn auth(&self) -> Auth<'_> {
        Auth::None
    }
}

/// `POST /partner-sdk/token/bot`: bot のトークンで、仮アカウントのアクセストークンを得る。
#[derive(Debug, Clone)]
pub struct BotPartnerSdkToken {
    pub body: BotProvisionalAccountToken,
}

impl BotPartnerSdkToken {
    #[must_use]
    pub fn new(body: BotProvisionalAccountToken) -> Self {
        Self { body }
    }
}

impl Request for BotPartnerSdkToken {
    type Response = AccessToken;

    fn route(&self) -> Route {
        route!(POST "/partner-sdk/token/bot")
    }

    fn body(&self) -> Result<Body, serde_json::Error> {
        Body::json(&self.body)
    }
}
