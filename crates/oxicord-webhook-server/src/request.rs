//! Turns verified bodies into typed values.

use oxicord_model::{
    ApplicationId, Interaction, InteractionResponse, InteractionType, WebhookEvent,
    WebhookEventBody, WebhookEventPayload, WebhookPayloadType,
};
use serde::Deserialize;

use crate::response::Response;
use crate::verify::{SignatureHeaders, Verifier, VerifyError};

/// What arrived at the Interactions Endpoint URL.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub enum InteractionRequest {
    /// Discord checking the endpoint (`PING`). Return [`InteractionRequest::ping_response`].
    Ping,
    /// An interaction. Answer with [`Response::interaction`] within 3 seconds.
    Interaction(Box<Interaction>),
}

impl InteractionRequest {
    /// The response to `PING` (`PONG`).
    #[must_use]
    pub fn ping_response() -> Response {
        Response::interaction(&InteractionResponse::Pong)
    }
}

/// What arrived at the Webhook Events URL. Return 204 ([`Response::no_content`]) for all of them.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub enum WebhookRequest {
    /// Discord checking the endpoint (`PING`).
    Ping,
    /// An event.
    Event(ReceivedEvent),
    /// An envelope of an unknown kind. Only acknowledge receipt.
    Other(Box<WebhookEventPayload>),
}

/// A received Webhook Events event.
#[derive(Debug, Clone, PartialEq)]
pub struct ReceivedEvent {
    /// The app the event is for.
    pub application_id: ApplicationId,
    /// The event's kind, time and body.
    pub event: WebhookEventBody,
}

impl ReceivedEvent {
    /// Decodes the body into the type for its kind ([`WebhookEventBody::decode`]).
    pub fn decode(&self) -> serde_json::Result<WebhookEvent> {
        self.event.decode()
    }
}

/// Why a request was rejected. Return [`Rejection::response`].
///
/// The display describes only this layer; follow the underlying error with `source()`.
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum Rejection {
    /// The signature could not be verified (401).
    #[error("invalid request signature")]
    Unauthorized(#[from] VerifyError),
    /// The signature is valid, but the body could not be read (400).
    #[error("unreadable body")]
    BadRequest(#[source] serde_json::Error),
}

impl Rejection {
    /// The response to return (401 or 400).
    #[must_use]
    pub fn response(&self) -> Response {
        match self {
            Self::Unauthorized(_) => Response::unauthorized(),
            Self::BadRequest(_) => Response::bad_request(),
        }
    }
}

/// Reads only the kind first (so that `PING` is answered even without all interaction fields).
#[derive(Deserialize)]
struct Kind {
    #[serde(rename = "type")]
    kind: InteractionType,
}

impl Verifier {
    /// Verifies the signature of what arrived at the Interactions Endpoint URL and types it.
    ///
    /// `body` is the received body bytes as they are.
    pub fn interaction(
        &self,
        headers: SignatureHeaders<'_>,
        body: &[u8],
    ) -> Result<InteractionRequest, Rejection> {
        self.verify(headers, body)?;
        let Kind { kind } = serde_json::from_slice(body).map_err(Rejection::BadRequest)?;
        if kind == InteractionType::Ping {
            return Ok(InteractionRequest::Ping);
        }
        let interaction = serde_json::from_slice(body).map_err(Rejection::BadRequest)?;
        Ok(InteractionRequest::Interaction(Box::new(interaction)))
    }

    /// Verifies the signature of what arrived at the Webhook Events URL and types it.
    ///
    /// The event body (`data`) is not read here (read it with [`ReceivedEvent::decode`]), so that
    /// 204 can be returned even if the body does not fit the type (otherwise Discord resends it).
    pub fn webhook_event(
        &self,
        headers: SignatureHeaders<'_>,
        body: &[u8],
    ) -> Result<WebhookRequest, Rejection> {
        self.verify(headers, body)?;
        let payload: WebhookEventPayload =
            serde_json::from_slice(body).map_err(Rejection::BadRequest)?;
        Ok(match (payload.kind, payload.event) {
            (WebhookPayloadType::Ping, _) => WebhookRequest::Ping,
            (WebhookPayloadType::Event, Some(event)) => WebhookRequest::Event(ReceivedEvent {
                application_id: payload.application_id,
                event,
            }),
            (kind, event) => WebhookRequest::Other(Box::new(WebhookEventPayload {
                kind,
                event,
                ..payload
            })),
        })
    }
}
