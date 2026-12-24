//! Presences (online status and activities).
//!
//! Used both when the bot sets its own (op 3 Update Presence / the `presence` of Identify) and when
//! receiving other users' states (`PRESENCE_UPDATE`, the `presences` of `GUILD_CREATE`, and so on).

use std::fmt;

use serde::de::{self, Deserializer, MapAccess, Visitor};
use serde::ser::{SerializeStruct, Serializer};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use crate::{ApplicationId, GuildId, PartialEmoji, User, UserId};

str_enum! {
    /// An online status.
    pub enum Status {
        Online = "online",
        /// Do Not Disturb.
        Dnd = "dnd",
        /// Idle (AFK).
        Idle = "idle",
        /// Appears offline (only when setting; received as [`Status::Offline`]).
        Invisible = "invisible",
        Offline = "offline",
    }
}

/// A user's presence (the contents of `PRESENCE_UPDATE`; the `presences` of `GUILD_CREATE` and
/// `GUILD_MEMBERS_CHUNK`; the members' `presence` in `THREAD_MEMBERS_UPDATE`).
///
/// The official docs say any field may be omitted (and the types are not validated).
/// So `status` is also an `Option`, and `user` keeps everything but the ID raw in [`PresenceUser`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Presence {
    pub user: PresenceUser,
    /// The guild (omitted inside `GUILD_CREATE`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub guild_id: Option<GuildId>,
    /// The online status (one of `idle`, `dnd`, `online`, `offline`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<Status>,
    /// The current activities.
    #[serde(default)]
    pub activities: Vec<Activity>,
    /// The online status per client platform.
    #[serde(default)]
    pub client_status: ClientStatus,
}

/// The `user` of a presence. Only `id` is always present; other fields are included only when changed.
///
/// The field types are not validated either, so everything except `id` is kept as JSON.
/// Use [`PresenceUser::to_user`] to read it as a [`User`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PresenceUser {
    pub id: UserId,
    /// Fields other than `id`.
    #[serde(flatten)]
    pub other: Map<String, Value>,
}

impl PresenceUser {
    /// Reads it as a [`User`]. Returns `None` if it lacks the username and so on.
    #[must_use]
    pub fn to_user(&self) -> Option<User> {
        let mut fields = self.other.clone();
        fields.insert("id".into(), Value::String(self.id.to_string()));
        serde_json::from_value(Value::Object(fields)).ok()
    }
}

/// The online status per client platform. Offline (including invisible) platforms have no field.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct ClientStatus {
    /// The desktop app.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub desktop: Option<Status>,
    /// The mobile app.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mobile: Option<Status>,
    /// The browser (and bots).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub web: Option<Status>,
    /// The VR app.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub vr: Option<Status>,
}

/// An activity (shown as Playing / Listening to and so on).
///
/// A bot can set only `name`, `type`, `state`, and `url`. The other fields are present when receiving.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Activity {
    pub name: String,
    #[serde(rename = "type")]
    pub kind: ActivityKind,
    /// The stream URL (for [`ActivityKind::Streaming`]; Twitch and `YouTube` only).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
    /// When it was added to the session (Unix milliseconds; always present when receiving).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_at: Option<u64>,
    /// The game's start and end times.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub timestamps: Option<ActivityTimestamps>,
    /// The game's application.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub application_id: Option<ApplicationId>,
    /// Which field to show in the status text of the member list.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status_display_type: Option<StatusDisplayType>,
    /// What the user is currently doing.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub details: Option<String>,
    /// The URL opened when `details` is clicked.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub details_url: Option<String>,
    /// The party status, or the custom status text (for [`ActivityKind::Custom`]).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub state: Option<String>,
    /// The URL opened when `state` is clicked.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub state_url: Option<String>,
    /// The custom status emoji.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub emoji: Option<PartialEmoji>,
    /// The current party.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub party: Option<ActivityParty>,
    /// Images and their descriptions.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub assets: Option<ActivityAssets>,
    /// Secrets for joining and spectating via Rich Presence.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub secrets: Option<ActivitySecrets>,
    /// Whether it is an instanced game session.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub instance: Option<bool>,
    /// What the contents include.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub flags: Option<ActivityFlags>,
    /// Rich Presence buttons (up to 2).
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

    /// Creates a custom status (a short phrase such as "Doing something").
    #[must_use]
    pub fn custom(text: impl Into<String>) -> Self {
        Self {
            state: Some(text.into()),
            ..Self::new(ActivityKind::Custom, "Custom Status")
        }
    }
}

