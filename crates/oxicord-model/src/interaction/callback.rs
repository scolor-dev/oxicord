//! Interaction responses (`POST /interactions/{id}/{token}/callback`) and their results.
//!
//! Fields and values are from the `OpenAPI` spec and the official docs
//! (developers/interactions/receiving-and-responding.mdx).

use serde::de::Error as _;
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use serde_json::Value;

use crate::{
    AllowedMentions, AttachmentRequest, ChannelId, CommandOptionChoice, Component, CreatePoll,
    Embed, GuildId, InteractionId, InteractionType, Message, MessageFlags, MessageId,
};

/// An interaction response.
///
/// For an interaction that arrived at an HTTP endpoint, it may also be returned as the HTTP response body.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub enum InteractionResponse {
    /// Responds to a `PING`.
    Pong,
    /// Responds with a message.
    ChannelMessageWithSource(InteractionMessage),
    /// Responds with a message later (the user sees "thinking").
    /// Only `flags` (`EPHEMERAL`) can be used in the contents.
    DeferredChannelMessageWithSource(Option<InteractionMessage>),
    /// Updates the message with the component later (no loading state shown; components and modals only).
    DeferredUpdateMessage,
    /// Updates the message with the component (components and modals only).
    UpdateMessage(InteractionMessage),
    /// Returns autocomplete suggestions.
    AutocompleteResult(AutocompleteResult),
    /// Opens a modal (not for `MODAL_SUBMIT` and `PING`).
    Modal(Modal),
    /// Shows a button to upgrade to premium (deprecated; only in the official docs).
    PremiumRequired,
    /// Launches the app's activity.
    LaunchActivity,
    /// Answers whether a Social SDK SKU can be purchased.
    SocialLayerSkuPurchaseEligibility(SkuPurchaseEligibility),
    /// A type not known yet. Holds the JSON as-is.
    Unknown(Value),
}

impl InteractionResponse {
    /// The type.
    ///
    /// For [`Unknown`](Self::Unknown), returns the JSON `type` as
    /// [`InteractionCallbackType::Unknown`]. Returns `None` if `type` is missing or does not fit in a u8.
    #[must_use]
    pub fn kind(&self) -> Option<InteractionCallbackType> {
        match self.known_kind() {
            Ok(kind) => Some(kind),
            Err(value) => value
                .get("type")
                .and_then(Value::as_u64)
                .and_then(|v| u8::try_from(v).ok())
                .map(InteractionCallbackType::Unknown),
        }
    }

    /// The known type. For [`Unknown`](Self::Unknown), returns the inner JSON.
    fn known_kind(&self) -> Result<InteractionCallbackType, &Value> {
        Ok(match self {
            Self::Pong => InteractionCallbackType::Pong,
            Self::ChannelMessageWithSource(_) => InteractionCallbackType::ChannelMessageWithSource,
            Self::DeferredChannelMessageWithSource(_) => {
                InteractionCallbackType::DeferredChannelMessageWithSource
            }
            Self::DeferredUpdateMessage => InteractionCallbackType::DeferredUpdateMessage,
            Self::UpdateMessage(_) => InteractionCallbackType::UpdateMessage,
            Self::AutocompleteResult(_) => {
                InteractionCallbackType::ApplicationCommandAutocompleteResult
            }
            Self::Modal(_) => InteractionCallbackType::Modal,
            Self::PremiumRequired => InteractionCallbackType::PremiumRequired,
            Self::LaunchActivity => InteractionCallbackType::LaunchActivity,
            Self::SocialLayerSkuPurchaseEligibility(_) => {
                InteractionCallbackType::SocialLayerSkuPurchaseEligibility
            }
            Self::Unknown(value) => return Err(value),
        })
    }
}

/// The shape when serializing (`type` and `data`).
#[derive(Serialize)]
struct TaggedResponse<'a, T> {
    #[serde(rename = "type")]
    kind: InteractionCallbackType,
    #[serde(skip_serializing_if = "Option::is_none")]
    data: Option<&'a T>,
}

