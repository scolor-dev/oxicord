//! プレゼンス (オンライン状態とアクティビティ)。
//!
//! bot が設定するとき (op 3 Update Presence / Identify の `presence`) と、ほかのユーザーの
//! 状態を受け取るとき (`PRESENCE_UPDATE`、`GUILD_CREATE` の `presences` など) の両方で使う。

use serde::de::{self, Deserializer, MapAccess, Visitor};
use serde::ser::{SerializeStruct, Serializer};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use crate::{ApplicationId, GuildId, PartialEmoji, User, UserId};

str_enum! {
    /// オンライン状態。
    pub enum Status {
        Online = "online",
        /// 取り込み中 (Do Not Disturb)。
        Dnd = "dnd",
        /// 退席中 (AFK)。
        Idle = "idle",
        /// オフラインに見せる (設定するときだけ。受け取るときは [`Status::Offline`] になる)。
        Invisible = "invisible",
        Offline = "offline",
    }
}

/// ユーザーのプレゼンス (`PRESENCE_UPDATE` の中身。`GUILD_CREATE` と
/// `GUILD_MEMBERS_CHUNK` の `presences`、`THREAD_MEMBERS_UPDATE` のメンバーの `presence`)。
///
/// 公式ドキュメントでは、どの項目も省かれうる (型も確かめられていない) とされている。
/// そのため `status` も `Option` にし、`user` は ID のほかを [`PresenceUser`] に生のまま持つ。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Presence {
    pub user: PresenceUser,
    /// サーバー (`GUILD_CREATE` の中では省かれる)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub guild_id: Option<GuildId>,
    /// オンライン状態 (`idle`, `dnd`, `online`, `offline` のどれか)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<Status>,
    /// いまのアクティビティ。
    #[serde(default)]
    pub activities: Vec<Activity>,
    /// 端末ごとのオンライン状態。
    #[serde(default)]
    pub client_status: ClientStatus,
}

/// プレゼンスの `user`。`id` だけが必ずあり、ほかの項目は変わったものだけが入る。
///
/// 項目の型も確かめられていないため、`id` 以外は JSON のまま持つ。
/// [`User`] として読むには [`PresenceUser::to_user`] を使う。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PresenceUser {
    pub id: UserId,
    /// `id` 以外の項目。
    #[serde(flatten)]
    pub fields: Map<String, Value>,
}

impl PresenceUser {
    /// [`User`] として読む。ユーザー名などが入っていなければ None。
    #[must_use]
    pub fn to_user(&self) -> Option<User> {
        let mut fields = self.fields.clone();
        fields.insert("id".into(), Value::String(self.id.to_string()));
        serde_json::from_value(Value::Object(fields)).ok()
    }
}

/// 端末ごとのオンライン状態。オフライン (見えない状態を含む) の端末は項目がない。
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct ClientStatus {
    /// デスクトップアプリ。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub desktop: Option<Status>,
    /// モバイルアプリ。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mobile: Option<Status>,
    /// ブラウザ (と bot)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub web: Option<Status>,
    /// VR アプリ。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub vr: Option<Status>,
}

/// アクティビティ (Playing / Listening to などの表示)。
///
/// bot が設定できるのは `name`, `type`, `state`, `url` だけ。ほかの項目は受け取るときに入る。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Activity {
    pub name: String,
    #[serde(rename = "type")]
    pub kind: ActivityKind,
    /// 配信の URL ([`ActivityKind::Streaming`] のとき。Twitch と `YouTube` だけ)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
    /// セッションに足された時刻 (Unix ミリ秒。受け取るときは必ずある)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_at: Option<u64>,
    /// ゲームの開始・終了の時刻。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub timestamps: Option<ActivityTimestamps>,
    /// ゲームのアプリケーション。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub application_id: Option<ApplicationId>,
    /// メンバー一覧のステータスの文言に、どの項目を出すか。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status_display_type: Option<StatusDisplayType>,
    /// いましていること。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub details: Option<String>,
    /// `details` を押したときに開く URL。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub details_url: Option<String>,
    /// パーティーの状態や、カスタムステータスの文言 ([`ActivityKind::Custom`] のとき)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub state: Option<String>,
    /// `state` を押したときに開く URL。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub state_url: Option<String>,
    /// カスタムステータスの絵文字。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub emoji: Option<PartialEmoji>,
    /// いまのパーティー。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub party: Option<ActivityParty>,
    /// 画像と、その説明。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub assets: Option<ActivityAssets>,
    /// Rich Presence で参加・観戦するための秘密の値。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub secrets: Option<ActivitySecrets>,
    /// インスタンスのあるゲームのセッションか。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub instance: Option<bool>,
    /// 中身に何が入っているか。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub flags: Option<ActivityFlags>,
    /// Rich Presence のボタン (2 つまで)。
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub buttons: Vec<ActivityButton>,
}