int_enum! {
    /// The type of an activity.
    pub enum ActivityKind: u8 {
        /// "Playing {name}".
        Playing = 0,
        /// "Streaming {details}".
        Streaming = 1,
        /// "Listening to {name}".
        Listening = 2,
        /// "Watching {name}".
        Watching = 3,
        /// "{emoji} {state}".
        Custom = 4,
        /// "Competing in {name}".
        Competing = 5,
    }
}

int_enum! {
    /// The field shown in the status text of the member list.
    pub enum StatusDisplayType: u8 {
        /// `name`.
        Name = 0,
        /// `state`.
        State = 1,
        /// `details`.
        Details = 2,
    }
}

/// An activity's start and end times (Unix milliseconds).
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct ActivityTimestamps {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub start: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub end: Option<u64>,
}

/// An activity's party.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct ActivityParty {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// [current size, max size].
    #[serde(skip_serializing_if = "Option::is_none")]
    pub size: Option<[u32; 2]>,
}

/// An activity's images and their descriptions.
///
/// An image is an app asset ID, or a media proxy image starting with `mp:`
/// (`https://media.discordapp.net/{after mp:}`). Users can write these values, so do not trust them as-is.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct ActivityAssets {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub large_image: Option<String>,
    /// Text shown when hovering over the large image.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub large_text: Option<String>,
    /// The URL opened when the large image is clicked.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub large_url: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub small_image: Option<String>,
    /// Text shown when hovering over the small image.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub small_text: Option<String>,
    /// The URL opened when the small image is clicked.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub small_url: Option<String>,
    /// The banner image shown in game invites.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub invite_cover_image: Option<String>,
}

/// Secrets for joining and spectating via Rich Presence.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct ActivitySecrets {
    /// Joins a party.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub join: Option<ActivitySecret>,
    /// Spectates.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub spectate: Option<ActivitySecret>,
    /// An instanced match.
    #[serde(rename = "match", skip_serializing_if = "Option::is_none")]
    pub match_: Option<ActivitySecret>,
}

secret_string! {
    /// A single secret for joining and spectating via Rich Presence. Redacted in `Debug`.
    pub struct ActivitySecret;
}

flags! {
    /// What an activity's contents include.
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

/// A Rich Presence button.
///
/// When receiving, a string (only the button text; bots cannot see the URL); when sending, an object
/// with `label` and `url`. Written as a string if `url` is `None`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ActivityButton {
    /// The button text (1-32 characters).
    pub label: String,
    /// The URL opened when clicked (1-512 characters; `None` when received).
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

            fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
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
    fn round_trips_status_as_lowercase() {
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
    fn round_trips_activity_kind_as_a_number() {
        for n in 0..=5u8 {
            let kind: ActivityKind = serde_json::from_str(&n.to_string()).unwrap();
            assert!(!matches!(kind, ActivityKind::Unknown(_)));
            assert_eq!(serde_json::to_string(&kind).unwrap(), n.to_string());
        }
        let kind: ActivityKind = serde_json::from_str("9").unwrap();
        assert_eq!(kind, ActivityKind::Unknown(9));
    }

    #[test]
    fn round_trips_activity() {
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
    fn decodes_button_labels_and_encodes_button_objects() {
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
    fn hides_secrets_in_debug() {
        let s = ActivitySecrets {
            join: Some("secret-join".into()),
            ..ActivitySecrets::default()
        };
        assert!(!format!("{s:?}").contains("secret-join"));
    }

    #[test]
    fn keeps_partial_fields_of_presence_user() {
        let p: Presence = serde_json::from_str(
            r#"{"user":{"id":"1","username":"oxicord"},"status":"idle","activities":[],
                "client_status":{"desktop":"idle"}}"#,
        )
        .unwrap();
        assert_eq!(p.user.id, UserId::new(1));
        assert_eq!(p.status, Some(Status::Idle));
        assert_eq!(p.client_status.desktop, Some(Status::Idle));
        assert_eq!(p.user.to_user().unwrap().username, "oxicord");

        let only_id: Presence = serde_json::from_str(r#"{"user":{"id":"1"}}"#).unwrap();
        assert!(only_id.user.to_user().is_none());
        assert_eq!(only_id.status, None);
    }
}
