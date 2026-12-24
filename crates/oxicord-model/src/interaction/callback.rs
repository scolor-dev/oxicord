//! interaction への応答 (`POST /interactions/{id}/{token}/callback`) と、その結果。
//!
//! 項目と値は公式の仕様と公式ドキュメント
//! (developers/interactions/receiving-and-responding.mdx) から。

use serde::de::Error as _;
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use serde_json::Value;

use crate::{
    AllowedMentions, AttachmentRequest, ChannelId, CommandOptionChoice, Component, CreatePoll,
    Embed, GuildId, InteractionId, InteractionType, Message, MessageFlags, MessageId,
};

/// interaction への応答。
///
/// HTTP の受け口に届いた interaction には、HTTP の応答の本文として返してもよい。
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub enum InteractionResponse {
    /// `PING` に応える。
    Pong,
    /// メッセージで応える。
    ChannelMessageWithSource(InteractionMessage),
    /// あとでメッセージで応える (使った人には「考え中」と見える)。
    /// 中身は `flags` (`EPHEMERAL`) だけが使える。
    DeferredChannelMessageWithSource(Option<InteractionMessage>),
    /// あとで部品のあるメッセージを書き換える (読み込み中は見せない。部品とモーダルだけ)。
    DeferredUpdateMessage,
    /// 部品のあるメッセージを書き換える (部品とモーダルだけ)。
    UpdateMessage(InteractionMessage),
    /// オートコンプリートの候補を返す。
    AutocompleteResult(AutocompleteResult),
    /// モーダルを開く (`MODAL_SUBMIT` と `PING` には使えない)。
    Modal(Modal),
    /// 有料版へのボタンを出す (非推奨。公式ドキュメントだけにある)。
    PremiumRequired,
    /// アプリのアクティビティを始める。
    LaunchActivity,
    /// Social SDK の SKU を買えるかに答える。
    SocialLayerSkuPurchaseEligibility(SkuPurchaseEligibility),
    /// まだ知らない種類。JSON をそのまま持つ。
    Unknown(Value),
}

impl InteractionResponse {
    /// 種類。
    ///
    /// [`Unknown`](Self::Unknown) のときは JSON の `type` を
    /// [`InteractionCallbackType::Unknown`] にして返す。`type` がないか u8 に収まらないときは `None`。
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

    /// 知っている種類。[`Unknown`](Self::Unknown) のときは中の JSON を返す。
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

/// 書き出すときの形 (`type` と `data`)。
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

        // まだ知らない種類は、受け取った JSON をそのまま書く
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
    /// 応答の種類。
    ///
    /// 値は公式の仕様と公式ドキュメント (Interaction Callback Type) から
    /// (`PREMIUM_REQUIRED` はドキュメントだけ、`SOCIAL_LAYER_SKU_PURCHASE_ELIGIBILITY` は仕様だけにある)。
    pub enum InteractionCallbackType: u8 {
        /// `PING` に応える。
        Pong = 1,
        /// メッセージで応える。
        ChannelMessageWithSource = 4,
        /// あとでメッセージで応える。
        DeferredChannelMessageWithSource = 5,
        /// あとで部品のあるメッセージを書き換える。
        DeferredUpdateMessage = 6,
        /// 部品のあるメッセージを書き換える。
        UpdateMessage = 7,
        /// オートコンプリートの候補を返す。
        ApplicationCommandAutocompleteResult = 8,
        /// モーダルを開く。
        Modal = 9,
        /// 有料版へのボタンを出す (非推奨)。
        PremiumRequired = 10,
        /// アクティビティを始める。
        LaunchActivity = 12,
        /// Social SDK の SKU を買えるかに答える。
        SocialLayerSkuPurchaseEligibility = 13,
    }
}

/// 応答のメッセージ (送るときと、部品のあるメッセージを書き換えるとき)。
///
/// `flags` に使えるのは `SUPPRESS_EMBEDS`, `EPHEMERAL`, `IS_COMPONENTS_V2`,
/// `IS_VOICE_MESSAGE`, `SUPPRESS_NOTIFICATIONS` だけ。`tts` と `poll` は書き換えでは使えない。
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct InteractionMessage {
    /// 読み上げのメッセージにするか。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tts: Option<bool>,
    /// 本文 (2000 文字まで)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub content: Option<String>,
    /// 埋め込み (10 個まで)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub embeds: Option<Vec<Embed>>,
    /// メンションで通知する相手。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub allowed_mentions: Option<AllowedMentions>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub flags: Option<MessageFlags>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub components: Option<Vec<Component>>,
    /// 添付ファイルの情報 (`multipart/form-data` で送るファイルと合わせる)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub attachments: Option<Vec<AttachmentRequest>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub poll: Option<CreatePoll>,
}

/// オートコンプリートの候補。
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct AutocompleteResult {
    /// 候補 (25 個まで)。値の型はオプションの種類に合わせる。
    pub choices: Vec<CommandOptionChoice>,
}

/// 開くモーダル。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Modal {
    /// モーダルを見分ける ID (1-100 文字)。送られたときに届く。
    pub custom_id: String,
    /// 題 (45 文字まで)。
    pub title: String,
    /// 部品 (ラベル・Markdown の文、古い形ではアクションロウ)。
    pub components: Vec<Component>,
}

/// Social SDK の SKU を買えるかの答え。
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct SkuPurchaseEligibility {
    pub eligible: bool,
    /// 買えない理由。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ineligible_reason: Option<SkuIneligibilityReason>,
    /// 買えない理由の説明 (255 文字まで)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ineligible_reason_description: Option<String>,
}

int_enum! {
    /// SKU を買えない理由。
    pub enum SkuIneligibilityReason: u8 {
        /// そのほか。
        Other = 0,
        /// その SKU か、まとめ売りの中のものをもう持っている。
        OwnsSkuOrBundleComponent = 1,
        /// 使っている環境では買えない。
        PlatformRestriction = 2,
    }
}

/// 応答の結果 (`with_response=true` のとき)。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct InteractionCallbackResponse {
    /// 応答した interaction。
    pub interaction: InteractionCallback,
    /// 応答で作られたもの (メッセージやアクティビティ)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub resource: Option<InteractionCallbackResource>,
}

/// 応答した interaction。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct InteractionCallback {
    pub id: InteractionId,
    #[serde(rename = "type")]
    pub kind: InteractionType,
    /// 始めた (加わった) アクティビティのインスタンスの ID。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub activity_instance_id: Option<String>,
    /// 応答で作られたメッセージ。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub response_message_id: Option<MessageId>,
    /// メッセージが読み込み中 (あとで応える) か。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub response_message_loading: Option<bool>,
    /// メッセージが使った人にだけ見えるか。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub response_message_ephemeral: Option<bool>,
    /// 公式ドキュメントにない項目。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub channel_id: Option<ChannelId>,
    /// 公式ドキュメントにない項目。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub guild_id: Option<GuildId>,
}

/// 応答で作られたもの。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct InteractionCallbackResource {
    #[serde(rename = "type")]
    pub kind: InteractionCallbackType,
    /// 始めたアクティビティ (`LAUNCH_ACTIVITY` のとき)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub activity_instance: Option<CallbackActivityInstance>,
    /// 作った・書き換えたメッセージ (`CHANNEL_MESSAGE_WITH_SOURCE` と `UPDATE_MESSAGE` のとき)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message: Option<Message>,
}

/// 応答で始めたアクティビティ。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CallbackActivityInstance {
    /// アクティビティのインスタンスの ID。
    pub id: String,
}
