//! メッセージと、その部品の型。
//!
//! メッセージそのもの ([`Message`]) はこのファイルにある。
//!
//! - `attachment`: 添付ファイル。
//! - `component`: メッセージとモーダルの部品 (ボタン・セレクトメニュー・テキストなど)。
//! - `embed`: 埋め込み。
//! - `poll`: 投票。
//! - `reaction`: リアクション。
//! - `request`: メッセージを送る・編集するときの本文。
//! - `search`: メッセージとスレッドの検索・一覧。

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

/// メッセージ。
///
/// Gateway の `MESSAGE_CREATE` / `MESSAGE_UPDATE` だけにある項目 (`guild_id`, `member`,
/// `channel_type`, `mentions` の `member`) と、メッセージの検索の結果だけにある項目
/// (`hit` など) もこの型で読む。
///
/// `MESSAGE_CONTENT` の intent がないと、`content`, `embeds`, `attachments`, `components` は
/// 空になり、`poll` は省かれる。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Message {
    pub id: MessageId,
    pub channel_id: ChannelId,
    /// 送った人。Webhook のときは Webhook の ID・名前・アバターが入った偽のユーザー
    /// (`webhook_id` があるかで分かる)。
    pub author: User,
    pub content: String,
    pub timestamp: Timestamp,
    /// 最後に編集した時刻。編集していなければ `None`。
    pub edited_timestamp: Option<Timestamp>,
    /// 読み上げのメッセージか。
    #[serde(default)]
    pub tts: bool,
    /// @everyone / @here を含むか。
    #[serde(default)]
    pub mention_everyone: bool,
    /// メンションされたユーザー。
    #[serde(default)]
    pub mentions: Vec<Mention>,
    /// メンションされたロール。
    #[serde(default)]
    pub mention_roles: Vec<RoleId>,
    /// メンションされたチャンネル (公開サーバーの、だれでも見られるチャンネルだけ。
    /// いまはチャンネルのフォローで転送されたメッセージだけにある)。
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub mention_channels: Vec<ChannelMention>,
    /// 添付ファイル (埋め込みや部品から参照されているものは除く)。
    #[serde(default)]
    pub attachments: Vec<Attachment>,
    #[serde(default)]
    pub embeds: Vec<Embed>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub reactions: Vec<Reaction>,
    /// 送ったことを確かめるための値 (送るときに付けたもの)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub nonce: Option<Nonce>,
    #[serde(default)]
    pub pinned: bool,
    /// Webhook が送ったとき、その Webhook。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub webhook_id: Option<WebhookId>,
    #[serde(rename = "type")]
    pub kind: MessageType,
    /// Rich Presence の埋め込みのとき。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub activity: Option<MessageActivity>,
    /// Rich Presence の埋め込みのとき、そのアプリケーション (一部の項目だけ)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub application: Option<Application>,
    /// interaction の応答か、アプリケーションの Webhook のとき、そのアプリケーション。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub application_id: Option<ApplicationId>,
    #[serde(default)]
    pub flags: MessageFlags,
    /// 返信・転送・ピン留め・チャンネルのフォローなどの元のメッセージ。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message_reference: Option<MessageReference>,
    /// 転送したメッセージの写し (いまは 1 つだけ)。
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub message_snapshots: Vec<MessageSnapshot>,
    /// 返信先などのメッセージ (種類が返信・スレッドの最初・コンテキストメニューのときだけ)。
    /// 項目がなければ取りに行っていない (分からない)。null なら消されたか見られない。
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub referenced_message: Nullable<Box<Message>>,
    /// interaction の結果として送られたとき、その interaction。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub interaction_metadata: Option<Box<MessageInteractionMetadata>>,
    /// interaction の応答のとき (古い形。`interaction_metadata` を使う)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub interaction: Option<MessageInteraction>,
    /// このメッセージから作られたスレッド。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub thread: Option<Channel>,
    /// ボタンなどの部品。
    #[serde(default)]
    pub components: Vec<Component>,
    /// 送られたスタンプ。
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub sticker_items: Vec<StickerItem>,
    /// 送られたスタンプ (古い形。`sticker_items` を使う)。
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub stickers: Vec<Sticker>,
    /// スレッドの中でのおおよその位置 (増えていくが、飛んだり重なったりする)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub position: Option<u32>,
    /// ロールのサブスクリプションの購入・更新のメッセージのとき。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub role_subscription_data: Option<RoleSubscriptionData>,
    /// メッセージの中で参照しているユーザー・メンバー・チャンネル・ロール。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub resolved: Option<Resolved>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub poll: Option<Poll>,
    /// 通話のメッセージのとき。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub call: Option<MessageCall>,
    /// メッセージで共有したクライアントのテーマ。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub shared_client_theme: Option<SharedClientTheme>,
    /// 購入の通知のメッセージのとき。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub purchase_notification: Option<PurchaseNotification>,
    /// ロビーのメッセージのとき、送った人のロビーでの情報。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lobby_member: Option<MessageLobbyMember>,
    /// `author` でない、このメッセージのきっかけの人 (bot が入ったメッセージでは、入れた人)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub actor: Option<User>,
    /// 送られたサーバー (Gateway だけ。一時的なメッセージにはない)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub guild_id: Option<GuildId>,
    /// 送った人のメンバー情報 (Gateway だけ。`user` はない。一時的なメッセージと Webhook にはない)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub member: Option<Member>,
    /// 送られたチャンネルの種類 (Gateway だけ)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub channel_type: Option<ChannelType>,
    /// 検索の条件に合ったメッセージか (検索の結果だけ)。
    #[serde(default, skip_serializing_if = "crate::serde_helpers::is_false")]
    pub hit: bool,
    /// 検索の結果だけにある項目 (公式ドキュメントにない)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub restriction_count: Option<u32>,
    /// 検索の結果だけにある項目 (公式ドキュメントにない)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub author_restriction_count: Option<u32>,
    /// 検索の結果だけにある項目 (公式ドキュメントにない)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source_author_restriction_count: Option<u32>,
    /// 転送されたメッセージのとき、元のメッセージを送った人 (検索の結果だけ。公式ドキュメントにない)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub forward_source_author_id: Option<UserId>,
}

