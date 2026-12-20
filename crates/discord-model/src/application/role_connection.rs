//! ロールの連携 (アプリが、ユーザーの外部のアカウントの情報をロールの条件に使えるようにする)。
//!
//! 項目と値は公式の仕様と公式ドキュメント
//! (developers/resources/application-role-connection-metadata.mdx と
//! developers/resources/user.mdx の Application Role Connection) から。

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::Localizations;

/// ロールの連携の条件にする値の定義 (`GET` / `PUT /applications/{id}/role-connections/metadata`)。
///
/// 送るとき (`PUT` の本文。アプリごとに 5 つまで) も同じ型。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ApplicationRoleConnectionMetadata {
    /// 値の比べ方。
    #[serde(rename = "type")]
    pub kind: ApplicationRoleConnectionMetadataType,
    /// 値の鍵 (`a-z`, `0-9`, `_` で 1-50 文字)。
    pub key: String,
    /// 名前 (1-100 文字)。
    pub name: String,
    /// 言語ごとの名前。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name_localizations: Option<Localizations>,
    /// 説明 (1-200 文字)。
    pub description: String,
    /// 言語ごとの説明。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description_localizations: Option<Localizations>,
}

int_enum! {
    /// ロールの連携の値の比べ方 (ユーザーの値と、サーバーが決めた値を比べる)。
    pub enum ApplicationRoleConnectionMetadataType: u8 {
        /// 整数が、サーバーの値以下。
        IntegerLessThanOrEqual = 1,
        /// 整数が、サーバーの値以上。
        IntegerGreaterThanOrEqual = 2,
        /// 整数が、サーバーの値と同じ。
        IntegerEqual = 3,
        /// 整数が、サーバーの値と違う。
        IntegerNotEqual = 4,
        /// 日時 (ISO 8601) が、サーバーの値 (今日から何日前か) 以前。
        DatetimeLessThanOrEqual = 5,
        /// 日時 (ISO 8601) が、サーバーの値 (今日から何日前か) 以後。
        DatetimeGreaterThanOrEqual = 6,
        /// 真偽 (整数) が、サーバーの値 (1) と同じ。
        BooleanEqual = 7,
        /// 真偽 (整数) が、サーバーの値 (1) と違う。
        BooleanNotEqual = 8,
    }
}

/// ユーザーに付けたロールの連携
/// (`GET` / `PUT /users/@me/applications/{id}/role-connection`)。
///
/// 送るとき (`PUT` の本文) も同じ型。
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct ApplicationRoleConnection {
    /// つないだ先のサービスの名前 (50 文字まで)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub platform_name: Option<String>,
    /// つないだ先でのユーザー名 (100 文字まで)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub platform_username: Option<String>,
    /// 定義の鍵ごとの値 (文字列にしたもの。100 文字まで)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub metadata: Option<BTreeMap<String, String>>,
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Locale;

    #[test]
    fn decodes_metadata_records() {
        let records: Vec<ApplicationRoleConnectionMetadata> = serde_json::from_str(
            r#"[
              {
                "type": 2,
                "key": "matches_won",
                "name": "Matches Won",
                "name_localizations": {"ja": "勝った試合"},
                "description": "Number of matches won",
                "description_localizations": null
              },
              {
                "type": 7,
                "key": "verified",
                "name": "Verified",
                "description": "Has a verified account"
              }
            ]"#,
        )
        .unwrap();
        assert_eq!(
            records[0].kind,
            ApplicationRoleConnectionMetadataType::IntegerGreaterThanOrEqual
        );
        assert_eq!(
            records[0].name_localizations.as_ref().unwrap()[&Locale::Japanese],
            "勝った試合"
        );
        assert_eq!(records[0].description_localizations, None);
        assert_eq!(
            records[1].kind,
            ApplicationRoleConnectionMetadataType::BooleanEqual
        );
    }

    #[test]
    fn round_trips_user_role_connection() {
        let connection = ApplicationRoleConnection {
            platform_name: Some("Example Game".into()),
            platform_username: None,
            metadata: Some(BTreeMap::from([("matches_won".into(), "12".into())])),
        };
        let json = serde_json::to_value(&connection).unwrap();
        assert_eq!(
            json,
            serde_json::json!({"platform_name": "Example Game", "metadata": {"matches_won": "12"}})
        );
        let back: ApplicationRoleConnection = serde_json::from_value(json).unwrap();
        assert_eq!(back, connection);
    }
}
