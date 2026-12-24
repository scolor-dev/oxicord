//! interaction への応答。

use oxicord_model::{
    InteractionCallbackResponse, InteractionId, InteractionResponse, InteractionToken,
};

use crate::route::route;
use crate::{Auth, Body, File, Query, Request, Route};

/// `POST /interactions/{interaction_id}/{interaction_token}/callback`: interaction に応答する。
///
/// URL の token で認証する (bot のトークンは送らず、グローバルのレート制限も受けない)。
/// 応答のあとのメッセージの取得・編集・削除と followup は、Webhook のエンドポイント
/// ([`crate::endpoints::GetOriginalWebhookMessage`], [`crate::endpoints::ExecuteWebhook`] など) に、
/// アプリケーションの ID と interaction のトークンを渡して使う。
///
/// 返ってくるのは `with_response=true` のときだけ (ほかは 204 で None)。
#[derive(Debug, Clone)]
pub struct CreateInteractionResponse {
    pub interaction_id: InteractionId,
    pub interaction_token: InteractionToken,
    pub body: InteractionResponse,
    /// 添付するファイル (メッセージで応答するとき)。本文の `attachments` の `id` は位置。
    pub files: Vec<File>,
    /// 応答の結果 (作られたメッセージなど) を返してもらうか。
    pub with_response: Option<bool>,
}

impl CreateInteractionResponse {
    #[must_use]
    pub fn new(
        interaction_id: InteractionId,
        interaction_token: InteractionToken,
        body: InteractionResponse,
    ) -> Self {
        Self {
            interaction_id,
            interaction_token,
            body,
            files: Vec::new(),
            with_response: None,
        }
    }

    /// 添付するファイル。
    #[must_use]
    pub fn files(mut self, files: Vec<File>) -> Self {
        self.files = files;
        self
    }
}

optional_setters!(CreateInteractionResponse {
    with_response: bool,
});

impl Request for CreateInteractionResponse {
    type Response = Option<InteractionCallbackResponse>;

    fn route(&self) -> Route {
        route!(
            POST "/interactions/{interaction_id}/{interaction_token}/callback",
            interaction_id = self.interaction_id,
            interaction_token = self.interaction_token.expose(),
        )
    }

    fn query(&self, query: &mut Query) {
        query.push("with_response", &self.with_response);
    }

    fn body(&self) -> Result<Body, serde_json::Error> {
        Body::json_with_files(&self.body, &self.files)
    }

    fn auth(&self) -> Auth<'_> {
        Auth::None
    }
}