/// メンションされたユーザー。Gateway の `MESSAGE_CREATE` / `MESSAGE_UPDATE` では、
/// サーバーでのメンバー情報 (`user` はない) が付くことがある。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Mention {
    #[serde(flatten)]
    pub user: User,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub member: Option<Member>,
}

/// 送ったことを確かめるための値 (数値か 25 文字までの文字列)。
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(untagged)]
#[non_exhaustive]
pub enum Nonce {
    Integer(i64),
    String(String),
}

int_enum! {
    /// メッセージの種類。
    ///
    /// 値は公式の仕様と公式ドキュメント (developers/resources/message.mdx の Message Types) から
    /// (`PURCHASE_NOTIFICATION` はドキュメントだけ、`HD_STREAMING_UPGRADED` は仕様だけにある)。
    pub enum MessageType: u8 {
        /// ふつうのメッセージ。
        Default = 0,
        /// グループ DM に人が加わった。
        RecipientAdd = 1,
        /// グループ DM から人が抜けた。
        RecipientRemove = 2,
        /// 通話。
        Call = 3,
        /// チャンネルの名前が変わった。
        ChannelNameChange = 4,
        /// チャンネルのアイコンが変わった。
        ChannelIconChange = 5,
        /// メッセージがピン留めされた。
        ChannelPinnedMessage = 6,
        /// メンバーが入った。
        UserJoin = 7,
        /// サーバーがブーストされた。
        GuildBoost = 8,
        /// ブーストでレベル 1 になった。
        GuildBoostTier1 = 9,
        /// ブーストでレベル 2 になった。
        GuildBoostTier2 = 10,
        /// ブーストでレベル 3 になった。
        GuildBoostTier3 = 11,
        /// チャンネルがフォローされた。
        ChannelFollowAdd = 12,
        /// サーバー発見の条件から外れた。
        GuildDiscoveryDisqualified = 14,
        /// サーバー発見の条件を満たし直した。
        GuildDiscoveryRequalified = 15,
        /// サーバー発見の猶予期間の最初の警告。
        GuildDiscoveryGracePeriodInitialWarning = 16,
        /// サーバー発見の猶予期間の最後の警告。
        GuildDiscoveryGracePeriodFinalWarning = 17,
        /// スレッドが作られた。
        ThreadCreated = 18,
        /// 返信。
        Reply = 19,
        /// スラッシュコマンドの応答。
        ChatInputCommand = 20,
        /// スレッドの最初のメッセージ (元のメッセージを指す)。
        ThreadStarterMessage = 21,
        /// サーバーへの招待を促す。
        GuildInviteReminder = 22,
        /// コンテキストメニューのコマンドの応答。
        ContextMenuCommand = 23,
        /// 自動モデレーションが動いた。
        AutoModerationAction = 24,
        /// ロールのサブスクリプションが買われた。
        RoleSubscriptionPurchase = 25,
        /// interaction のプレミアムへの案内。
        InteractionPremiumUpsell = 26,
        /// ステージが始まった。
        StageStart = 27,
        /// ステージが終わった。
        StageEnd = 28,
        /// ステージの話し手になった。
        StageSpeaker = 29,
        /// ステージの話題が変わった。
        StageTopic = 31,
        /// アプリのプレミアムのサブスクリプション。
        GuildApplicationPremiumSubscription = 32,
        /// レイド対策の警戒が有効になった。
        GuildIncidentAlertModeEnabled = 36,
        /// レイド対策の警戒が無効になった。
        GuildIncidentAlertModeDisabled = 37,
        /// レイドが報告された。
        GuildIncidentReportRaid = 38,
        /// レイドの報告が誤りだった。
        GuildIncidentReportFalseAlarm = 39,
        /// 購入の通知。
        PurchaseNotification = 44,
        /// 投票の結果。
        PollResult = 46,
        /// 配信が高画質になった (公式ドキュメントにない)。
        HdStreamingUpgraded = 55,
    }
}

