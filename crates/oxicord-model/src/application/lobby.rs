//! Lobbies (groups in the Social SDK used for things such as in-game chat).
//!
//! Fields and values are from the `OpenAPI` spec and the official docs (developers/resources/lobby.mdx).

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::{
    AllowedMentions, ApplicationId, AttachmentRequest, Channel, ChannelId, Component, CreatePoll,
    Embed, LobbyId, MessageFlags, MessageId, MessageLobbyMember, MessageReference, MessageType,
    Nonce, Nullable, SharedClientTheme, StickerId, Timestamp, User, UserId,
};

/// A lobby.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Lobby {
    pub id: LobbyId,
    /// The app that created the lobby.
    pub application_id: ApplicationId,
    /// Free-form string pairs (up to 1000 characters in total).
    pub metadata: Option<BTreeMap<String, String>>,
    pub members: Vec<LobbyMember>,
    /// The linked guild channel.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub linked_channel: Option<Box<Channel>>,
    /// Flags (only in the `OpenAPI` spec; the meaning of the bits is not documented).
    #[serde(default)]
    pub flags: u32,
    /// The URL of the webhook that receives this lobby's events (only in the `OpenAPI` spec).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub override_event_webhooks_url: Option<String>,
}

/// A lobby member.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LobbyMember {
    /// The user.
    pub id: UserId,
    /// Free-form string pairs (up to 1000 characters in total).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub metadata: Option<BTreeMap<String, String>>,
    #[serde(default)]
    pub flags: LobbyMemberFlags,
    /// An additional display name (such as a game character's name; 1-80 characters).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub additional_name: Option<String>,
}

flags! {
    /// Lobby member flags.
    pub struct LobbyMemberFlags: u32 {
        /// Can link a text channel to the lobby (`CanLinkLobby`).
        const CAN_LINK_LOBBY = 1 << 0;
    }
}

/// Adds, updates, or removes a lobby member.
///
/// Used for `members` in `POST /lobbies` and `PATCH /lobbies/{id}`, the elements of
/// `POST /lobbies/{id}/members/bulk`, and the body of `PUT /lobbies/{id}/members/{user_id}` (without `id` there).
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct EditLobbyMember {
    /// The user (required except for `PUT /lobbies/{id}/members/{user_id}`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<UserId>,
    /// Free-form string pairs (up to 25, values up to 1024 characters).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub metadata: Option<BTreeMap<String, String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub flags: Option<LobbyMemberFlags>,
    /// An additional display name (1-80 characters). Unchanged if not sent; null removes it.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub additional_name: Nullable<String>,
    /// If `true`, removes the member from the lobby (only `POST /lobbies/{id}/members/bulk`; default `false`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub remove_member: Option<bool>,
}

/// Creates (`POST /lobbies`) or updates (`PATCH /lobbies/{id}`) a lobby.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct EditLobby {
    /// Free-form string pairs (replaced when updating).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub metadata: Option<BTreeMap<String, String>>,
    /// Members (up to 25; when updating, members not listed here are removed).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub members: Option<Vec<EditLobbyMember>>,
    /// Seconds from when it becomes empty until it closes (5-604800).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub idle_timeout_seconds: Option<u32>,
    /// Flags (only in the `OpenAPI` spec; only 1 is possible; the meaning is not documented).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub flags: Option<u32>,
    /// The URL of the webhook that receives this lobby's events (only in the `OpenAPI` spec).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub override_event_webhooks_url: Option<String>,
    /// The name (1-100 characters; only in the `OpenAPI` spec).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
}

secret_string! {
    /// A secret string identifying the lobby (up to 250 characters). Redacted in `Debug`.
    pub struct LobbySecret;
}

/// Creates a lobby by secret string, or joins it if it exists (`PUT /lobbies`; used with a Bearer token).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CreateOrJoinLobby {
    /// A secret string identifying the lobby (up to 250 characters).
    pub secret: LobbySecret,
    /// Seconds from when it becomes empty until it closes (5-604800).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub idle_timeout_seconds: Option<u32>,
    /// String pairs for the lobby (replaces the current ones).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lobby_metadata: Option<BTreeMap<String, String>>,
    /// String pairs for your own member.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub member_metadata: Option<BTreeMap<String, String>>,
    /// Flags (only in the `OpenAPI` spec; only 1 is possible; the meaning is not documented).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub flags: Option<u32>,
    /// The name (1-100 characters; only in the `OpenAPI` spec).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
}

impl CreateOrJoinLobby {
    /// Creates one with only the secret string set (other fields `None`).
    #[must_use]
    pub fn new(secret: impl Into<LobbySecret>) -> Self {
        Self {
            secret: secret.into(),
            idle_timeout_seconds: None,
            lobby_metadata: None,
            member_metadata: None,
            flags: None,
            name: None,
        }
    }
}

/// Links or unlinks a channel to a lobby (`PATCH /lobbies/{id}/channel-linking`).
///
/// Without `channel_id` (an empty body), the linked channel is unlinked.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct LinkLobbyChannel {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub channel_id: Option<ChannelId>,
}

