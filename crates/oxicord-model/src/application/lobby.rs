//! ロビー (Social SDK で、ゲームの中のチャットなどに使う集まり)。
//!
//! 項目と値は公式の仕様と公式ドキュメント (developers/resources/lobby.mdx) から。

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::{
    AllowedMentions, ApplicationId, AttachmentRequest, Channel, ChannelId, Component, CreatePoll,
    Embed, LobbyId, MessageFlags, MessageId, MessageLobbyMember, MessageReference, MessageType,
    Nonce, Nullable, SharedClientTheme, StickerId, Timestamp, User, UserId,
};

/// ロビー。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Lobby {
    pub id: LobbyId,
    /// ロビーを作ったアプリ。
    pub application_id: ApplicationId,
    /// 自由に使える文字列の組 (合わせて 1000 文字まで)。
    pub metadata: Option<BTreeMap<String, String>>,
    pub members: Vec<LobbyMember>,
    /// 繋いだサーバーのチャンネル。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub linked_channel: Option<Box<Channel>>,
    /// フラグ (仕様にだけあり、ビットの意味は書かれていない)。
    #[serde(default)]
    pub flags: u32,
    /// このロビーのイベントを送る Webhook の URL (仕様にだけある)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub override_event_webhooks_url: Option<String>,
}

/// ロビーのメンバー。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LobbyMember {
    /// ユーザー。
    pub id: UserId,
    /// 自由に使える文字列の組 (合わせて 1000 文字まで)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub metadata: Option<BTreeMap<String, String>>,
    #[serde(default)]
    pub flags: LobbyMemberFlags,
    /// 追加の表示名 (ゲームのキャラクターの名前など。1-80 文字)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub additional_name: Option<String>,
}

flags! {
    /// ロビーのメンバーのフラグ。
    pub struct LobbyMemberFlags: u32 {
        /// テキストチャンネルをロビーに繋げる (`CanLinkLobby`)。
        const CAN_LINK_LOBBY = 1 << 0;
    }
}

/// ロビーのメンバーを足す・変える・外す。
///
/// `POST /lobbies` と `PATCH /lobbies/{id}` の `members`、`POST /lobbies/{id}/members/bulk` の
/// 要素、`PUT /lobbies/{id}/members/{user_id}` の本文 (このときは `id` を入れない) に使う。
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct EditLobbyMember {
    /// ユーザー (`PUT /lobbies/{id}/members/{user_id}` 以外では必須)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<UserId>,
    /// 自由に使える文字列の組 (25 個まで、値は 1024 文字まで)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub metadata: Option<BTreeMap<String, String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub flags: Option<LobbyMemberFlags>,
    /// 追加の表示名 (1-80 文字)。送らなければそのまま、null で消す。
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub additional_name: Nullable<String>,
    /// `true` ならロビーから外す (`POST /lobbies/{id}/members/bulk` だけ。既定は `false`)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub remove_member: Option<bool>,
}

/// ロビーを作る (`POST /lobbies`)・変える (`PATCH /lobbies/{id}`)。
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct EditLobby {
    /// 自由に使える文字列の組 (変えるときは置き換わる)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub metadata: Option<BTreeMap<String, String>>,
    /// メンバー (25 人まで。変えるときは、ここにいないメンバーは外れる)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub members: Option<Vec<EditLobbyMember>>,
    /// 誰もいなくなってから閉じるまでの秒数 (5-604800)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub idle_timeout_seconds: Option<u32>,
    /// フラグ (仕様にだけあり、1 だけ取りうる。意味は書かれていない)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub flags: Option<u32>,
    /// このロビーのイベントを送る Webhook の URL (仕様にだけある)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub override_event_webhooks_url: Option<String>,
    /// 名前 (1-100 文字。仕様にだけある)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
}

secret_string! {
    /// ロビーを見分ける秘密の文字列 (250 文字まで)。Debug は伏せ字にする。
    pub struct LobbySecret;
}

/// 秘密の文字列でロビーを作るか、あれば入る (`PUT /lobbies`。Bearer トークンで使う)。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CreateOrJoinLobby {
    /// ロビーを見分ける秘密の文字列 (250 文字まで)。
    pub secret: LobbySecret,
    /// 誰もいなくなってから閉じるまでの秒数 (5-604800)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub idle_timeout_seconds: Option<u32>,
    /// ロビーに付ける文字列の組 (今のものを置き換える)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lobby_metadata: Option<BTreeMap<String, String>>,
    /// 自分のメンバーに付ける文字列の組。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub member_metadata: Option<BTreeMap<String, String>>,
    /// フラグ (仕様にだけあり、1 だけ取りうる。意味は書かれていない)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub flags: Option<u32>,
    /// 名前 (1-100 文字。仕様にだけある)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
}

impl CreateOrJoinLobby {
    /// 秘密の文字列だけを入れて作る (ほかの項目は `None`)。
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

/// ロビーにチャンネルを繋ぐ・外す (`PATCH /lobbies/{id}/channel-linking`)。
///
/// `channel_id` がなければ (空の本文)、繋いでいるチャンネルを外す。
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct LinkLobbyChannel {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub channel_id: Option<ChannelId>,
}

/// ロビーにメッセージを送る (`POST /lobbies/{id}/messages`)。
///
/// 公式ドキュメントにあるのは `content`・`metadata`・`flags` だけ。ほかの項目は仕様にだけある
/// (チャンネルへのメッセージと同じ形)。
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct CreateLobbyMessage {
    /// 本文 (空にはできない。仕様では 4000 文字まで)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub content: Option<String>,
    /// メッセージと一緒に Social SDK に届く文字列の組 (公式ドキュメントにだけある。
    /// 繋いだチャンネルのメッセージには残らない)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub metadata: Option<BTreeMap<String, String>>,
    /// フラグ (Social SDK で付けられるものだけ)。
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

/// ロビーのメッセージ (`GET` / `POST /lobbies/{id}/messages`)。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LobbyMessage {
    pub id: MessageId,
    #[serde(rename = "type")]
    pub kind: MessageType,
    pub content: String,
    /// 送り先のロビー。
    pub lobby_id: LobbyId,
    /// メッセージの形に合わせるためのもの (`lobby_id` と同じ)。
    pub channel_id: ChannelId,
    /// 送った人。
    pub author: User,
    /// 送ったときの、送った人の追加の表示名 (なければ省かれる)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lobby_member: Option<MessageLobbyMember>,
    /// メッセージと一緒に Social SDK に届く文字列の組。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub metadata: Option<BTreeMap<String, String>>,
    /// モデレーションの情報。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub moderation_metadata: Option<BTreeMap<String, String>>,
    pub flags: MessageFlags,
    /// 送ったアプリ。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub application_id: Option<ApplicationId>,
    /// 送った時刻 (Webhook Events の `LOBBY_MESSAGE_UPDATE` の例にだけある)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub timestamp: Option<Timestamp>,
    /// 編集した時刻 (Webhook Events の `LOBBY_MESSAGE_UPDATE` の例にだけある)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub edited_timestamp: Option<Timestamp>,
}

/// ロビーに繋いだチャンネルへの招待 (1 回だけ使え、1 時間で切れる)。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LobbyInvite {
    /// 招待のコード。
    pub code: String,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decodes_documented_example() {
        // 公式ドキュメントの Lobby の例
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