impl MessageType {
    /// 消せる種類か (公式ドキュメントの表の Deletable)。
    /// `AUTO_MODERATION_ACTION` は `MANAGE_MESSAGES` を持つ人だけが消せる。
    /// 知らない種類は分からないので `false`。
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
    /// メッセージのフラグ。
    ///
    /// ビットは公式ドキュメント (developers/resources/message.mdx の Message Flags) から。
    pub struct MessageFlags: u64 {
        /// フォローしているチャンネルに公開した。
        const CROSSPOSTED = 1 << 0;
        /// ほかのチャンネルから公開されたメッセージ。
        const IS_CROSSPOST = 1 << 1;
        /// 埋め込みを出さない。
        const SUPPRESS_EMBEDS = 1 << 2;
        /// 公開元のメッセージが消された。
        const SOURCE_MESSAGE_DELETED = 1 << 3;
        /// Discord からの緊急のメッセージ。
        const URGENT = 1 << 4;
        /// このメッセージ (同じ ID) のスレッドがある。
        const HAS_THREAD = 1 << 5;
        /// interaction を使った人にだけ見える。
        const EPHEMERAL = 1 << 6;
        /// interaction の応答で、bot が「考え中」。
        const LOADING = 1 << 7;
        /// スレッドで、一部のロールをメンションできず、そのメンバーを加えられなかった。
        const FAILED_TO_MENTION_SOME_ROLES_IN_THREAD = 1 << 8;
        /// プッシュとデスクトップの通知を出さない。
        const SUPPRESS_NOTIFICATIONS = 1 << 12;
        /// ボイスメッセージ。
        const IS_VOICE_MESSAGE = 1 << 13;
        /// 転送したメッセージの写しがある。
        const HAS_SNAPSHOT = 1 << 14;
        /// 部品だけで作るメッセージ (一度付けたら外せない)。
        const IS_COMPONENTS_V2 = 1 << 15;
    }
}

