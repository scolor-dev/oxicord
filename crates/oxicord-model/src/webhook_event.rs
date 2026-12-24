//! Types for Webhook Events (events Discord delivers over HTTP).
//!
//! Fields and values come from the official docs (developers/events/webhook-events.mdx).
//! The `OpenAPI` spec has only the event names ([`WebhookEventType`]).
//!
//! The JSON that arrives is a double envelope. The outer one is [`WebhookEventPayload`] (`version`,
//! `application_id`, `type`), and the `event` inside it is [`WebhookEventBody`] (`type`, `timestamp`,
//! `data`). The shape of `data` depends on the event type, so it is first kept as a JSON value and
//! turned into a [`WebhookEvent`] with [`WebhookEventBody::decode`].
//!
//! Signature verification and the HTTP endpoint belong to oxicord-webhook-server.

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use time::format_description::well_known::{Iso8601, Rfc3339};
use time::{OffsetDateTime, PrimitiveDateTime};

use crate::{
    Application, ApplicationId, ApplicationIntegrationType, Attachment, Channel, ChannelId,
    Entitlement, GenericId, Guild, LobbyId, LobbyMessage, MessageActivity, MessageFlags, MessageId,
    MessageType, OAuth2Scope, Timestamp, User, WebhookEventType,
};

/// The outer envelope of Webhook Events (the body Discord sends, as is).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct WebhookEventPayload {
    /// The version of the format. Currently always 1.
    pub version: u8,
    /// The application the event is for.
    pub application_id: ApplicationId,
    #[serde(rename = "type")]
    pub kind: WebhookPayloadType,
    /// The event contents (absent for `PING`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub event: Option<WebhookEventBody>,
}

int_enum! {
    /// The type of a Webhook Events envelope.
    pub enum WebhookPayloadType: u8 {
        /// Discord checks the endpoint (returning 204 is enough).
        Ping = 0,
        /// An event.
        Event = 1,
    }
}

/// The contents of a Webhook Events event.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct WebhookEventBody {
    /// The event type.
    #[serde(rename = "type")]
    pub kind: WebhookEventType,
    /// When the event happened (ISO 8601).
    ///
    /// In the examples it has no offset, like `2024-10-18T14:42:53.064834` (treated as UTC).
    /// [`Timestamp`] only reads the form with an offset, so this is kept as a string.
    /// Use [`WebhookEventBody::timestamp`] to use it as a time.
    pub timestamp: String,
    /// The per-event contents. The shape depends on the type (read with [`WebhookEventBody::decode`]).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<Value>,
}

impl WebhookEventBody {
    /// Parses `timestamp` as a time. Treated as UTC if there is no offset. `None` if it cannot be parsed.
    #[must_use]
    pub fn timestamp(&self) -> Option<Timestamp> {
        if let Ok(at) = OffsetDateTime::parse(&self.timestamp, &Rfc3339) {
            return Some(Timestamp::new(at));
        }
        PrimitiveDateTime::parse(&self.timestamp, &Iso8601::DEFAULT)
            .ok()
            .map(|at| Timestamp::new(at.assume_utc()))
    }

    /// Converts `data` into the type for its event type.
    ///
    /// [`WebhookEvent::Unknown`] for an unknown type. An error if the type is known but the contents do not match it.
    pub fn decode(&self) -> serde_json::Result<WebhookEvent> {
        WebhookEvent::from_value(self.kind.as_str(), self.data.clone().unwrap_or(Value::Null))
    }
}

