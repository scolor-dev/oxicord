//! Handling one request: checks the path and method, reads the body, verifies the signature,
//! hands it to the app and answers.

use std::convert::Infallible;
use std::sync::Arc;

use http_body_util::{BodyExt, Full, LengthLimitError, Limited};
use hyper::body::{Bytes, Incoming as Body};
use hyper::header::{ALLOW, CONTENT_LENGTH, CONTENT_TYPE, HeaderValue};
use hyper::{Method, Request};
use oxicord_model::{AutocompleteResult, InteractionResponse, InteractionType};
use tokio::sync::oneshot;
use tokio::time::Instant;

use super::config::{TimeoutAction, WebhookServerConfig};
use super::incoming::{Incoming, IncomingSender, PendingInteraction, Responder};
use crate::request::{InteractionRequest, WebhookRequest};
use crate::response::Response;
use crate::verify::SignatureHeaders;

/// What is needed to handle requests (shared across connections).
pub(crate) struct State {
    pub(crate) config: WebhookServerConfig,
    pub(crate) events: IncomingSender,
}

/// Which endpoint.
enum Endpoint {
    Interactions,
    Events,
}

pub(crate) async fn handle(
    state: Arc<State>,
    request: Request<Body>,
) -> Result<hyper::Response<Full<Bytes>>, Infallible> {
    let started = Instant::now();
    let response = route(&state, request, started).await;
    Ok(into_hyper(response))
}

async fn route(state: &State, request: Request<Body>, started: Instant) -> Reply {
    let path = request.uri().path();
    let endpoint = if state.config.interactions_path.as_deref() == Some(path) {
        Endpoint::Interactions
    } else if state.config.events_path.as_deref() == Some(path) {
        Endpoint::Events
    } else {
        return Reply::plain(Response::not_found());
    };
    if request.method() != Method::POST {
        return Reply {
            response: Response::method_not_allowed(),
            allow_post: true,
        };
    }
    let (parts, body) = request.into_parts();
    let body = match read_body(&state.config, &parts.headers, body).await {
        Ok(body) => body,
        Err(response) => return Reply::plain(response),
    };
    let headers =
        SignatureHeaders::from_fn(|name| parts.headers.get(name).and_then(|v| v.to_str().ok()));
    let response = match endpoint {
        Endpoint::Interactions => interaction(state, headers, &body, started).await,
        Endpoint::Events => event(state, headers, &body),
    };
    Reply::plain(response)
}

/// Reads the body up to the limit.
async fn read_body(
    config: &WebhookServerConfig,
    headers: &hyper::HeaderMap,
    body: Body,
) -> Result<Bytes, Response> {
    // If Content-Length tells in advance, reject without reading
    let declared = headers
        .get(CONTENT_LENGTH)
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.parse::<u64>().ok());
    if declared.is_some_and(|n| n > config.body_limit as u64) {
        return Err(Response::payload_too_large());
    }
    let read = Limited::new(body, config.body_limit).collect();
    match tokio::time::timeout(config.body_read_timeout, read).await {
        Ok(Ok(collected)) => Ok(collected.to_bytes()),
        Ok(Err(e)) if e.downcast_ref::<LengthLimitError>().is_some() => {
            Err(Response::payload_too_large())
        }
        Ok(Err(e)) => {
            tracing::debug!(
                error = &*e as &dyn std::error::Error,
                "failed to read request body"
            );
            Err(Response::bad_request())
        }
        Err(_) => Err(Response::request_timeout()),
    }
}

