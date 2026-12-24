//! Messages and their component types.
//!
//! The message itself ([`Message`]) is in this file.
//!
//! - `attachment`: attachments.
//! - `component`: message and modal components (buttons, select menus, text, and so on).
//! - `embed`: embeds.
//! - `poll`: polls.
//! - `reaction`: reactions.
//! - `request`: bodies for sending and editing messages.
//! - `search`: searching and listing messages and threads.

mod attachment;
mod component;
mod embed;
mod poll;
mod reaction;
mod request;
mod search;

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

pub use attachment::{ActivitiesAttachment, Attachment, AttachmentFlags};
pub use component::{
    ActionRow, Button, ButtonStyle, Checkbox, CheckboxGroup, Collapsible, CollapsibleItem,
    ColorPicker, Component, ComponentType, Container, ContentScanFlags, ContentScanMetadata,
    FileDisplay, FileUpload, Label, MediaGallery, MediaGalleryItem, MenuActionItem,
    MenuActionItemStyle, OverflowMenu, OverflowMenuGroup, RadioGroup, Section, SelectMenu,
    SelectOption, Separator, SeparatorSpacing, TextDisplay, TextInput, TextInputStyle, Thumbnail,
    ThumbnailSize, UnfurledMedia, UnfurledMediaFlags,
};
pub use embed::{
    Embed, EmbedAudio, EmbedAuthor, EmbedField, EmbedFlags, EmbedFooter, EmbedMedia,
    EmbedMediaFlags, EmbedProvider, EmbedType,
};
pub use poll::{
    CreatePoll, Poll, PollAnswer, PollAnswerCount, PollAnswerVoters, PollLayoutType, PollMedia,
    PollResults,
};
pub use reaction::{Reaction, ReactionCountDetails, ReactionType};
pub use request::{
    AllowedMentionType, AllowedMentions, AttachmentRequest, BulkDeleteMessageIds, CreateMessage,
    EditMessage,
};
pub use search::{
    AuthorType, MessageSearchResults, SearchEmbedType, SearchHas, SearchIndexNotReady,
    SearchResult, ThreadList, ThreadSearchTags,
};

use crate::{
    Application, ApplicationId, AttachmentId, AuthorizingIntegrationOwners, Channel, ChannelId,
    ChannelType, GenericId, GuildId, InteractionId, InteractionType, Member, MessageId, Nullable,
    Role, RoleId, SkuId, Sticker, StickerFormatType, StickerId, Timestamp, User, UserId, WebhookId,
};

