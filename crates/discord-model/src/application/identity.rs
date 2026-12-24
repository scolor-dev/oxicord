//! Social SDK のアプリの身元 (Application Identity) と、そのプロフィール (ゲームの成績)。
//!
//! 公式の仕様にはないので、項目と値は公式ドキュメント
//! (developers/resources/application-identity-profile.mdx) から。
//! プロフィールは、Discord のユーザーのプロフィールに出す Game Stats Widgets に使われる。

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::UserId;

/// アプリの身元。外部のアカウント (ゲームの側のユーザー) と Discord のユーザーの結びつき。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ApplicationIdentity {
    pub user_id: UserId,
    /// 外部のアカウントの提供元の種類 (プロフィールだけのものは `NONE`)。
    pub provider_type: String,
    /// 同じ種類の提供元を見分ける ID (ないか空なら省かれる)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub provider_id: Option<String>,
    /// 外部のシステムでのユーザーの ID。
    pub provider_issued_user_id: String,
}

/// アプリの身元の一覧 (`{"identities": [...]}`)。
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct ApplicationIdentities {
    pub identities: Vec<ApplicationIdentity>,
}

/// アプリの身元のプロフィール。
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct ApplicationIdentityProfile {
    /// 外部のシステムでのユーザー名。
    pub username: Option<String>,
    /// ゲームが自由に使うデータ (Discord は使わない)。
    pub metadata: Option<Value>,
    /// ゲームの成績。
    pub data: Option<ProfileData>,
}

/// ゲームの成績。
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct ProfileData {
    /// 多くのゲームに共通の、決まった項目。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub primary: Option<PrimaryProfileData>,
    /// ゲームごとの項目 (30 個まで)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dynamic: Option<Vec<DynamicField>>,
}

/// 多くのゲームに共通の、決まった項目 (すべて任意)。
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct PrimaryProfileData {
    /// 今のシーズンの名前 (`Season 3` など)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub season: Option<String>,
    /// 今のランクの名前。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rank_name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rank_image: Option<ProfileMedia>,
    /// これまでで一番高いランク。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub highest_rank: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub highest_rank_image: Option<ProfileMedia>,
    /// よく使うキャラクターの名前。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub featured_played_character: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub featured_played_character_image: Option<ProfileMedia>,
    /// 遊んだ時間 (時間。小数も可)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub playtime_hours: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub total_wins: Option<u64>,
    /// 今の期間 (シーズンなど) の勝ち数。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub current_period_wins: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub total_games: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub current_period_games: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub total_kills: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub current_period_kills: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub total_assists: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub current_period_assists: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub total_deaths: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub current_period_deaths: Option<u64>,
}

/// 画像 (公開されたインターネットから取れる URL)。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProfileMedia {
    pub url: String,
}

/// ゲームごとの項目。`name` はウィジェットの編集画面で使う鍵 (プレイヤーには見えない)。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DynamicField {
    #[serde(rename = "type")]
    pub kind: DynamicFieldType,
    pub name: String,
    pub value: DynamicFieldValue,
}

impl DynamicField {
    /// 文字の項目。
    #[must_use]
    pub fn string(name: impl Into<String>, value: impl Into<String>) -> Self {
        Self {
            kind: DynamicFieldType::String,
            name: name.into(),
            value: DynamicFieldValue::String(value.into()),
        }
    }

    /// 数の項目。
    #[must_use]
    pub fn number(name: impl Into<String>, value: f64) -> Self {
        Self {
            kind: DynamicFieldType::Number,
            name: name.into(),
            value: DynamicFieldValue::Number(value),
        }
    }

    /// 画像の項目。
    #[must_use]
    pub fn media(name: impl Into<String>, url: impl Into<String>) -> Self {
        Self {
            kind: DynamicFieldType::Media,
            name: name.into(),
            value: DynamicFieldValue::Media(ProfileMedia { url: url.into() }),
        }
    }
}

int_enum! {
    /// ゲームごとの項目の種類。
    pub enum DynamicFieldType: u8 {
        /// 文字。
        String = 1,
        /// 数。
        Number = 2,
        /// 画像。
        Media = 3,
    }
}

/// ゲームごとの項目の値 (形は種類で決まる)。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
#[non_exhaustive]
pub enum DynamicFieldValue {
    String(String),
    Number(f64),
    Media(ProfileMedia),
    /// まだ知らない形。
    Unknown(Value),
}

/// プロフィールを変える (`PATCH /applications/{application.id}/users/{user.id}/identities/{provider_issued_user_id}/profile`)。
///
/// `data` を入れると、前の `data` はまるごと置き換わる (省いた項目は消える)。
/// `data` を省けば前のものが残る。
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct UpdateApplicationIdentityProfile {
    /// 外部のシステムでのユーザー名 (1024 文字まで)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub username: Option<String>,
    /// ゲームの成績 (JSON にして 10 KB まで)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<ProfileData>,
}

/// アプリの身元を消すときの本文 (任意。`POST /users/{user.id}/application-identities/...` の `delete`)。
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct DeleteApplicationIdentity {
    /// 同じ種類の提供元を見分ける ID。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub provider_id: Option<String>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decodes_the_documented_profile() {
        // 公式ドキュメントの Example Application Identity Profile Object (一部)
        let profile: ApplicationIdentityProfile = serde_json::from_str(
            r#"{
              "username": "johndoe123",
              "metadata": null,
              "data": {
                "primary": {"season": "Season 3", "playtime_hours": 69.41, "total_wins": 57,
                            "rank_image": {"url": "https://example.com/silver.png"}},
                "dynamic": [
                  {"type": 1, "name": "my_string", "value": "hello"},
                  {"type": 2, "name": "my_number", "value": 123.45},
                  {"type": 3, "name": "my_media", "value": {"url": "https://example.com/some-media.png"}}
                ]
              }
            }"#,
        )
        .unwrap();
        let data = profile.data.unwrap();
        let primary = data.primary.unwrap();
        assert_eq!(primary.playtime_hours, Some(69.41));
        assert_eq!(primary.total_wins, Some(57));
        assert_eq!(
            data.dynamic.unwrap(),
            vec![
                DynamicField::string("my_string", "hello"),
                DynamicField::number("my_number", 123.45),
                DynamicField::media("my_media", "https://example.com/some-media.png"),
            ]
        );
    }

    #[test]
    fn encodes_only_given_fields() {
        let body = UpdateApplicationIdentityProfile {
            username: Some("a".into()),
            data: None,
        };
        assert_eq!(serde_json::to_string(&body).unwrap(), r#"{"username":"a"}"#);
        assert_eq!(
            serde_json::to_string(&DeleteApplicationIdentity::default()).unwrap(),
            "{}"
        );
    }
}