impl Activity {
    #[must_use]
    pub fn new(kind: ActivityKind, name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            kind,
            url: None,
            created_at: None,
            timestamps: None,
            application_id: None,
            status_display_type: None,
            details: None,
            details_url: None,
            state: None,
            state_url: None,
            emoji: None,
            party: None,
            assets: None,
            secrets: None,
            instance: None,
            flags: None,
            buttons: Vec::new(),
        }
    }

    /// カスタムステータス (「〇〇中」のような一言)。
    #[must_use]
    pub fn custom(text: impl Into<String>) -> Self {
        Self {
            state: Some(text.into()),
            ..Self::new(ActivityKind::Custom, "Custom Status")
        }
    }
}

int_enum! {
    /// アクティビティの種類。
    pub enum ActivityKind: u8 {
        /// 「Playing {name}」。
        Playing = 0,
        /// 「Streaming {details}」。
        Streaming = 1,
        /// 「Listening to {name}」。
        Listening = 2,
        /// 「Watching {name}」。
        Watching = 3,
        /// 「{emoji} {state}」。
        Custom = 4,
        /// 「Competing in {name}」。
        Competing = 5,
    }
}

int_enum! {
    /// メンバー一覧のステータスの文言に出す項目。
    pub enum StatusDisplayType: u8 {
        /// `name`。
        Name = 0,
        /// `state`。
        State = 1,
        /// `details`。
        Details = 2,
    }
}

/// アクティビティの開始・終了の時刻 (Unix ミリ秒)。
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct ActivityTimestamps {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub start: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub end: Option<u64>,
}

/// アクティビティのパーティー。
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct ActivityParty {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// [いまの人数, 最大の人数]。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub size: Option<[u32; 2]>,
}

/// アクティビティの画像と、その説明。
///
/// 画像はアプリのアセットの ID か、`mp:` で始まるメディアプロキシの画像
/// (`https://media.discordapp.net/{mp: のあと}`)。利用者が書ける値なので、そのまま信用しない。
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct ActivityAssets {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub large_image: Option<String>,
    /// 大きい画像に重ねたときに出す文言。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub large_text: Option<String>,
    /// 大きい画像を押したときに開く URL。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub large_url: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub small_image: Option<String>,
    /// 小さい画像に重ねたときに出す文言。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub small_text: Option<String>,
    /// 小さい画像を押したときに開く URL。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub small_url: Option<String>,
    /// ゲームの招待に出すバナーの画像。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub invite_cover_image: Option<String>,
}

/// Rich Presence で参加・観戦するための秘密の値。
#[derive(Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct ActivitySecrets {
    /// パーティーに参加する。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub join: Option<String>,
    /// 観戦する。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub spectate: Option<String>,
    /// インスタンスのある試合。
    #[serde(rename = "match", skip_serializing_if = "Option::is_none")]
    pub match_: Option<String>,
}

// 参加に使う秘密の値なので、ログに出さない
impl std::fmt::Debug for ActivitySecrets {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let hide = |v: &Option<String>| v.as_ref().map(|_| "<redacted>");
        f.debug_struct("ActivitySecrets")
            .field("join", &hide(&self.join))
            .field("spectate", &hide(&self.spectate))
            .field("match", &hide(&self.match_))
            .finish()
    }
}

flags! {
    /// アクティビティの中身に何が入っているか。
    pub struct ActivityFlags: u64 {
        const INSTANCE = 1 << 0;
        const JOIN = 1 << 1;
        const SPECTATE = 1 << 2;
        const JOIN_REQUEST = 1 << 3;
        const SYNC = 1 << 4;
        const PLAY = 1 << 5;
        const PARTY_PRIVACY_FRIENDS = 1 << 6;
        const PARTY_PRIVACY_VOICE_CHANNEL = 1 << 7;
        const EMBEDDED = 1 << 8;
    }
}