async fn interaction(
    state: &State,
    headers: SignatureHeaders<'_>,
    body: &[u8],
    started: Instant,
) -> Response {
    let interaction = match state.config.verifier.interaction(headers, body) {
        Ok(InteractionRequest::Ping) => {
            tracing::debug!("answered interaction ping");
            return InteractionRequest::ping_response();
        }
        Ok(InteractionRequest::Interaction(interaction)) => interaction,
        Err(rejection) => {
            // Discord deliberately sends invalid signatures to check, so keep this at debug
            tracing::debug!(
                error = &rejection as &dyn std::error::Error,
                "rejected interaction request"
            );
            return rejection.response();
        }
    };
    let kind = interaction.kind;
    let id = interaction.id;
    let deadline = started + state.config.response_timeout;
    let (tx, rx) = oneshot::channel();
    let pending = PendingInteraction {
        interaction,
        responder: Responder { tx, deadline },
    };
    if !state.events.send(Incoming::Interaction(pending)) {
        tracing::warn!(%id, "no one is receiving interactions; answering 503");
        return Response::service_unavailable();
    }
    match tokio::time::timeout_at(deadline, rx).await {
        Ok(Ok(response)) => Response::interaction(&response),
        Ok(Err(_)) => {
            tracing::warn!(%id, "interaction responder was dropped without a response");
            Response::internal_error()
        }
        Err(_) => {
            tracing::warn!(%id, action = ?state.config.on_timeout, "interaction response timed out");
            match timeout_response(state.config.on_timeout, kind) {
                Some(response) => Response::interaction(&response),
                None => Response::internal_error(),
            }
        }
    }
}

/// The response returned instead on timeout. `None` means 500.
fn timeout_response(action: TimeoutAction, kind: InteractionType) -> Option<InteractionResponse> {
    match action {
        TimeoutAction::Fail => None,
        TimeoutAction::Defer => match kind {
            InteractionType::ApplicationCommand | InteractionType::ModalSubmit => {
                Some(InteractionResponse::DeferredChannelMessageWithSource(None))
            }
            InteractionType::MessageComponent => Some(InteractionResponse::DeferredUpdateMessage),
            InteractionType::ApplicationCommandAutocomplete => Some(
                InteractionResponse::AutocompleteResult(AutocompleteResult {
                    choices: Vec::new(),
                }),
            ),
            _ => None,
        },
    }
}

fn event(state: &State, headers: SignatureHeaders<'_>, body: &[u8]) -> Response {
    match state.config.verifier.webhook_event(headers, body) {
        Ok(WebhookRequest::Ping) => {
            tracing::debug!("answered webhook event ping");
            Response::no_content()
        }
        Ok(WebhookRequest::Event(event)) => {
            let kind = event.event.kind.clone();
            if !state.events.send(Incoming::Event(event)) {
                // If it cannot be received, do not return 204 (Discord resends it)
                tracing::warn!(
                    event = kind.as_str(),
                    "no one is receiving webhook events; answering 503"
                );
                return Response::service_unavailable();
            }
            tracing::debug!(event = kind.as_str(), "received webhook event");
            Response::no_content()
        }
        Ok(other) => {
            tracing::debug!(?other, "ignored unknown webhook payload type");
            Response::no_content()
        }
        Err(rejection) => {
            tracing::debug!(
                error = &rejection as &dyn std::error::Error,
                "rejected webhook event request"
            );
            rejection.response()
        }
    }
}

/// The response, and whether to add `Allow: POST`.
struct Reply {
    response: Response,
    allow_post: bool,
}

impl Reply {
    const fn plain(response: Response) -> Self {
        Self {
            response,
            allow_post: false,
        }
    }
}

fn into_hyper(reply: Reply) -> hyper::Response<Full<Bytes>> {
    let Reply {
        response,
        allow_post,
    } = reply;
    let mut out = hyper::Response::new(Full::new(Bytes::from(response.body)));
    *out.status_mut() = hyper::StatusCode::from_u16(response.status)
        .unwrap_or(hyper::StatusCode::INTERNAL_SERVER_ERROR);
    if let Some(content_type) = response.content_type {
        out.headers_mut()
            .insert(CONTENT_TYPE, HeaderValue::from_static(content_type));
    }
    if allow_post {
        out.headers_mut()
            .insert(ALLOW, HeaderValue::from_static("POST"));
    }
    out
}