impl Serialize for InteractionResponse {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        fn tagged<T: Serialize, S: Serializer>(
            kind: InteractionCallbackType,
            data: Option<&T>,
            serializer: S,
        ) -> Result<S::Ok, S::Error> {
            TaggedResponse { kind, data }.serialize(serializer)
        }

        // Types not known yet are written as the received JSON as-is
        let kind = match self.known_kind() {
            Ok(kind) => kind,
            Err(value) => return value.serialize(serializer),
        };
        match self {
            Self::ChannelMessageWithSource(data) | Self::UpdateMessage(data) => {
                tagged(kind, Some(data), serializer)
            }
            Self::DeferredChannelMessageWithSource(data) => tagged(kind, data.as_ref(), serializer),
            Self::AutocompleteResult(data) => tagged(kind, Some(data), serializer),
            Self::Modal(data) => tagged(kind, Some(data), serializer),
            Self::SocialLayerSkuPurchaseEligibility(data) => tagged(kind, Some(data), serializer),
            Self::Pong
            | Self::DeferredUpdateMessage
            | Self::PremiumRequired
            | Self::LaunchActivity => tagged::<(), S>(kind, None, serializer),
            Self::Unknown(_) => unreachable!("`Unknown` is written above"),
        }
    }
}

impl<'de> Deserialize<'de> for InteractionResponse {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = Value::deserialize(deserializer)?;
        let kind = value
            .get("type")
            .and_then(Value::as_u64)
            .ok_or_else(|| D::Error::missing_field("type"))?;
        let Ok(kind) = u8::try_from(kind) else {
            return Ok(Self::Unknown(value));
        };
        let data = value.get("data").filter(|d| !d.is_null()).cloned();
        let required = |data: Option<Value>| data.ok_or_else(|| D::Error::missing_field("data"));
        let read = |data: Value| InteractionMessage::deserialize(data).map_err(D::Error::custom);

        Ok(match InteractionCallbackType::from(kind) {
            InteractionCallbackType::Pong => Self::Pong,
            InteractionCallbackType::ChannelMessageWithSource => {
                Self::ChannelMessageWithSource(data.map(read).transpose()?.unwrap_or_default())
            }
            InteractionCallbackType::DeferredChannelMessageWithSource => {
                Self::DeferredChannelMessageWithSource(data.map(read).transpose()?)
            }
            InteractionCallbackType::DeferredUpdateMessage => Self::DeferredUpdateMessage,
            InteractionCallbackType::UpdateMessage => {
                Self::UpdateMessage(data.map(read).transpose()?.unwrap_or_default())
            }
            InteractionCallbackType::ApplicationCommandAutocompleteResult => {
                Self::AutocompleteResult(
                    AutocompleteResult::deserialize(required(data)?).map_err(D::Error::custom)?,
                )
            }
            InteractionCallbackType::Modal => {
                Self::Modal(Modal::deserialize(required(data)?).map_err(D::Error::custom)?)
            }
            InteractionCallbackType::PremiumRequired => Self::PremiumRequired,
            InteractionCallbackType::LaunchActivity => Self::LaunchActivity,
            InteractionCallbackType::SocialLayerSkuPurchaseEligibility => {
                Self::SocialLayerSkuPurchaseEligibility(
                    SkuPurchaseEligibility::deserialize(required(data)?)
                        .map_err(D::Error::custom)?,
                )
            }
            InteractionCallbackType::Unknown(_) => Self::Unknown(value),
        })
    }
}

int_enum! {
    /// The type of a response.
    ///
    /// Values are from the `OpenAPI` spec and the official docs (Interaction Callback Type)
    /// (`PREMIUM_REQUIRED` is only in the docs, `SOCIAL_LAYER_SKU_PURCHASE_ELIGIBILITY` only in the `OpenAPI` spec).
    pub enum InteractionCallbackType: u8 {
        /// Responds to a `PING`.
        Pong = 1,
        /// Responds with a message.
        ChannelMessageWithSource = 4,
        /// Responds with a message later.
        DeferredChannelMessageWithSource = 5,
        /// Updates the message with the component later.
        DeferredUpdateMessage = 6,
        /// Updates the message with the component.
        UpdateMessage = 7,
        /// Returns autocomplete suggestions.
        ApplicationCommandAutocompleteResult = 8,
        /// Opens a modal.
        Modal = 9,
        /// Shows a button to upgrade to premium (deprecated).
        PremiumRequired = 10,
        /// Launches an activity.
        LaunchActivity = 12,
        /// Answers whether a Social SDK SKU can be purchased.
        SocialLayerSkuPurchaseEligibility = 13,
    }
}