/// A message.
///
/// Fields only in the Gateway's `MESSAGE_CREATE` / `MESSAGE_UPDATE` (`guild_id`, `member`,
/// `channel_type`, the `member` of `mentions`) and fields only in message search results
/// (such as `hit`) are also read into this type.
///
/// Without the `MESSAGE_CONTENT` intent, `content`, `embeds`, `attachments`, and `components` are
/// empty and `poll` is omitted.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Message {
    pub id: MessageId,
    pub channel_id: ChannelId,
    /// The author. For a webhook, a fake user holding the webhook's ID, name, and avatar
    /// (tell by whether `webhook_id` is present).
    pub author: User,
    pub content: String,
    pub timestamp: Timestamp,
    /// When it was last edited. `None` if never edited.
    pub edited_timestamp: Option<Timestamp>,
    /// Whether it is a text-to-speech message.
    #[serde(default)]
    pub tts: bool,
    /// Whether it mentions @everyone / @here.
    #[serde(default)]
    pub mention_everyone: bool,
    /// The mentioned users.
    #[serde(default)]
    pub mentions: Vec<Mention>,
    /// The mentioned roles.
    #[serde(default)]
    pub mention_roles: Vec<RoleId>,
    /// The mentioned channels (only publicly viewable channels in public guilds;
    /// currently only on messages crossposted via channel following).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub mention_channels: Vec<ChannelMention>,
    /// Attachments (excluding those referenced from embeds or components).
    #[serde(default)]
    pub attachments: Vec<Attachment>,
    #[serde(default)]
    pub embeds: Vec<Embed>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub reactions: Vec<Reaction>,
    /// A value for confirming the message was sent (the one set when sending).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub nonce: Option<Nonce>,
    #[serde(default)]
    pub pinned: bool,
    /// If sent by a webhook, that webhook.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub webhook_id: Option<WebhookId>,
    #[serde(rename = "type")]
    pub kind: MessageType,
    /// For Rich Presence embeds.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub activity: Option<MessageActivity>,
    /// For Rich Presence embeds, the application (partial).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub application: Option<Application>,
    /// For an interaction response or an application-owned webhook, that application.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub application_id: Option<ApplicationId>,
    #[serde(default)]
    pub flags: MessageFlags,
    /// The source message for replies, forwards, pins, channel follows, and the like.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message_reference: Option<MessageReference>,
    /// Snapshots of a forwarded message (currently only one).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub message_snapshots: Vec<MessageSnapshot>,
    /// The replied-to (or similar) message (only for replies, thread starter messages, and context menu commands).
    /// If the field is absent, it was not fetched (unknown). If null, it was deleted or is not visible.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub referenced_message: Nullable<Box<Message>>,
    /// If sent as the result of an interaction, that interaction.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub interaction_metadata: Option<Box<MessageInteractionMetadata>>,
    /// For interaction responses (legacy; use `interaction_metadata`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub interaction: Option<MessageInteraction>,
    /// The thread started from this message.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub thread: Option<Channel>,
    /// Components such as buttons.
    #[serde(default)]
    pub components: Vec<Component>,
    /// The stickers sent.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub sticker_items: Vec<StickerItem>,
    /// The stickers sent (legacy; use `sticker_items`).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub stickers: Vec<Sticker>,
    /// The approximate position in the thread (increases, but may skip or repeat).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub position: Option<u32>,
    /// For role subscription purchase or renewal messages.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub role_subscription_data: Option<RoleSubscriptionData>,
    /// Users, members, channels, and roles referenced in the message.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub resolved: Option<Resolved>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub poll: Option<Poll>,
    /// For call messages.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub call: Option<MessageCall>,
    /// The client theme shared in the message.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub shared_client_theme: Option<SharedClientTheme>,
    /// For purchase notification messages.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub purchase_notification: Option<PurchaseNotification>,
    /// For lobby messages, the author's info in the lobby.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lobby_member: Option<MessageLobbyMember>,
    /// The person, other than `author`, who triggered this message (for a bot join message, the user who added it).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub actor: Option<User>,
    /// The guild it was sent in (Gateway only; absent on ephemeral messages).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub guild_id: Option<GuildId>,
    /// The author's member info (Gateway only; no `user`; absent on ephemeral messages and webhooks).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub member: Option<Member>,
    /// The type of the channel it was sent in (Gateway only).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub channel_type: Option<ChannelType>,
    /// Whether the message matched the search criteria (search results only).
    #[serde(default, skip_serializing_if = "crate::serde_helpers::is_false")]
    pub hit: bool,
    /// A field only in search results (not in the official docs).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub restriction_count: Option<u32>,
    /// A field only in search results (not in the official docs).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub author_restriction_count: Option<u32>,
    /// A field only in search results (not in the official docs).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source_author_restriction_count: Option<u32>,
    /// For a forwarded message, the author of the original (search results only; not in the official docs).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub forward_source_author_id: Option<UserId>,
}

/// A mentioned user. In the Gateway's `MESSAGE_CREATE` / `MESSAGE_UPDATE`, it may carry
/// guild member info (without `user`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Mention {
    #[serde(flatten)]
    pub user: User,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub member: Option<Member>,
}

/// A value for confirming the message was sent (a number or a string of up to 25 characters).
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(untagged)]
#[non_exhaustive]
pub enum Nonce {
    Integer(i64),
    String(String),
}