/// Rich Presence の埋め込みの情報。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MessageActivity {
    #[serde(rename = "type")]
    pub kind: MessageActivityType,
    /// Rich Presence のパーティーの ID。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub party_id: Option<String>,
}

int_enum! {
    /// Rich Presence の埋め込みの種類。
    pub enum MessageActivityType: u8 {
        Join = 1,
        Spectate = 2,
        Listen = 3,
        JoinRequest = 5,
        StreamRequest = 6,
    }
}

/// DM の通話のメッセージの情報。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MessageCall {
    /// 通話に加わったユーザー。
    pub participants: Vec<UserId>,
    /// 通話が終わった時刻。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ended_timestamp: Option<Timestamp>,
}

/// メンションされたチャンネル。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChannelMention {
    pub id: ChannelId,
    pub guild_id: GuildId,
    #[serde(rename = "type")]
    pub kind: ChannelType,
    pub name: String,
}

/// 元のメッセージへの参照 (返信・転送・ピン留め・チャンネルのフォローなど)。
///
/// 返信を送るときは `message_id` だけでよい。転送を送るときは `type`, `message_id`,
/// `channel_id` が要る。
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct MessageReference {
    /// 参照の種類。省かれたら `DEFAULT`。
    #[serde(rename = "type", default)]
    pub kind: MessageReferenceType,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message_id: Option<MessageId>,
    /// 返信を送るときは省ける。受け取るときは必ずある。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub channel_id: Option<ChannelId>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub guild_id: Option<GuildId>,
    /// 送るとき、元のメッセージがなければ失敗にするか (省いたら `true`)。
    /// `false` なら、ふつうのメッセージとして送る。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fail_if_not_exists: Option<bool>,
}

int_enum! {
    /// メッセージの参照の種類。
    ///
    /// 値は公式の仕様と公式ドキュメント (developers/resources/message.mdx の Message Reference Types) から
    /// (`FORWARD` はドキュメントだけにある)。省かれたら `DEFAULT`。
    #[derive(Default)]
    pub enum MessageReferenceType: u8 {
        /// ふつうの参照 (返信など)。`referenced_message` に元のメッセージが入る。
        #[default]
        Default = 0,
        /// 転送。`message_snapshots` に元のメッセージの写しが入る。
        Forward = 1,
    }
}

/// 転送したメッセージの写し。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MessageSnapshot {
    pub message: SnapshotMessage,
}

/// 転送したメッセージの写しの中身 (メッセージの一部の項目だけ。`author` はない)。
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

/// メッセージで送られたスタンプ (最小の形)。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StickerItem {
    pub id: StickerId,
    pub name: String,
    pub format_type: StickerFormatType,
}

/// ロールのサブスクリプションの購入・更新の情報。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RoleSubscriptionData {
    /// サブスクリプションの SKU と出品の ID。
    pub role_subscription_listing_id: SkuId,
    /// プランの名前。
    pub tier_name: String,
    /// これまでに続けた月数の合計。
    pub total_months_subscribed: u32,
    /// 新しい購入でなく更新か。
    pub is_renewal: bool,
}

/// 購入の通知。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PurchaseNotification {
    #[serde(rename = "type")]
    pub kind: PurchaseType,
    /// サーバーの商品の購入のとき。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub guild_product_purchase: Option<GuildProductPurchase>,
}

int_enum! {
    /// 購入の通知の種類。
    pub enum PurchaseType: u8 {
        /// サーバーの商品。
        GuildProduct = 0,
    }
}

/// サーバーの商品の購入。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GuildProductPurchase {
    /// 商品の出品の ID。
    pub listing_id: GenericId,
    pub product_name: String,
}