/// Builds [`WebhookEvent`] from the per-type content types.
///
/// Variant names match the variants of [`WebhookEventType`] (variants are chosen by name).
macro_rules! webhook_events {
    ($( $(#[$meta:meta])* $variant:ident($ty:ty), )*) => {
        /// A typed Webhook Events event.
        ///
        /// Built from the type and contents with [`WebhookEvent::from_value`] (or [`WebhookEventBody::decode`]).
        /// Unknown types and types whose content shape is not documented (`QUEST_USER_ENROLLMENT`)
        /// become [`WebhookEvent::Unknown`].
        #[derive(Debug, Clone, PartialEq)]
        #[non_exhaustive]
        pub enum WebhookEvent {
            $( $(#[$meta])* $variant($ty), )*
            /// An event not typed yet. Holds the type and contents as is.
            Unknown {
                name: String,
                data: Value,
            },
        }

        impl WebhookEvent {
            /// Builds it from the type (`APPLICATION_AUTHORIZED` and so on) and the JSON value of the contents.
            pub fn from_value(name: &str, data: Value) -> serde_json::Result<Self> {
                Ok(match WebhookEventType::from(name) {
                    $( WebhookEventType::$variant => Self::$variant(serde_json::from_value(data)?), )*
                    _ => Self::Unknown {
                        name: name.to_owned(),
                        data,
                    },
                })
            }

            /// The type.
            #[must_use]
            pub fn name(&self) -> WebhookEventType {
                match self {
                    $( Self::$variant(_) => WebhookEventType::$variant, )*
                    Self::Unknown { name, .. } => WebhookEventType::from(name.as_str()),
                }
            }
        }

        impl $crate::Known for WebhookEvent {
            fn is_known(&self) -> bool {
                !matches!(self, Self::Unknown { .. })
            }
        }
    };
}

webhook_events! {
    /// `APPLICATION_AUTHORIZED`. The application was added to a server or a user.
    ApplicationAuthorized(Box<ApplicationAuthorized>),
    /// `APPLICATION_DEAUTHORIZED`. The application's authorization was revoked.
    ApplicationDeauthorized(Box<ApplicationDeauthorized>),
    /// `ENTITLEMENT_CREATE`. A SKU was purchased (or granted).
    EntitlementCreate(Box<Entitlement>),
    /// `ENTITLEMENT_UPDATE`.
    EntitlementUpdate(Box<Entitlement>),
    /// `ENTITLEMENT_DELETE`.
    EntitlementDelete(Box<Entitlement>),
    /// `LOBBY_MESSAGE_CREATE`. A message was sent in a lobby.
    LobbyMessageCreate(Box<LobbyMessage>),
    /// `LOBBY_MESSAGE_UPDATE` (includes `timestamp` and `edited_timestamp`).
    LobbyMessageUpdate(Box<LobbyMessage>),
    /// `LOBBY_MESSAGE_DELETE`.
    LobbyMessageDelete(LobbyMessageDelete),
    /// `GAME_DIRECT_MESSAGE_CREATE`. A DM was sent while using the Social SDK.
    GameDirectMessageCreate(Box<GameDirectMessage>),
    /// `GAME_DIRECT_MESSAGE_UPDATE`.
    GameDirectMessageUpdate(Box<GameDirectMessage>),
    /// `GAME_DIRECT_MESSAGE_DELETE`.
    GameDirectMessageDelete(Box<GameDirectMessage>),
}

/// The contents of `APPLICATION_AUTHORIZED`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ApplicationAuthorized {
    /// Where it was added (a server or a user).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub integration_type: Option<ApplicationIntegrationType>,
    /// The user who authorized it.
    pub user: User,
    /// The authorized scopes.
    pub scopes: Vec<OAuth2Scope>,
    /// The server it was added to (only when added to a server).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub guild: Option<Guild>,
}

/// The contents of `APPLICATION_DEAUTHORIZED`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ApplicationDeauthorized {
    /// The user who revoked the authorization.
    pub user: User,
}

/// The contents of `LOBBY_MESSAGE_DELETE`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct LobbyMessageDelete {
    /// The deleted message.
    pub id: MessageId,
    /// The lobby the message was in.
    pub lobby_id: LobbyId,
}

/// The contents of `GAME_DIRECT_MESSAGE_*` (a DM while using the Social SDK).
///
/// The official docs describe it as either "a message (+ `lobby_id`, `channel`)" or "an SDK DM message",
/// and the example matches neither shape (no `channel`, no `type`, an undocumented `recipient_id`,
/// and so on). So the documented fields are combined into one type (most of them may be omitted,
/// to match the example), and every other field is kept as is in [`other`](Self::other).
/// `#[serde(flatten)]` makes missed fields impossible to detect, but a test against the official docs
/// checks that no documented field falls into `other`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct GameDirectMessage {
    pub id: MessageId,
    #[serde(rename = "type", skip_serializing_if = "Option::is_none")]
    pub kind: Option<MessageType>,
    #[serde(default)]
    pub content: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub channel_id: Option<ChannelId>,
    /// The channel, with the other party's information (`recipients`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub channel: Option<Channel>,
    /// The sender.
    pub author: User,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub timestamp: Option<Timestamp>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub edited_timestamp: Option<Timestamp>,
    #[serde(default)]
    pub flags: MessageFlags,
    /// The application that sent it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub application_id: Option<ApplicationId>,
    /// For a message in a channel linked to a lobby, that lobby.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lobby_id: Option<LobbyId>,
    /// The other party (only in the official docs' example; what the ID refers to is not documented).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub recipient_id: Option<GenericId>,
    #[serde(default)]
    pub attachments: Vec<Attachment>,
    /// For a Rich Presence embed.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub activity: Option<MessageActivity>,
    /// For a Rich Presence embed, its application (only some fields).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub application: Option<Application>,
    /// Fields not typed (such as `embeds` and `components` in the message shape).
    #[serde(flatten)]
    pub other: Map<String, Value>,
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::Known;

    fn user() -> Value {
        json!({"id": "1", "username": "a", "discriminator": "0", "global_name": null, "avatar": null})
    }

    #[test]
    fn decodes_the_ping() {
        let payload: WebhookEventPayload = serde_json::from_value(json!({
            "version": 1, "application_id": "2", "type": 0
        }))
        .unwrap();
        assert_eq!(payload.kind, WebhookPayloadType::Ping);
        assert!(payload.event.is_none());
    }

    #[test]
    fn decodes_events_by_type() {
        let payload: WebhookEventPayload = serde_json::from_value(json!({
            "version": 1,
            "application_id": "2",
            "type": 1,
            "event": {
                "type": "APPLICATION_AUTHORIZED",
                "timestamp": "2024-10-18T14:42:53.064834",
                "data": {"integration_type": 1, "scopes": ["applications.commands"], "user": user()}
            }
        }))
        .unwrap();
        let body = payload.event.unwrap();
        assert_eq!(
            body.timestamp().unwrap().unix_millis(),
            1_729_262_573_064,
            "no offset is read as UTC"
        );
        let WebhookEvent::ApplicationAuthorized(event) = body.decode().unwrap() else {
            panic!("not ApplicationAuthorized");
        };
        assert_eq!(event.scopes, [OAuth2Scope::ApplicationsCommands]);
        assert_eq!(
            event.integration_type,
            Some(ApplicationIntegrationType::UserInstall)
        );
    }

    #[test]
    fn keeps_raw_data_of_unknown_types() {
        let event = WebhookEvent::from_value("SOMETHING_NEW", json!({"x": 1})).unwrap();
        assert!(!event.is_known());
        assert_eq!(event.name(), WebhookEventType::from("SOMETHING_NEW"));
        // Those whose content shape is not documented
        let quest = WebhookEvent::from_value("QUEST_USER_ENROLLMENT", json!({})).unwrap();
        assert!(matches!(quest, WebhookEvent::Unknown { .. }));
    }

    #[test]
    fn keeps_untyped_fields_of_game_direct_messages() {
        let event = WebhookEvent::from_value(
            "GAME_DIRECT_MESSAGE_CREATE",
            json!({
                "id": "3", "type": 0, "content": "hi", "channel_id": "4",
                "author": user(), "embeds": [], "tts": false
            }),
        )
        .unwrap();
        let WebhookEvent::GameDirectMessageCreate(message) = &event else {
            panic!("not GameDirectMessageCreate");
        };
        assert_eq!(message.content, "hi");
        assert_eq!(
            message.other.keys().collect::<Vec<_>>(),
            ["embeds", "tts"],
            "untyped fields are kept"
        );
        assert_eq!(event.name(), WebhookEventType::GameDirectMessageCreate);
    }
}