int_enum! {
    /// The type of a message.
    ///
    /// Values are from the `OpenAPI` spec and the official docs (Message Types in developers/resources/message.mdx)
    /// (`PURCHASE_NOTIFICATION` is only in the docs, `HD_STREAMING_UPGRADED` only in the `OpenAPI` spec).
    pub enum MessageType: u8 {
        /// A regular message.
        Default = 0,
        /// A user was added to a group DM.
        RecipientAdd = 1,
        /// A user left a group DM.
        RecipientRemove = 2,
        /// A call.
        Call = 3,
        /// The channel name changed.
        ChannelNameChange = 4,
        /// The channel icon changed.
        ChannelIconChange = 5,
        /// A message was pinned.
        ChannelPinnedMessage = 6,
        /// A member joined.
        UserJoin = 7,
        /// The guild was boosted.
        GuildBoost = 8,
        /// Boosting reached level 1.
        GuildBoostTier1 = 9,
        /// Boosting reached level 2.
        GuildBoostTier2 = 10,
        /// Boosting reached level 3.
        GuildBoostTier3 = 11,
        /// A channel was followed.
        ChannelFollowAdd = 12,
        /// The guild was disqualified from Server Discovery.
        GuildDiscoveryDisqualified = 14,
        /// The guild requalified for Server Discovery.
        GuildDiscoveryRequalified = 15,
        /// The first warning of the Server Discovery grace period.
        GuildDiscoveryGracePeriodInitialWarning = 16,
        /// The final warning of the Server Discovery grace period.
        GuildDiscoveryGracePeriodFinalWarning = 17,
        /// A thread was created.
        ThreadCreated = 18,
        /// A reply.
        Reply = 19,
        /// A slash command response.
        ChatInputCommand = 20,
        /// A thread starter message (points to the source message).
        ThreadStarterMessage = 21,
        /// A reminder to invite people to the guild.
        GuildInviteReminder = 22,
        /// A context menu command response.
        ContextMenuCommand = 23,
        /// Auto moderation took an action.
        AutoModerationAction = 24,
        /// A role subscription was purchased.
        RoleSubscriptionPurchase = 25,
        /// An interaction premium upsell.
        InteractionPremiumUpsell = 26,
        /// A stage started.
        StageStart = 27,
        /// A stage ended.
        StageEnd = 28,
        /// A user became a stage speaker.
        StageSpeaker = 29,
        /// The stage topic changed.
        StageTopic = 31,
        /// An app premium subscription.
        GuildApplicationPremiumSubscription = 32,
        /// Raid alerts were enabled.
        GuildIncidentAlertModeEnabled = 36,
        /// Raid alerts were disabled.
        GuildIncidentAlertModeDisabled = 37,
        /// A raid was reported.
        GuildIncidentReportRaid = 38,
        /// A raid report was a false alarm.
        GuildIncidentReportFalseAlarm = 39,
        /// A purchase notification.
        PurchaseNotification = 44,
        /// Poll results.
        PollResult = 46,
        /// A stream was upgraded to HD (not in the official docs).
        HdStreamingUpgraded = 55,
    }
}

impl MessageType {
    /// Whether this type is deletable (Deletable in the official docs' table).
    /// `AUTO_MODERATION_ACTION` can be deleted only by users with `MANAGE_MESSAGES`.
    /// Unknown types return `false`, since it cannot be known.
    #[must_use]
    pub const fn is_deletable(self) -> bool {
        !matches!(
            self,
            Self::RecipientAdd
                | Self::RecipientRemove
                | Self::Call
                | Self::ChannelNameChange
                | Self::ChannelIconChange
                | Self::ThreadStarterMessage
                | Self::Unknown(_)
        )
    }
}

flags! {
    /// Message flags.
    ///
    /// Bits are from the official docs (Message Flags in developers/resources/message.mdx).
    pub struct MessageFlags: u64 {
        /// Published to following channels.
        const CROSSPOSTED = 1 << 0;
        /// A message published from another channel.
        const IS_CROSSPOST = 1 << 1;
        /// Do not show embeds.
        const SUPPRESS_EMBEDS = 1 << 2;
        /// The source message of the crosspost was deleted.
        const SOURCE_MESSAGE_DELETED = 1 << 3;
        /// An urgent message from Discord.
        const URGENT = 1 << 4;
        /// A thread for this message (same ID) exists.
        const HAS_THREAD = 1 << 5;
        /// Visible only to the user who invoked the interaction.
        const EPHEMERAL = 1 << 6;
        /// An interaction response where the bot is "thinking".
        const LOADING = 1 << 7;
        /// In a thread, some roles could not be mentioned, so their members were not added.
        const FAILED_TO_MENTION_SOME_ROLES_IN_THREAD = 1 << 8;
        /// Do not trigger push and desktop notifications.
        const SUPPRESS_NOTIFICATIONS = 1 << 12;
        /// A voice message.
        const IS_VOICE_MESSAGE = 1 << 13;
        /// Has a snapshot of a forwarded message.
        const HAS_SNAPSHOT = 1 << 14;
        /// A message built only from components (cannot be removed once set).
        const IS_COMPONENTS_V2 = 1 << 15;
    }
}

