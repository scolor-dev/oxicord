//! アプリ (`/applications`) と、アプリの絵文字・アクティビティのインスタンス。

use oxicord_model::{
    ActivitiesAttachment, Application, ApplicationEmojis, ApplicationId, CreateEmoji,
    EditApplication, EditEmoji, EmbeddedActivityInstance, Emoji, EmojiId,
};

use crate::request::percent_encode;
use crate::route::route;
use crate::{Body, File, Form, Request, Route};

/// `GET /applications/@me`: bot のアプリの情報。
#[derive(Debug, Clone, Copy)]
pub struct GetMyApplication;

impl Request for GetMyApplication {
    type Response = Application;

    fn route(&self) -> Route {
        route!(GET "/applications/@me")
    }
}

/// `PATCH /applications/@me`: bot のアプリの設定を変える。
#[derive(Debug, Clone)]
pub struct UpdateMyApplication {
    pub body: EditApplication,
}

impl UpdateMyApplication {
    #[must_use]
    pub fn new(body: EditApplication) -> Self {
        Self { body }
    }
}

impl Request for UpdateMyApplication {
    type Response = Application;

    fn route(&self) -> Route {
        route!(PATCH "/applications/@me")
    }

    fn body(&self) -> Result<Body, serde_json::Error> {
        Body::json(&self.body)
    }
}

/// `GET /applications/{application_id}`: アプリの情報 (仕様にだけある。自分のアプリだけ)。
#[derive(Debug, Clone, Copy)]
pub struct GetApplication {
    pub application_id: ApplicationId,
}

impl GetApplication {
    #[must_use]
    pub fn new(application_id: ApplicationId) -> Self {
        Self { application_id }
    }
}

impl Request for GetApplication {
    type Response = Application;

    fn route(&self) -> Route {
        route!(GET "/applications/{application_id}", application_id = self.application_id)
    }
}

/// `PATCH /applications/{application_id}`: アプリの設定を変える (仕様にだけある)。
#[derive(Debug, Clone)]
pub struct UpdateApplication {
    pub application_id: ApplicationId,
    pub body: EditApplication,
}

impl UpdateApplication {
    #[must_use]
    pub fn new(application_id: ApplicationId, body: EditApplication) -> Self {
        Self {
            application_id,
            body,
        }
    }
}

impl Request for UpdateApplication {
    type Response = Application;

    fn route(&self) -> Route {
        route!(PATCH "/applications/{application_id}", application_id = self.application_id)
    }

    fn body(&self) -> Result<Body, serde_json::Error> {
        Body::json(&self.body)
    }
}

/// `GET /applications/{application_id}/activity-instances/{instance_id}`:
/// アクティビティのインスタンス。
#[derive(Debug, Clone)]
pub struct ApplicationsGetActivityInstance {
    pub application_id: ApplicationId,
    pub instance_id: String,
}

impl ApplicationsGetActivityInstance {
    #[must_use]
    pub fn new(application_id: ApplicationId, instance_id: impl Into<String>) -> Self {
        Self {
            application_id,
            instance_id: instance_id.into(),
        }
    }
}

impl Request for ApplicationsGetActivityInstance {
    type Response = EmbeddedActivityInstance;

    fn route(&self) -> Route {
        route!(
            GET "/applications/{application_id}/activity-instances/{instance_id}",
            application_id = self.application_id,
            instance_id = percent_encode(&self.instance_id),
        )
    }
}

/// `POST /applications/{application_id}/attachment`: アクティビティで使うファイルを上げる
/// (仕様にだけある)。
#[derive(Debug, Clone)]
pub struct UploadApplicationAttachment {
    pub application_id: ApplicationId,
    pub file: File,
}

impl UploadApplicationAttachment {
    #[must_use]
    pub fn new(application_id: ApplicationId, file: File) -> Self {
        Self {
            application_id,
            file,
        }
    }
}

impl Request for UploadApplicationAttachment {
    type Response = ActivitiesAttachment;

    fn route(&self) -> Route {
        route!(
            POST "/applications/{application_id}/attachment",
            application_id = self.application_id,
        )
    }

