//! Webhook Events (Discord から HTTP で届くイベント) の型。
//!
//! 項目と値は公式ドキュメント (developers/events/webhook-events.mdx) から。
//! 公式の仕様 (`OpenAPI`) には、イベントの名前 ([`WebhookEventType`]) しかない。
//!
//! 届く JSON は 2 重の封筒になっている。外側が [`WebhookEventPayload`] (`version`,
//! `application_id`, `type`)、その中の `event` が [`WebhookEventBody`] (`type`, `timestamp`,
//! `data`)。`data` の形はイベントの種類で変わるので、いったん JSON の値として持ち、
//! [`WebhookEventBody::decode`] で [`WebhookEvent`] にする。
//!
//! 署名の確かめと HTTP の受け口は discord-webhook-server が持つ。

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use time::format_description::well_known::{Iso8601, Rfc3339};
use time::{OffsetDateTime, PrimitiveDateTime};

use crate::{
    Application, ApplicationId, ApplicationIntegrationType, Attachment, Channel, ChannelId,
    Entitlement, GenericId, Guild, LobbyId, LobbyMessage, MessageActivity, MessageFlags, MessageId,
    MessageType, OAuth2Scope, Timestamp, User, WebhookEventType,
};

/// Webhook Events の外側の封筒 (Discord が送ってくる本文そのもの)。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct WebhookEventPayload {
    /// 形の版。いまは常に 1。
    pub version: u8,
    /// どのアプリへのイベントか。
    pub application_id: ApplicationId,
    #[serde(rename = "type")]
    pub kind: WebhookPayloadType,
    /// イベントの中身 (`PING` にはない)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub event: Option<WebhookEventBody>,
}

int_enum! {
    /// Webhook Events の封筒の種類。
    pub enum WebhookPayloadType: u8 {
        /// Discord が受け口を確かめる (204 を返せばよい)。
        Ping = 0,
        /// イベント。
        Event = 1,
    }
}

/// Webhook Events のイベントの中身。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct WebhookEventBody {
    /// イベントの種類。
    #[serde(rename = "type")]
    pub kind: WebhookEventType,
    /// イベントが起きた時刻 (ISO 8601)。
    ///
    /// 例では `2024-10-18T14:42:53.064834` のように時差が付いていない (UTC とみなす)。
    /// [`Timestamp`] は時差の付いた形しか読まないので、文字列のまま持つ。
    /// 時刻として使うときは [`WebhookEventBody::timestamp`] を使う。
    pub timestamp: String,
    /// イベントごとの中身。形は種類で変わる ([`WebhookEventBody::decode`] で読む)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<Value>,
}

impl WebhookEventBody {
    /// `timestamp` を時刻にする。時差がなければ UTC とみなす。読めなければ `None`。
    #[must_use]
    pub fn timestamp(&self) -> Option<Timestamp> {
        if let Ok(at) = OffsetDateTime::parse(&self.timestamp, &Rfc3339) {
            return Some(Timestamp::new(at));
        }
        PrimitiveDateTime::parse(&self.timestamp, &Iso8601::DEFAULT)
            .ok()
            .map(|at| Timestamp::new(at.assume_utc()))
    }

    /// `data` を、種類ごとの型にする。
    ///
    /// 知らない種類なら [`WebhookEvent::Unknown`]。知っている種類で中身が型に合わなければエラー。
    pub fn decode(&self) -> serde_json::Result<WebhookEvent> {
        WebhookEvent::from_value(self.kind.as_str(), self.data.clone().unwrap_or(Value::Null))
    }
}