/// Rich Presence のボタン。
///
/// 受け取るときは文字列 (ボタンの文言だけ。bot は URL を見られない) で、送るときは
/// `label` と `url` を持つオブジェクト。`url` が None なら文字列として書き出す。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ActivityButton {
    /// ボタンの文言 (1-32 文字)。
    pub label: String,
    /// 押したときに開く URL (1-512 文字。受け取ったときは None)。
    pub url: Option<String>,
}

impl Serialize for ActivityButton {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match &self.url {
            None => serializer.serialize_str(&self.label),
            Some(url) => {
                let mut s = serializer.serialize_struct("ActivityButton", 2)?;
                s.serialize_field("label", &self.label)?;
                s.serialize_field("url", url)?;
                s.end()
            }
        }
    }
}

impl<'de> Deserialize<'de> for ActivityButton {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct ButtonVisitor;

        impl<'de> Visitor<'de> for ButtonVisitor {
            type Value = ActivityButton;

            fn expecting(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                f.write_str("a button label or an object with label and url")
            }

            fn visit_str<E: de::Error>(self, v: &str) -> Result<ActivityButton, E> {
                Ok(ActivityButton {
                    label: v.to_owned(),
                    url: None,
                })
            }

            fn visit_map<A: MapAccess<'de>>(self, map: A) -> Result<ActivityButton, A::Error> {
                #[derive(Deserialize)]
                struct Object {
                    label: String,
                    url: Option<String>,
                }
                let o = Object::deserialize(de::value::MapAccessDeserializer::new(map))?;
                Ok(ActivityButton {
                    label: o.label,
                    url: o.url,
                })
            }
        }

        deserializer.deserialize_any(ButtonVisitor)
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
        assert_eq!(
            serde_json::from_str::<Status>(r#""away""#).unwrap(),
            Status::Unknown("away".into())
        );
    }

    #[test]
    fn activity_kind_is_a_number() {
        for n in 0..=5u8 {
            let kind: ActivityKind = serde_json::from_str(&n.to_string()).unwrap();
            assert!(!matches!(kind, ActivityKind::Unknown(_)));
            assert_eq!(serde_json::to_string(&kind).unwrap(), n.to_string());
        }
        let kind: ActivityKind = serde_json::from_str("9").unwrap();
        assert_eq!(kind, ActivityKind::Unknown(9));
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
    fn buttons_are_labels_when_received_and_objects_when_sent() {
        let received: Vec<ActivityButton> = serde_json::from_str(r#"["見る"]"#).unwrap();
        assert_eq!(received[0].label, "見る");
        assert_eq!(received[0].url, None);
        assert_eq!(serde_json::to_string(&received).unwrap(), r#"["見る"]"#);

        let sent = ActivityButton {
            label: "見る".into(),
            url: Some("https://example.com".into()),
        };
        let json = serde_json::to_string(&sent).unwrap();
        assert_eq!(json, r#"{"label":"見る","url":"https://example.com"}"#);
        assert_eq!(serde_json::from_str::<ActivityButton>(&json).unwrap(), sent);
    }

    #[test]
    fn secrets_are_hidden_in_debug() {
        let s = ActivitySecrets {
            join: Some("secret-join".into()),
            ..ActivitySecrets::default()
        };
        assert!(!format!("{s:?}").contains("secret-join"));
    }

    #[test]
    fn presence_user_keeps_partial_fields() {
        let p: Presence = serde_json::from_str(
            r#"{"user":{"id":"1","username":"rikka"},"status":"idle","activities":[],
                "client_status":{"desktop":"idle"}}"#,
        )
        .unwrap();
        assert_eq!(p.user.id, UserId::new(1));
        assert_eq!(p.status, Some(Status::Idle));
        assert_eq!(p.client_status.desktop, Some(Status::Idle));
        assert_eq!(p.user.to_user().unwrap().username, "rikka");

        let only_id: Presence = serde_json::from_str(r#"{"user":{"id":"1"}}"#).unwrap();
        assert!(only_id.user.to_user().is_none());
        assert_eq!(only_id.status, None);
    }
}