/// Rich Presence embed info.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MessageActivity {
    #[serde(rename = "type")]
    pub kind: MessageActivityType,
    /// The Rich Presence party ID.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub party_id: Option<String>,
}

int_enum! {
    /// The type of a Rich Presence embed.
    pub enum MessageActivityType: u8 {
        Join = 1,
        Spectate = 2,
        Listen = 3,
        JoinRequest = 5,
        StreamRequest = 6,
    }
}

/// Info about a DM call message.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MessageCall {
    /// Users who joined the call.
    pub participants: Vec<UserId>,
    /// When the call ended.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ended_timestamp: Option<Timestamp>,
}

/// A mentioned channel.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChannelMention {
    pub id: ChannelId,
    pub guild_id: GuildId,
    #[serde(rename = "type")]
    pub kind: ChannelType,
    pub name: String,
}

/// A reference to a source message (replies, forwards, pins, channel follows, and the like).
///
/// To send a reply, `message_id` alone is enough. To send a forward, `type`, `message_id`, and
/// `channel_id` are required.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct MessageReference {
    /// The reference type. `DEFAULT` if omitted.
    #[serde(rename = "type", default)]
    pub kind: MessageReferenceType,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message_id: Option<MessageId>,
    /// Can be omitted when sending a reply. Always present when receiving.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub channel_id: Option<ChannelId>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub guild_id: Option<GuildId>,
    /// When sending, whether to fail if the source message does not exist (`true` if omitted).
    /// If `false`, it is sent as a regular message.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fail_if_not_exists: Option<bool>,
}

int_enum! {
    /// The type of a message reference.
    ///
    /// Values are from the `OpenAPI` spec and the official docs (Message Reference Types in developers/resources/message.mdx)
    /// (`FORWARD` is only in the docs). `DEFAULT` if omitted.
    #[derive(Default)]
    pub enum MessageReferenceType: u8 {
        /// A regular reference (such as a reply). `referenced_message` holds the source message.
        #[default]
        Default = 0,
        /// A forward. `message_snapshots` holds a snapshot of the source message.
        Forward = 1,
    }
}

/// A snapshot of a forwarded message.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MessageSnapshot {
    pub message: SnapshotMessage,
}

/// The contents of a forwarded message snapshot (only some message fields; no `author`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SnapshotMessage {
    #[serde(rename = "type")]
    pub kind: MessageType,
    pub content: String,
    #[serde(default)]
    pub mentions: Vec<User>,
    #[serde(default)]
    pub mention_roles: Vec<RoleId>,
    #[serde(default)]
    pub attachments: Vec<Attachment>,
    #[serde(default)]
    pub embeds: Vec<Embed>,
    pub timestamp: Timestamp,
    pub edited_timestamp: Option<Timestamp>,
    #[serde(default)]
    pub flags: MessageFlags,
    #[serde(default)]
    pub components: Vec<Component>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub stickers: Vec<Sticker>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub sticker_items: Vec<StickerItem>,
}

/// A sticker sent in a message (the minimal form).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StickerItem {
    pub id: StickerId,
    pub name: String,
    pub format_type: StickerFormatType,
}

/// Role subscription purchase or renewal info.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RoleSubscriptionData {
    /// The subscription's SKU and listing ID.
    pub role_subscription_listing_id: SkuId,
    /// The tier name.
    pub tier_name: String,
    /// The total number of months subscribed so far.
    pub total_months_subscribed: u32,
    /// Whether it is a renewal rather than a new purchase.
    pub is_renewal: bool,
}

/// A purchase notification.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PurchaseNotification {
    #[serde(rename = "type")]
    pub kind: PurchaseType,
    /// For a guild product purchase.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub guild_product_purchase: Option<GuildProductPurchase>,
}

