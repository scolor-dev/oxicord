//! 絵文字。

use serde::{Deserialize, Serialize};

use crate::{EmojiId, Nullable, RoleId, User};

/// サーバーやアプリケーションのカスタム絵文字。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Emoji {
    pub id: EmojiId,
    pub name: String,
    /// この絵文字を使えるロール。空ならだれでも使える。
    #[serde(default)]
    pub roles: Vec<RoleId>,
    /// 絵文字を作ったユーザー (権限があるときだけ)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub user: Option<User>,
    /// `:name:` のようにコロンで囲む必要があるか。
    #[serde(default)]
    pub require_colons: bool,
    /// 連携が管理しているか。
    #[serde(default)]
    pub managed: bool,
    #[serde(default)]
    pub animated: bool,
    /// 使えるか (ブーストが減って使えなくなると `false`)。省かれたら `true`。
    #[serde(default = "crate::serde_helpers::default_true")]
    pub available: bool,
}

/// 絵文字を指すだけの最小の形 (リアクション、ボタン、オンボーディングなど)。
///
/// Unicode の絵文字は `id` が `None` で `name` に文字が入る。
/// カスタム絵文字の名前が分からないときは `name` が `None` になる。
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct PartialEmoji {
    pub id: Option<EmojiId>,
    pub name: Option<String>,
    #[serde(default)]
    pub animated: bool,
}

/// アプリケーションの絵文字の一覧 (`GET /applications/{id}/emojis`)。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ApplicationEmojis {
    pub items: Vec<Emoji>,
}

/// サーバーの絵文字を作る (`POST /guilds/{id}/emojis`)。
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct CreateEmoji {
    /// 名前 (2-32 文字)。
    pub name: String,
    /// 画像 (data URI。256 KiB まで)。
    pub image: String,
    /// この絵文字を使えるロール。省くとだれでも使える。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub roles: Option<Vec<RoleId>>,
}

/// サーバーの絵文字を変える (`PATCH /guilds/{id}/emojis/{emoji_id}`)。送った項目だけが変わる。
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct EditEmoji {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// この絵文字を使えるロール。null でだれでも使えるようにする。
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub roles: Nullable<Vec<RoleId>>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decodes_documented_example() {
        // 公式ドキュメントの Emoji の例
        let emoji: Emoji = serde_json::from_str(
            r#"{
              "id": "41771983429993937",
              "name": "LUL",
              "roles": ["41771983429993000", "41771983429993111"],
              "user": {
                "username": "Luigi",
                "discriminator": "0002",
                "id": "96008815106887111",
                "avatar": "5500909a3274e1812beb4e8de6631111",
                "public_flags": 131328
              },
              "require_colons": true,
              "managed": false,
              "animated": false
            }"#,
        )
        .unwrap();
        assert_eq!(emoji.roles.len(), 2);
        assert_eq!(emoji.user.unwrap().username, "Luigi");
        assert!(emoji.require_colons);
        assert!(emoji.available);
    }

    #[test]
    fn decodes_partial_emoji() {
        let unicode: PartialEmoji = serde_json::from_str(r#"{"id":null,"name":"🔥"}"#).unwrap();
        assert_eq!(unicode.id, None);
        assert_eq!(unicode.name.as_deref(), Some("🔥"));
        let custom: PartialEmoji =
            serde_json::from_str(r#"{"id":"41771983429993937","name":null}"#).unwrap();
        assert_eq!(custom.id, Some(EmojiId::new(41_771_983_429_993_937)));
        assert_eq!(custom.name, None);
    }
}