/// 種類ごとの中身の型から [`WebhookEvent`] を作る。
///
/// 変種の名前は [`WebhookEventType`] の変種と同じにする (名前から変種を選ぶため)。
macro_rules! webhook_events {
    ($( $(#[$meta:meta])* $variant:ident($ty:ty), )*) => {
        /// 型の付いた Webhook Events のイベント。
        ///
        /// [`WebhookEvent::from_value`] (か [`WebhookEventBody::decode`]) で、種類と中身から作る。
        /// 知らない種類と、中身の形が書かれていない種類 (`QUEST_USER_ENROLLMENT`) は
        /// [`WebhookEvent::Unknown`] になる。
        #[derive(Debug, Clone, PartialEq)]
        #[non_exhaustive]
        pub enum WebhookEvent {
            $( $(#[$meta])* $variant($ty), )*
            /// まだ型を付けていないイベント。種類と中身をそのまま持つ。
            Unknown {
                name: String,
                data: Value,
            },
        }

        impl WebhookEvent {
            /// 種類 (`APPLICATION_AUTHORIZED` など) と、中身の JSON の値から作る。
            pub fn from_value(name: &str, data: Value) -> serde_json::Result<Self> {
                Ok(match WebhookEventType::from(name) {
                    $( WebhookEventType::$variant => Self::$variant(serde_json::from_value(data)?), )*
                    _ => Self::Unknown {
                        name: name.to_owned(),
                        data,
                    },
                })
            }

            /// 種類。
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
    /// `APPLICATION_AUTHORIZED`。アプリがサーバーかユーザーに入れられた。
    ApplicationAuthorized(Box<ApplicationAuthorized>),
    /// `APPLICATION_DEAUTHORIZED`。アプリの認可が取り消された。
    ApplicationDeauthorized(Box<ApplicationDeauthorized>),
    /// `ENTITLEMENT_CREATE`。SKU が買われた (か、与えられた)。
    EntitlementCreate(Box<Entitlement>),
    /// `ENTITLEMENT_UPDATE`。
    EntitlementUpdate(Box<Entitlement>),
    /// `ENTITLEMENT_DELETE`。
    EntitlementDelete(Box<Entitlement>),
    /// `LOBBY_MESSAGE_CREATE`。ロビーでメッセージが送られた。
    LobbyMessageCreate(Box<LobbyMessage>),
    /// `LOBBY_MESSAGE_UPDATE` (`timestamp` と `edited_timestamp` が入る)。
    LobbyMessageUpdate(Box<LobbyMessage>),
    /// `LOBBY_MESSAGE_DELETE`。
    LobbyMessageDelete(LobbyMessageDelete),
    /// `GAME_DIRECT_MESSAGE_CREATE`。Social SDK の使用中に DM が送られた。
    GameDirectMessageCreate(Box<GameDirectMessage>),
    /// `GAME_DIRECT_MESSAGE_UPDATE`。
    GameDirectMessageUpdate(Box<GameDirectMessage>),
    /// `GAME_DIRECT_MESSAGE_DELETE`。
    GameDirectMessageDelete(Box<GameDirectMessage>),
}

/// `APPLICATION_AUTHORIZED` の中身。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ApplicationAuthorized {
    /// どこに入れられたか (サーバーかユーザー)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub integration_type: Option<ApplicationIntegrationType>,
    /// 認可した人。
    pub user: User,
    /// 認可したスコープ。
    pub scopes: Vec<OAuth2Scope>,
    /// 入れられたサーバー (サーバーに入れられたときだけ)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub guild: Option<Guild>,
}

/// `APPLICATION_DEAUTHORIZED` の中身。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ApplicationDeauthorized {
    /// 認可を取り消した人。
    pub user: User,
}

/// `LOBBY_MESSAGE_DELETE` の中身。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct LobbyMessageDelete {
    /// 消されたメッセージ。
    pub id: MessageId,
    /// メッセージのあったロビー。
    pub lobby_id: LobbyId,
}

/// `GAME_DIRECT_MESSAGE_*` の中身 (Social SDK の使用中の DM)。
///
/// 公式ドキュメントでは「メッセージ (+ `lobby_id`, `channel`)」か「SDK DM メッセージ」の
/// どちらかで、例はどちらの形とも合わない (`channel` がない、`type` がない、書かれていない
/// `recipient_id` があるなど)。そこで、書かれている項目を合わせて型を付け
/// (例に合わせてほとんどを省かれうるものにする)、それ以外の項目は [`other`](Self::other) に
/// そのまま残す。`#[serde(flatten)]` を使うと読み落としを見つけられなくなるが、
/// 書かれている項目が `other` に落ちていないことは、公式ドキュメントとの突き合わせのテストで確かめる。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct GameDirectMessage {
    pub id: MessageId,
    #[serde(rename = "type", skip_serializing_if = "Option::is_none")]
    pub kind: Option<MessageType>,
    #[serde(default)]
    pub content: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub channel_id: Option<ChannelId>,
    /// 相手の情報 (`recipients`) が入ったチャンネル。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub channel: Option<Channel>,
    /// 送った人。
    pub author: User,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub timestamp: Option<Timestamp>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub edited_timestamp: Option<Timestamp>,
    #[serde(default)]
    pub flags: MessageFlags,
    /// 送ったアプリ。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub application_id: Option<ApplicationId>,
    /// ロビーにつないだチャンネルのメッセージのとき、そのロビー。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lobby_id: Option<LobbyId>,
    /// 相手 (公式ドキュメントの例にだけある。何の ID かは書かれていない)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub recipient_id: Option<GenericId>,
    #[serde(default)]
    pub attachments: Vec<Attachment>,
    /// Rich Presence の埋め込みのとき。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub activity: Option<MessageActivity>,
    /// Rich Presence の埋め込みのとき、そのアプリ (一部の項目だけ)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub application: Option<Application>,
    /// 型を付けていない項目 (メッセージの形のときの `embeds`, `components` など)。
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
        // 中身の形が書かれていないもの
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