/// Sends a message to a lobby (`POST /lobbies/{id}/messages`).
///
/// The official docs only have `content`, `metadata`, and `flags`. The other fields are only in the `OpenAPI` spec
/// (the same shape as a channel message).
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct CreateLobbyMessage {
    /// The content (cannot be empty; up to 4000 characters in the `OpenAPI` spec).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub content: Option<String>,
    /// String pairs delivered to the Social SDK with the message (only in the official docs;
    /// not kept on messages in the linked channel).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub metadata: Option<BTreeMap<String, String>>,
    /// Flags (only those settable in the Social SDK).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub flags: Option<MessageFlags>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub embeds: Option<Vec<Embed>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub allowed_mentions: Option<AllowedMentions>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sticker_ids: Option<Vec<StickerId>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub components: Option<Vec<Component>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub attachments: Option<Vec<AttachmentRequest>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub poll: Option<CreatePoll>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub shared_client_theme: Option<SharedClientTheme>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message_reference: Option<MessageReference>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub nonce: Option<Nonce>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub enforce_nonce: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tts: Option<bool>,
}

/// A lobby message (`GET` / `POST /lobbies/{id}/messages`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LobbyMessage {
    pub id: MessageId,
    #[serde(rename = "type")]
    pub kind: MessageType,
    pub content: String,
    /// The destination lobby.
    pub lobby_id: LobbyId,
    /// For matching the message shape (same as `lobby_id`).
    pub channel_id: ChannelId,
    /// The sender.
    pub author: User,
    /// The sender's additional display name at the time of sending (omitted if absent).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lobby_member: Option<MessageLobbyMember>,
    /// String pairs delivered to the Social SDK with the message.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub metadata: Option<BTreeMap<String, String>>,
    /// Moderation info.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub moderation_metadata: Option<BTreeMap<String, String>>,
    pub flags: MessageFlags,
    /// The app that sent it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub application_id: Option<ApplicationId>,
    /// When it was sent (only in the `LOBBY_MESSAGE_UPDATE` example in Webhook Events).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub timestamp: Option<Timestamp>,
    /// When it was edited (only in the `LOBBY_MESSAGE_UPDATE` example in Webhook Events).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub edited_timestamp: Option<Timestamp>,
}

/// An invite to a channel linked to a lobby (single-use, expires in 1 hour).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LobbyInvite {
    /// The invite code.
    pub code: String,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decodes_documented_example() {
        // The Lobby example from the official docs
        let lobby: Lobby = serde_json::from_str(
            r#"{
              "id": "96008815106887111",
              "application_id": "41771983429993937",
              "metadata": {"topic": "we need more redstone"},
              "members": [
                {
                  "id": "41771983429993000",
                  "metadata": null,
                  "flags": 1,
                  "additional_name": "Twindly Shimmerleaf"
                }
              ]
            }"#,
        )
        .unwrap();
        assert_eq!(lobby.id, LobbyId::new(96_008_815_106_887_111));
        assert_eq!(
            lobby.metadata.as_ref().unwrap()["topic"],
            "we need more redstone"
        );
        let member = &lobby.members[0];
        assert!(member.flags.contains(LobbyMemberFlags::CAN_LINK_LOBBY));
        assert_eq!(member.metadata, None);
        assert_eq!(
            member.additional_name.as_deref(),
            Some("Twindly Shimmerleaf")
        );
        assert!(lobby.linked_channel.is_none());
        assert_eq!(lobby.flags, 0);
    }

    #[test]
    fn encodes_member_requests() {
        let keep = EditLobbyMember {
            id: Some(UserId::new(1)),
            ..EditLobbyMember::default()
        };
        assert_eq!(
            serde_json::to_value(&keep).unwrap(),
            serde_json::json!({"id": "1"})
        );
        let clear = EditLobbyMember {
            id: Some(UserId::new(1)),
            additional_name: Nullable::Null,
            remove_member: Some(false),
            ..EditLobbyMember::default()
        };
        assert_eq!(
            serde_json::to_value(&clear).unwrap(),
            serde_json::json!({"id": "1", "additional_name": null, "remove_member": false})
        );
        assert_eq!(
            serde_json::to_value(LinkLobbyChannel::default()).unwrap(),
            serde_json::json!({})
        );
    }

    #[test]
    fn decodes_lobby_message() {
        let message: LobbyMessage = serde_json::from_str(
            r#"{
              "id": "1",
              "type": 0,
              "content": "hello",
              "lobby_id": "2",
              "channel_id": "2",
              "author": {"id": "3", "username": "a", "discriminator": "0", "avatar": null},
              "lobby_member": {"additional_name": "Knight"},
              "flags": 0,
              "application_id": "4"
            }"#,
        )
        .unwrap();
        assert_eq!(message.lobby_id, LobbyId::new(2));
        assert_eq!(message.kind, MessageType::Default);
        assert_eq!(message.lobby_member.unwrap().additional_name, "Knight");
    }

    #[test]
    fn hides_the_secret_of_create_or_join_lobby() {
        let lobby = CreateOrJoinLobby::new("secret-lobby");
        assert!(!format!("{lobby:?}").contains("secret-"), "{lobby:?}");
        assert_eq!(
            serde_json::to_value(&lobby).unwrap(),
            serde_json::json!({"secret": "secret-lobby"})
        );
    }
}