    fn body(&self) -> Result<Body, serde_json::Error> {
        Ok(Body::Multipart(Form::new().file("file", &self.file)))
    }
}

/// `GET /applications/{application_id}/emojis`: アプリの絵文字。
#[derive(Debug, Clone, Copy)]
pub struct ListApplicationEmojis {
    pub application_id: ApplicationId,
}

impl ListApplicationEmojis {
    #[must_use]
    pub fn new(application_id: ApplicationId) -> Self {
        Self { application_id }
    }
}

impl Request for ListApplicationEmojis {
    type Response = ApplicationEmojis;

    fn route(&self) -> Route {
        route!(
            GET "/applications/{application_id}/emojis",
            application_id = self.application_id,
        )
    }
}

/// `POST /applications/{application_id}/emojis`: アプリの絵文字を作る (`roles` は使えない)。
#[derive(Debug, Clone)]
pub struct CreateApplicationEmoji {
    pub application_id: ApplicationId,
    pub body: CreateEmoji,
}

impl CreateApplicationEmoji {
    #[must_use]
    pub fn new(application_id: ApplicationId, body: CreateEmoji) -> Self {
        Self {
            application_id,
            body,
        }
    }
}

impl Request for CreateApplicationEmoji {
    type Response = Emoji;

    fn route(&self) -> Route {
        route!(
            POST "/applications/{application_id}/emojis",
            application_id = self.application_id,
        )
    }

    fn body(&self) -> Result<Body, serde_json::Error> {
        Body::json(&self.body)
    }
}

/// `GET /applications/{application_id}/emojis/{emoji_id}`: アプリの絵文字の情報。
#[derive(Debug, Clone, Copy)]
pub struct GetApplicationEmoji {
    pub application_id: ApplicationId,
    pub emoji_id: EmojiId,
}

impl GetApplicationEmoji {
    #[must_use]
    pub fn new(application_id: ApplicationId, emoji_id: EmojiId) -> Self {
        Self {
            application_id,
            emoji_id,
        }
    }
}

impl Request for GetApplicationEmoji {
    type Response = Emoji;

    fn route(&self) -> Route {
        route!(
            GET "/applications/{application_id}/emojis/{emoji_id}",
            application_id = self.application_id,
            emoji_id = self.emoji_id,
        )
    }
}

/// `PATCH /applications/{application_id}/emojis/{emoji_id}`: アプリの絵文字の名前を変える
/// (`roles` は使えない)。
#[derive(Debug, Clone)]
pub struct UpdateApplicationEmoji {
    pub application_id: ApplicationId,
    pub emoji_id: EmojiId,
    pub body: EditEmoji,
}

impl UpdateApplicationEmoji {
    #[must_use]
    pub fn new(application_id: ApplicationId, emoji_id: EmojiId, body: EditEmoji) -> Self {
        Self {
            application_id,
            emoji_id,
            body,
        }
    }
}

impl Request for UpdateApplicationEmoji {
    type Response = Emoji;

    fn route(&self) -> Route {
        route!(
            PATCH "/applications/{application_id}/emojis/{emoji_id}",
            application_id = self.application_id,
            emoji_id = self.emoji_id,
        )
    }

    fn body(&self) -> Result<Body, serde_json::Error> {
        Body::json(&self.body)
    }
}

/// `DELETE /applications/{application_id}/emojis/{emoji_id}`: アプリの絵文字を消す。
#[derive(Debug, Clone, Copy)]
pub struct DeleteApplicationEmoji {
    pub application_id: ApplicationId,
    pub emoji_id: EmojiId,
}

impl DeleteApplicationEmoji {
    #[must_use]
    pub fn new(application_id: ApplicationId, emoji_id: EmojiId) -> Self {
        Self {
            application_id,
            emoji_id,
        }
    }
}

impl Request for DeleteApplicationEmoji {
    type Response = ();

    fn route(&self) -> Route {
        route!(
            DELETE "/applications/{application_id}/emojis/{emoji_id}",
            application_id = self.application_id,
            emoji_id = self.emoji_id,
        )
    }
}