/// A response message (when sending, and when updating the message with the component).
///
/// Only `SUPPRESS_EMBEDS`, `EPHEMERAL`, `IS_COMPONENTS_V2`, `IS_VOICE_MESSAGE`, and
/// `SUPPRESS_NOTIFICATIONS` can be used in `flags`. `tts` and `poll` cannot be used when updating.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct InteractionMessage {
    /// Whether it is a text-to-speech message.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tts: Option<bool>,
    /// The content (up to 2000 characters).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub content: Option<String>,
    /// Embeds (up to 10).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub embeds: Option<Vec<Embed>>,
    /// Who mentions notify.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub allowed_mentions: Option<AllowedMentions>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub flags: Option<MessageFlags>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub components: Option<Vec<Component>>,
    /// Attachment info (matched with the files sent as `multipart/form-data`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub attachments: Option<Vec<AttachmentRequest>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub poll: Option<CreatePoll>,
}

/// Autocomplete suggestions.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct AutocompleteResult {
    /// The suggestions (up to 25). The value type matches the option type.
    pub choices: Vec<CommandOptionChoice>,
}

/// A modal to open.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Modal {
    /// An ID identifying the modal (1-100 characters). Delivered on submit.
    pub custom_id: String,
    /// The title (up to 45 characters).
    pub title: String,
    /// Components (labels and Markdown text; action rows in the legacy form).
    pub components: Vec<Component>,
}

/// The answer to whether a Social SDK SKU can be purchased.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct SkuPurchaseEligibility {
    pub eligible: bool,
    /// Why it cannot be purchased.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ineligible_reason: Option<SkuIneligibilityReason>,
    /// A description of why it cannot be purchased (up to 255 characters).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ineligible_reason_description: Option<String>,
}

int_enum! {
    /// Why an SKU cannot be purchased.
    pub enum SkuIneligibilityReason: u8 {
        /// Other.
        Other = 0,
        /// The user already owns the SKU or an item in its bundle.
        OwnsSkuOrBundleComponent = 1,
        /// Not purchasable in the current environment.
        PlatformRestriction = 2,
    }
}

/// The result of a response (with `with_response=true`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct InteractionCallbackResponse {
    /// The interaction responded to.
    pub interaction: InteractionCallback,
    /// What the response created (a message or an activity).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub resource: Option<InteractionCallbackResource>,
}

/// The interaction responded to.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct InteractionCallback {
    pub id: InteractionId,
    #[serde(rename = "type")]
    pub kind: InteractionType,
    /// The ID of the activity instance launched (or joined).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub activity_instance_id: Option<String>,
    /// The message created by the response.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub response_message_id: Option<MessageId>,
    /// Whether the message is loading (deferred response).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub response_message_loading: Option<bool>,
    /// Whether the message is visible only to the invoking user.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub response_message_ephemeral: Option<bool>,
    /// Not in the official docs.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub channel_id: Option<ChannelId>,
    /// Not in the official docs.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub guild_id: Option<GuildId>,
}

/// What a response created.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct InteractionCallbackResource {
    #[serde(rename = "type")]
    pub kind: InteractionCallbackType,
    /// The launched activity (for `LAUNCH_ACTIVITY`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub activity_instance: Option<CallbackActivityInstance>,
    /// The created or updated message (for `CHANNEL_MESSAGE_WITH_SOURCE` and `UPDATE_MESSAGE`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message: Option<Message>,
}

/// An activity launched by a response.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CallbackActivityInstance {
    /// The activity instance ID.
    pub id: String,
}
