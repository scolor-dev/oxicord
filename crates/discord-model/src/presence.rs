//! プレゼンス (オンライン状態とアクティビティ)。
//!
//! bot が設定するとき (Gateway の op 3 / Identify) と、ほかのユーザーの状態を
//! 受け取るとき (`PRESENCE_UPDATE` など) の両方で使う。

use serde::{Deserialize, Serialize};

/// オンライン状態。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Status {
    Online,
    Idle,
    Dnd,
    /// オフラインに見せる (設定するときだけ。受け取るときは [`Status::Offline`] になる)。
    Invisible,
    Offline,
}

/// アクティビティ (Playing / Listening to などの表示)。
///
/// 受け取るときは、ここにない項目 (timestamps, assets など) は読み飛ばす。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Activity {
    pub name: String,
    #[serde(rename = "type")]
    pub kind: ActivityKind,
    /// カスタムステータスの文言 ([`ActivityKind::Custom`] のとき) や、状態の説明。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub state: Option<String>,
    /// 配信の URL ([`ActivityKind::Streaming`] のとき)。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
}

impl Activity {
    pub fn new(kind: ActivityKind, name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            kind,
            state: None,
            url: None,
        }
    }

    /// カスタムステータス (「〇〇中」のような一言)。
    pub fn custom(text: impl Into<String>) -> Self {
        Self {
            name: "Custom Status".into(),
            kind: ActivityKind::Custom,
            state: Some(text.into()),
            url: None,
        }
    }
}

/// アクティビティの種類。JSON では数値。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(from = "u8", into = "u8")]
pub enum ActivityKind {
    Playing,
    Streaming,
    Listening,
    Watching,
    Custom,
    Competing,
    /// まだ知らない種類。受け取った値をそのまま持つ。
    Unknown(u8),
}

impl From<u8> for ActivityKind {
    fn from(value: u8) -> Self {
        match value {
            0 => ActivityKind::Playing,
            1 => ActivityKind::Streaming,
            2 => ActivityKind::Listening,
            3 => ActivityKind::Watching,
            4 => ActivityKind::Custom,
            5 => ActivityKind::Competing,
            other => ActivityKind::Unknown(other),
        }
    }
}

impl From<ActivityKind> for u8 {
    fn from(kind: ActivityKind) -> Self {
        match kind {
            ActivityKind::Playing => 0,
            ActivityKind::Streaming => 1,
            ActivityKind::Listening => 2,
            ActivityKind::Watching => 3,
            ActivityKind::Custom => 4,
            ActivityKind::Competing => 5,
            ActivityKind::Unknown(other) => other,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn status_round_trips_as_lowercase() {
        for (status, json) in [
            (Status::Online, r#""online""#),
            (Status::Idle, r#""idle""#),
            (Status::Dnd, r#""dnd""#),
            (Status::Invisible, r#""invisible""#),
            (Status::Offline, r#""offline""#),
        ] {
            assert_eq!(serde_json::to_string(&status).unwrap(), json);
            assert_eq!(serde_json::from_str::<Status>(json).unwrap(), status);
        }
    }

    #[test]
    fn activity_kind_is_a_number() {
        for n in 0..=5u8 {
            let kind: ActivityKind = serde_json::from_str(&n.to_string()).unwrap();
            assert!(!matches!(kind, ActivityKind::Unknown(_)));
            assert_eq!(serde_json::to_string(&kind).unwrap(), n.to_string());
        }
        assert_eq!(
            serde_json::from_str::<ActivityKind>("4").unwrap(),
            ActivityKind::Custom
        );
    }

    #[test]
    fn keeps_unknown_activity_kind() {
        let kind: ActivityKind = serde_json::from_str("9").unwrap();
        assert_eq!(kind, ActivityKind::Unknown(9));
        assert_eq!(serde_json::to_string(&kind).unwrap(), "9");
    }

    #[test]
    fn activity_round_trips() {
        let a = Activity::custom("おやすみ中");
        let json = serde_json::to_string(&a).unwrap();
        assert_eq!(
            json,
            r#"{"name":"Custom Status","type":4,"state":"おやすみ中"}"#
        );
        assert_eq!(serde_json::from_str::<Activity>(&json).unwrap(), a);

        let a = Activity {
            url: Some("https://twitch.tv/x".into()),
            ..Activity::new(ActivityKind::Streaming, "配信")
        };
        let json = serde_json::to_string(&a).unwrap();
        assert_eq!(serde_json::from_str::<Activity>(&json).unwrap(), a);
    }

    #[test]
    fn decodes_received_activity() {
        // PRESENCE_UPDATE で届く形 (知らない項目や null を含む)
        let a: Activity = serde_json::from_str(
            r#"{"name":"Spotify","type":2,"url":null,"created_at":1700000000000,
                "details":"曲名","timestamps":{"start":1},"flags":48}"#,
        )
        .unwrap();
        assert_eq!(a, Activity::new(ActivityKind::Listening, "Spotify"));
    }
}
