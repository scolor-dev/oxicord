//! 埋め込みのアクティビティ (Discord の中で動くアプリ) の実行中のインスタンス。
//!
//! 項目と値は公式の仕様と公式ドキュメント (developers/resources/application.mdx の
//! Get Application Activity Instance) から。

use serde::{Deserialize, Serialize};

use crate::{ApplicationId, ChannelId, GuildId, UserId};

/// アクティビティのインスタンス (`GET /applications/{id}/activity-instances/{instance_id}`)。
///
/// interaction の応答で返る `CallbackActivityInstance` とは別のもの。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EmbeddedActivityInstance {
    pub application_id: ApplicationId,
    /// インスタンスの ID。
    pub instance_id: String,
    /// 起動ごとの ID (公式ドキュメントでは Snowflake、仕様では文字列)。
    pub launch_id: String,
    /// 動いている場所。
    pub location: ActivityLocation,
    /// つながっているユーザー。
    pub users: Vec<UserId>,
}

/// アクティビティが動いている場所。
///
/// 仕様ではサーバーのチャンネル (`GuildChannelLocation`) と DM (`PrivateChannelLocation`) で
/// 別の型だが、`guild_id` があるかだけが違うので 1 つの型にする。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ActivityLocation {
    /// 場所の ID。
    pub id: String,
    pub kind: ActivityLocationKind,
    pub channel_id: ChannelId,
    /// サーバーのチャンネルのとき、そのサーバー。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub guild_id: Option<GuildId>,
}

str_enum! {
    /// アクティビティが動いている場所の種類。
    pub enum ActivityLocationKind {
        /// サーバーのチャンネル。
        GuildChannel = "gc",
        /// DM かグループ DM。
        PrivateChannel = "pc",
        /// パーティー (仕様にだけある)。
        Party = "party",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decodes_documented_example() {
        // 公式ドキュメントの Activity Instance の例 (末尾のカンマは除いた)
        let instance: EmbeddedActivityInstance = serde_json::from_str(
            r#"{
              "application_id": "1215413995645968394",
              "instance_id": "i-1276580072400224306-gc-912952092627435520-912954213460484116",
              "launch_id": "1276580072400224306",
              "location": {
                "id": "gc-912952092627435520-912954213460484116",
                "kind": "gc",
                "channel_id": "912954213460484116",
                "guild_id": "912952092627435520"
              },
              "users": ["205519959982473217"]
            }"#,
        )
        .unwrap();
        assert_eq!(instance.location.kind, ActivityLocationKind::GuildChannel);
        assert_eq!(
            instance.location.guild_id,
            Some(GuildId::new(912_952_092_627_435_520))
        );
        assert_eq!(instance.users, vec![UserId::new(205_519_959_982_473_217)]);
    }

    #[test]
    fn decodes_private_channel_location() {
        let location: ActivityLocation =
            serde_json::from_str(r#"{"id": "pc-1", "kind": "pc", "channel_id": "1"}"#).unwrap();
        assert_eq!(location.kind, ActivityLocationKind::PrivateChannel);
        assert_eq!(location.guild_id, None);
    }
}