int_enum! {
    /// The type of a purchase notification.
    pub enum PurchaseType: u8 {
        /// A guild product.
        GuildProduct = 0,
    }
}

/// A guild product purchase.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GuildProductPurchase {
    /// The product listing ID.
    pub listing_id: GenericId,
    pub product_name: String,
}

/// A client theme shared in a message.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct SharedClientTheme {
    /// Colors (hex such as `5865F2`; up to 5).
    pub colors: Vec<String>,
    /// The gradient angle (0-360).
    pub gradient_angle: u16,
    /// The color intensity (0-100).
    pub base_mix: u8,
    /// The base theme.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub base_theme: Option<BaseTheme>,
}

int_enum! {
    /// The base of a client theme.
    pub enum BaseTheme: u8 {
        /// Unset (same as `DARK`).
        Unset = 0,
        Dark = 1,
        Light = 2,
        Darker = 3,
        Midnight = 4,
    }
}

/// The info, in the lobby, of the author of a lobby message.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MessageLobbyMember {
    /// An additional display name in the lobby (such as a game character's name).
    pub additional_name: String,
}

/// The interaction a message responds to (legacy; use [`MessageInteractionMetadata`]).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MessageInteraction {
    pub id: InteractionId,
    #[serde(rename = "type")]
    pub kind: InteractionType,
    /// The command name (including subcommands).
    pub name: String,
    /// The user who invoked it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub user: Option<User>,
    /// The invoking user's guild member info (without `user`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub member: Option<Member>,
    /// The command name in the invoking user's locale (not in the official docs).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name_localized: Option<String>,
}

/// The interaction that triggered a message.
///
/// Combines the command, component, and modal shapes into one. Which fields are present depends on the type.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MessageInteractionMetadata {
    pub id: InteractionId,
    #[serde(rename = "type")]
    pub kind: InteractionType,
    /// The user who invoked it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub user: Option<User>,
    /// IDs per installation context that authorized the interaction.
    #[serde(default)]
    pub authorizing_integration_owners: AuthorizingIntegrationOwners,
    /// The original response message (only for follow-up messages).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub original_response_message_id: Option<MessageId>,
    /// The target user of a user command.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub target_user: Option<User>,
    /// The target message of a message command.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub target_message_id: Option<MessageId>,
    /// For a component, the message that contained it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub interacted_message_id: Option<MessageId>,
    /// For a modal, the interaction that opened the modal (a command or a component).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub triggering_interaction_metadata: Option<Box<MessageInteractionMetadata>>,
}

/// Things referenced in a message or interaction (looked up by ID).
///
/// If a member is present, its user is also in `users`.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct Resolved {
    #[serde(
        default,
        deserialize_with = "crate::serde_helpers::null_as_default",
        skip_serializing_if = "BTreeMap::is_empty"
    )]
    pub users: BTreeMap<UserId, User>,
    /// Members (without `user`, `deaf`, and `mute`).
    #[serde(
        default,
        deserialize_with = "crate::serde_helpers::null_as_default",
        skip_serializing_if = "BTreeMap::is_empty"
    )]
    pub members: BTreeMap<UserId, Member>,
    #[serde(
        default,
        deserialize_with = "crate::serde_helpers::null_as_default",
        skip_serializing_if = "BTreeMap::is_empty"
    )]
    pub roles: BTreeMap<RoleId, Role>,
    /// Channels (partial).
    #[serde(
        default,
        deserialize_with = "crate::serde_helpers::null_as_default",
        skip_serializing_if = "BTreeMap::is_empty"
    )]
    pub channels: BTreeMap<ChannelId, Channel>,
    /// Messages (partial; interactions only).
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub messages: BTreeMap<MessageId, Message>,
    /// Attachments (interactions only).
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub attachments: BTreeMap<AttachmentId, Attachment>,
}

/// A pinned message.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PinnedMessage {
    /// When it was pinned.
    pub pinned_at: Timestamp,
    pub message: Message,
}

/// A list of pinned messages (`GET /channels/{id}/messages/pins`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PinnedMessages {
    pub items: Vec<PinnedMessage>,
    /// Whether there are more.
    pub has_more: bool,
}

#[cfg(test)]
mod tests;
