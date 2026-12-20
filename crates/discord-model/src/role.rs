//! ロール。

use serde::{Deserialize, Deserializer, Serialize, Serializer};

use crate::{IntegrationId, Nullable, Permissions, RoleId, SkuId, UserId};

/// サーバーのロール。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Role {
    pub id: RoleId,
    pub name: String,
    /// 色 (0xRRGGBB、0 は色なし)。非推奨で、`colors.primary_color` と同じ値。
    pub color: u32,
    pub colors: RoleColors,
    /// メンバー一覧で分けて表示するか。
    pub hoist: bool,
    /// アイコンの画像のハッシュ。
    pub icon: Option<String>,
    /// アイコン代わりの Unicode 絵文字。
    pub unicode_emoji: Option<String>,
    /// 並び順 (同じ値なら ID 順)。
    pub position: i32,
    pub permissions: Permissions,
    /// 連携 (bot など) が管理しているか。
    pub managed: bool,
    /// メンションできるか。
    pub mentionable: bool,
    pub tags: Option<RoleTags>,
    #[serde(default)]
    pub flags: RoleFlags,
}

/// ロールの色。
///
/// 受け取るときは `primary_color` が必ずある (0 は色なし)。
/// 送るときは、`secondary_color` を入れるとグラデーション、`tertiary_color` も入れるとホログラフになる。
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct RoleColors {
    #[serde(default)]
    pub primary_color: u32,
    pub secondary_color: Option<u32>,
    pub tertiary_color: Option<u32>,
}

/// ロールの由来。
///
/// Discord は、真偽を「項目が null で入っていれば true、なければ false」で表す
/// (`premium_subscriber` など)。ここでは bool にする。
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct RoleTags {
    /// この bot のロール。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bot_id: Option<UserId>,
    /// この連携のロール。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub integration_id: Option<IntegrationId>,
    /// サーバーブースターのロールか。
    #[serde(default, with = "null_flag", skip_serializing_if = "crate::is_false")]
    pub premium_subscriber: bool,
    /// ロールのサブスクリプションの SKU (とリスティング)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subscription_listing_id: Option<SkuId>,
    /// 購入できるロールか。
    #[serde(default, with = "null_flag", skip_serializing_if = "crate::is_false")]
    pub available_for_purchase: bool,
    /// サーバーのリンクロールか。
    #[serde(default, with = "null_flag", skip_serializing_if = "crate::is_false")]
    pub guild_connections: bool,
}

/// 「null で入っていれば true」の項目。項目がないときは `default` で false になる。
mod null_flag {
    use super::{Deserialize, Deserializer, Serializer};

    pub fn deserialize<'de, D: Deserializer<'de>>(deserializer: D) -> Result<bool, D::Error> {
        // 値は null。項目があること自体が true
        Option::<()>::deserialize(deserializer).map(|_| true)
    }

    #[allow(clippy::trivially_copy_pass_by_ref)]
    pub fn serialize<S: Serializer>(_: &bool, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_none()
    }
}

flags! {
    /// ロールのフラグ。
    ///
    /// ビットは公式ドキュメント (developers/topics/permissions.md の Role Flags) から。
    pub struct RoleFlags: u64 {
        /// オンボーディングの質問でメンバーが選べる。
        const IN_PROMPT = 1 << 0;
    }
}

/// ロールを作る・変える (`POST /guilds/{id}/roles` と `PATCH /guilds/{id}/roles/{id}`)。
///
/// 入れなかった項目は、作るときは既定の値、変えるときはそのまま。
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct EditRole {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub permissions: Option<Permissions>,
    /// 色 (非推奨。`colors` を使う)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub color: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub colors: Option<RoleColors>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hoist: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mentionable: Option<bool>,
    /// アイコンの画像 (data URI)。null で消す。
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub icon: Nullable<String>,
    /// アイコン代わりの Unicode 絵文字。null で消す。
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub unicode_emoji: Nullable<String>,
}

/// ロールの並び順を変える (`PATCH /guilds/{id}/roles` の配列の要素)。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct UpdateRolePosition {
    pub id: RoleId,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub position: Option<i32>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decodes_documented_example() {
        // 公式ドキュメントのロールの例
        let role: Role = serde_json::from_str(
            r#"{
              "id": "41771983423143936",
              "name": "WE DEM BOYZZ!!!!!!",
              "color": 3447003,
              "colors": {"primary_color": 3447003, "secondary_color": null, "tertiary_color": null},
              "hoist": true,
              "icon": "cf3ced8600b777c9486c6d8d84fb4327",
              "unicode_emoji": null,
              "position": 1,
              "permissions": "66321471",
              "managed": false,
              "mentionable": false,
              "flags": 0
            }"#,
        )
        .unwrap();
        assert_eq!(role.colors.primary_color, 3_447_003);
        assert_eq!(role.colors.secondary_color, None);
        assert!(role.permissions.contains(Permissions::ADMINISTRATOR));
        assert!(role.tags.is_none());
    }

    #[test]
    fn reads_null_tags_as_true() {
        let tags: RoleTags =
            serde_json::from_str(r#"{"premium_subscriber":null,"integration_id":"5"}"#).unwrap();
        assert!(tags.premium_subscriber);
        assert!(!tags.available_for_purchase);
        assert_eq!(tags.integration_id, Some(IntegrationId::new(5)));
        assert_eq!(
            serde_json::to_string(&tags).unwrap(),
            r#"{"integration_id":"5","premium_subscriber":null}"#
        );
    }

    #[test]
    fn edit_role_sends_only_what_is_set() {
        let edit = EditRole {
            name: Some("mod".into()),
            icon: Nullable::Null,
            ..EditRole::default()
        };
        assert_eq!(
            serde_json::to_string(&edit).unwrap(),
            r#"{"name":"mod","icon":null}"#
        );
    }
}