/// メッセージで共有するクライアントのテーマ。
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct SharedClientTheme {
    /// 色 (`5865F2` のような 16 進。5 つまで)。
    pub colors: Vec<String>,
    /// 色の向き (0-360)。
    pub gradient_angle: u16,
    /// 色の強さ (0-100)。
    pub base_mix: u8,
    /// 土台のテーマ。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub base_theme: Option<BaseTheme>,
}

int_enum! {
    /// クライアントのテーマの土台。
    pub enum BaseTheme: u8 {
        /// 決めていない (`DARK` と同じ)。
        Unset = 0,
        Dark = 1,
        Light = 2,
        Darker = 3,
        Midnight = 4,
    }
}

/// ロビーのメッセージを送った人の、ロビーでの情報。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MessageLobbyMember {
    /// ロビーでの追加の表示名 (ゲームのキャラクターの名前など)。
    pub additional_name: String,
}

/// メッセージが応答した interaction (古い形。[`MessageInteractionMetadata`] を使う)。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MessageInteraction {
    pub id: InteractionId,
    #[serde(rename = "type")]
    pub kind: InteractionType,
    /// コマンドの名前 (サブコマンドを含む)。
    pub name: String,
    /// 使った人。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub user: Option<User>,
    /// 使った人のサーバーでのメンバー情報 (`user` はない)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub member: Option<Member>,
    /// 使った人の言語でのコマンドの名前 (公式ドキュメントにない)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name_localized: Option<String>,
}

/// メッセージのきっかけになった interaction。
///
/// コマンド・部品・モーダルの 3 つの形を 1 つにまとめた。種類によって入る項目が違う。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MessageInteractionMetadata {
    pub id: InteractionId,
    #[serde(rename = "type")]
    pub kind: InteractionType,
    /// 使った人。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub user: Option<User>,
    /// interaction を認めたインストール先ごとの ID。
    #[serde(default)]
    pub authorizing_integration_owners: AuthorizingIntegrationOwners,
    /// 最初の応答のメッセージ (フォローアップのメッセージのときだけ)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub original_response_message_id: Option<MessageId>,
    /// ユーザーコマンドの対象のユーザー。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub target_user: Option<User>,
    /// メッセージコマンドの対象のメッセージ。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub target_message_id: Option<MessageId>,
    /// 部品のとき、その部品を持っていたメッセージ。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub interacted_message_id: Option<MessageId>,
    /// モーダルのとき、モーダルを開いた interaction (コマンドか部品)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub triggering_interaction_metadata: Option<Box<MessageInteractionMetadata>>,
}

/// メッセージや interaction の中で参照しているもの (ID から引く)。
///
/// メンバーがあれば、そのユーザーも `users` にある。
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct Resolved {
    #[serde(
        default,
        deserialize_with = "crate::serde_helpers::null_as_default",
        skip_serializing_if = "BTreeMap::is_empty"
    )]
    pub users: BTreeMap<UserId, User>,
    /// メンバー (`user`, `deaf`, `mute` はない)。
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
    /// チャンネル (一部の項目だけ)。
    #[serde(
        default,
        deserialize_with = "crate::serde_helpers::null_as_default",
        skip_serializing_if = "BTreeMap::is_empty"
    )]
    pub channels: BTreeMap<ChannelId, Channel>,
    /// メッセージ (一部の項目だけ。interaction だけ)。
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub messages: BTreeMap<MessageId, Message>,
    /// 添付ファイル (interaction だけ)。
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub attachments: BTreeMap<AttachmentId, Attachment>,
}

/// ピン留めされたメッセージ。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PinnedMessage {
    /// ピン留めした時刻。
    pub pinned_at: Timestamp,
    pub message: Message,
}

/// ピン留めされたメッセージの一覧 (`GET /channels/{id}/messages/pins`)。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PinnedMessages {
    pub items: Vec<PinnedMessage>,
    /// まだ続きがあるか。
    pub has_more: bool,
}

#[cfg(test)]
mod tests;
