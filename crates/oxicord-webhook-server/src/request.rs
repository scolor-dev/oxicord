//! 署名を確かめた本文を、型の付いた値にする。

use oxicord_model::{
    ApplicationId, Interaction, InteractionResponse, InteractionType, WebhookEvent,
    WebhookEventBody, WebhookEventPayload, WebhookPayloadType,
};
use serde::Deserialize;

use crate::response::Response;
use crate::verify::{SignatureHeaders, Verifier, VerifyError};

/// Interactions Endpoint URL に届いたもの。
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub enum InteractionRequest {
    /// Discord が受け口を確かめる (`PING`)。[`InteractionRequest::ping_response`] を返す。
    Ping,
    /// interaction。3 秒以内に [`Response::interaction`] で答える。
    Interaction(Box<Interaction>),
}

impl InteractionRequest {
    /// `PING` への応答 (`PONG`)。
    #[must_use]
    pub fn ping_response() -> Response {
        Response::interaction(&InteractionResponse::Pong)
    }
}

/// Webhook Events URL に届いたもの。どれにも 204 ([`Response::no_content`]) を返す。
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub enum WebhookRequest {
    /// Discord が受け口を確かめる (`PING`)。
    Ping,
    /// イベント。
    Event(ReceivedEvent),
    /// 知らない種類の封筒。受け取ったことだけを返す。
    Other(Box<WebhookEventPayload>),
}

/// 届いた Webhook Events のイベント。
#[derive(Debug, Clone, PartialEq)]
pub struct ReceivedEvent {
    /// どのアプリへのイベントか。
    pub application_id: ApplicationId,
    /// イベントの種類・時刻・中身。
    pub event: WebhookEventBody,
}

impl ReceivedEvent {
    /// 中身を、種類ごとの型にする ([`WebhookEventBody::decode`])。
    pub fn decode(&self) -> serde_json::Result<WebhookEvent> {
        self.event.decode()
    }
}

/// 受け付けなかった理由。[`Rejection::response`] を返す。
///
/// 表示には自分の層の説明だけを書き、原因のエラーは `source()` でたどる。
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum Rejection {
    /// 署名を確かめられなかった (401)。
    #[error("invalid request signature")]
    Unauthorized(#[from] VerifyError),
    /// 署名は正しいが、本文を読めなかった (400)。
    #[error("unreadable body")]
    BadRequest(#[source] serde_json::Error),
}

impl Rejection {
    /// 返す応答 (401 か 400)。
    #[must_use]
    pub fn response(&self) -> Response {
        match self {
            Self::Unauthorized(_) => Response::unauthorized(),
            Self::BadRequest(_) => Response::bad_request(),
        }
    }
}

/// 種類だけを先に読む (`PING` は interaction の項目がそろっていなくても答えるため)。
#[derive(Deserialize)]
struct Kind {
    #[serde(rename = "type")]
    kind: InteractionType,
}

impl Verifier {
    /// Interactions Endpoint URL に届いたものの署名を確かめ、型を付ける。
    ///
    /// `body` は受け取った本文のバイト列そのまま。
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

    /// Webhook Events URL に届いたものの署名を確かめ、型を付ける。
    ///
    /// イベントの中身 (`data`) はここでは読まない ([`ReceivedEvent::decode`] で読む)。
    /// 中身が型に合わなくても 204 を返せるように (返さないと Discord が送り直してくる)。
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
