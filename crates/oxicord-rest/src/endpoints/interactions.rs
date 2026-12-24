//! Responses to interactions.

use oxicord_model::{
    InteractionCallbackResponse, InteractionId, InteractionResponse, InteractionToken,
};

use crate::route::route;
use crate::{Auth, Body, File, Query, Request, Route};

/// `POST /interactions/{interaction_id}/{interaction_token}/callback`: Responds to an interaction.
///
/// Authenticates with the token in the URL (the bot token is not sent, and the global rate
/// limit does not apply). To get, edit, or delete the response message afterwards, and to send
/// followups, use the webhook endpoints ([`crate::endpoints::GetOriginalWebhookMessage`],
/// [`crate::endpoints::ExecuteWebhook`], and so on) with the application ID and the interaction
/// token.
///
/// Returns a body only when `with_response=true` (otherwise 204, which becomes `None`).
#[derive(Debug, Clone)]
pub struct CreateInteractionResponse {
    pub interaction_id: InteractionId,
    pub interaction_token: InteractionToken,
    pub body: InteractionResponse,
    /// Files to attach (when responding with a message). The `id` in the body's `attachments` is
    /// the index.
    pub files: Vec<File>,
    /// Whether to return the result of the response (the created message and so on).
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

    /// Files to attach.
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
