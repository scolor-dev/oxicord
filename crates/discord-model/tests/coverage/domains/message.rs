//! 分野: message (メッセージ・部品・埋め込み・添付・リアクション・投票・検索など)

use discord_model::*;
use serde::{Deserialize, Serialize};

use crate::registry::Registry;

/// 部品の中身の型に `type` を足したもの。
///
/// 部品の `type` は [`Component`] が読み書きし、中身の型 ([`Button`] など) は持たない。
/// 仕様の部品の型を、中身の型と `type` を合わせたものとして確かめる。
#[derive(Serialize, Deserialize)]
struct WithType<T> {
    #[serde(rename = "type")]
    kind: ComponentType,
    #[serde(flatten)]
    inner: T,
}

pub fn register(r: &mut Registry) {
    // メッセージ (検索の結果・返信先・転送の写しのものも)
    r.object::<Message>("MessageResponse");
    r.object::<Message>("BasicMessageResponse");
    r.object::<Message>("SearchMessageResponse");
    r.object::<SnapshotMessage>("MinimalContentMessageResponse");
    r.object::<MessageSnapshot>("MessageSnapshotResponse");
    r.enumeration::<MessageType>("MessageType");
    r.object::<MessageActivity>("MessageActivityResponse");
    r.enumeration::<MessageActivityType>("ActivityActionTypes");
    r.object::<MessageCall>("MessageCallResponse");
    r.object::<ChannelMention>("MessageMentionChannelResponse");
    r.object::<MessageReference>("MessageReferenceResponse");
    r.object::<MessageReference>("MessageReferenceRequest");
    r.enumeration::<MessageReferenceType>("MessageReferenceType");
    r.object::<StickerItem>("MessageStickerItemResponse");
    r.object::<RoleSubscriptionData>("MessageRoleSubscriptionDataResponse");
    r.object::<PurchaseNotification>("PurchaseNotificationResponse");
    r.enumeration::<PurchaseType>("PurchaseType");
    r.object::<GuildProductPurchase>("GuildProductPurchaseResponse");
    r.object::<SharedClientTheme>("CustomClientThemeResponse");
    r.object::<SharedClientTheme>("CustomClientThemeShareRequest");
    r.enumeration::<BaseTheme>("MessageShareCustomUserThemeBaseTheme");
    r.object::<MessageLobbyMember>("MessageLobbyMemberResponse");
    r.object::<MessageInteraction>("MessageInteractionResponse");
    // コマンド・部品・モーダルの interaction の情報を 1 つの型で
    r.object::<MessageInteractionMetadata>("ApplicationCommandInteractionMetadataResponse");
    r.object::<MessageInteractionMetadata>("MessageComponentInteractionMetadataResponse");
    r.object::<MessageInteractionMetadata>("ModalSubmitInteractionMetadataResponse");
    r.object::<Resolved>("ResolvedObjectsResponse");
    r.object::<PinnedMessage>("PinnedMessageResponse");
    r.object::<PinnedMessages>("PinnedMessagesResponse");
    r.exclude(
        "TypingIndicatorResponse",
        "項目のない空の本文 (入力中の表示は返すものがない)",
    );

    // 送る・編集する (フォーラムのスレッドの最初のメッセージ・ロビーのメッセージも同じ型)
    r.object::<CreateMessage>("MessageCreateRequest");
    r.object::<CreateMessage>("BaseCreateMessageCreateRequest");
    r.object::<CreateMessage>("SDKMessageRequest");
    r.object::<EditMessage>("MessageEditRequestPartial");
    r.object::<CreateThread>("CreateForumThreadRequest");
    r.object::<AllowedMentions>("MessageAllowedMentionsRequest");
    r.enumeration::<AllowedMentionType>("AllowedMentionTypes");

    // 添付
    r.object::<Attachment>("MessageAttachmentResponse");
    r.object::<Attachment>("AttachmentResponse");
    r.object::<AttachmentRequest>("MessageAttachmentRequest");
    r.object::<ActivitiesAttachment>("ActivitiesAttachmentResponse");

    // 埋め込み (受け取るものと送るものを同じ型で。画像・サムネイル・動画も同じ型)
    r.object::<Embed>("MessageEmbedResponse");
    r.object::<Embed>("RichEmbed");
    r.object::<EmbedMedia>("MessageEmbedImageResponse");
    r.object::<EmbedMedia>("MessageEmbedVideoResponse");
    r.object::<EmbedMedia>("RichEmbedImage");
    r.object::<EmbedMedia>("RichEmbedThumbnail");
    r.object::<EmbedMedia>("RichEmbedVideo");
    r.object::<EmbedAudio>("MessageEmbedAudioResponse");
    r.object::<EmbedAudio>("RichEmbedAudio");
    r.object::<EmbedAuthor>("MessageEmbedAuthorResponse");
    r.object::<EmbedAuthor>("RichEmbedAuthor");
    r.object::<EmbedField>("MessageEmbedFieldResponse");
    r.object::<EmbedField>("RichEmbedField");
    r.object::<EmbedFooter>("MessageEmbedFooterResponse");
    r.object::<EmbedFooter>("RichEmbedFooter");
    r.object::<EmbedProvider>("MessageEmbedProviderResponse");
    r.object::<EmbedProvider>("RichEmbedProvider");

    // リアクション (絵文字は PartialEmoji)
    r.object::<Reaction>("MessageReactionResponse");
    r.object::<ReactionCountDetails>("MessageReactionCountDetailsResponse");
    r.object::<PartialEmoji>("MessageReactionEmojiResponse");
    r.enumeration::<ReactionType>("ReactionTypes");

    // 投票 (問いと答えの中身・答えは、送るものと受け取るものを同じ型で)
    r.object::<Poll>("PollResponse");
    r.object::<CreatePoll>("PollCreateRequest");
    r.object::<PollAnswer>("PollAnswerResponse");
    r.object::<PollAnswer>("PollAnswerCreateRequest");
    r.object::<PollMedia>("PollMedia");
    r.object::<PollMedia>("PollMediaCreateRequest");
    r.object::<PollMedia>("PollMediaResponse");
    r.object::<PartialEmoji>("PollEmoji");
    r.object::<PartialEmoji>("PollEmojiCreateRequest");
    r.enumeration::<PollLayoutType>("PollLayoutTypes");
    r.object::<PollResults>("PollResultsResponse");
    r.object::<PollAnswerCount>("PollResultsEntryResponse");
    r.object::<PollAnswerVoters>("PollAnswerDetailsResponse");

    // 検索・一覧
    r.object::<MessageSearchResults>("GuildSearchResponse");
    r.object::<SearchIndexNotReady>("SearchIndexNotReadyResponse");
    r.object::<ThreadList>("ThreadsResponse");
    r.object::<ThreadList>("ThreadSearchResponse");
    r.enumeration::<AuthorType>("AuthorType");
    r.enumeration::<SearchHas>("HasOption");
    r.enumeration::<SearchEmbedType>("SearchableEmbedType");

    // 部品 (メッセージ・モーダル、送るもの・受け取るものを同じ型で)
    r.enumeration::<ComponentType>("MessageComponentTypes");
    r.object::<WithType<ActionRow>>("ActionRowComponentForMessageRequest");
    r.object::<WithType<ActionRow>>("ActionRowComponentForModalRequest");
    r.object::<WithType<ActionRow>>("ActionRowComponentResponse");
    r.object::<WithType<Button>>("ButtonComponentForMessageRequest");
    r.object::<WithType<Button>>("ButtonComponentResponse");
    r.enumeration::<ButtonStyle>("ButtonStyleTypes");
    r.object::<PartialEmoji>("ComponentEmojiForRequest");
    r.object::<PartialEmoji>("ComponentEmojiResponse");
    // セレクトメニュー (文字列・ユーザー・ロール・ユーザーとロール・チャンネル) を 1 つの型で
    r.object::<WithType<SelectMenu>>("StringSelectComponentForMessageRequest");
    r.object::<WithType<SelectMenu>>("StringSelectComponentForModalRequest");
    r.object::<WithType<SelectMenu>>("StringSelectComponentResponse");
    r.object::<WithType<SelectMenu>>("UserSelectComponentForMessageRequest");
    r.object::<WithType<SelectMenu>>("UserSelectComponentForModalRequest");
    r.object::<WithType<SelectMenu>>("UserSelectComponentResponse");
    r.object::<WithType<SelectMenu>>("RoleSelectComponentForMessageRequest");
    r.object::<WithType<SelectMenu>>("RoleSelectComponentForModalRequest");
    r.object::<WithType<SelectMenu>>("RoleSelectComponentResponse");
    r.object::<WithType<SelectMenu>>("MentionableSelectComponentForMessageRequest");
    r.object::<WithType<SelectMenu>>("MentionableSelectComponentForModalRequest");
    r.object::<WithType<SelectMenu>>("MentionableSelectComponentResponse");
    r.object::<WithType<SelectMenu>>("ChannelSelectComponentForMessageRequest");
    r.object::<WithType<SelectMenu>>("ChannelSelectComponentForModalRequest");
    r.object::<WithType<SelectMenu>>("ChannelSelectComponentResponse");
    // 選択肢 (セレクトメニュー・ラジオボタン・チェックボックスで同じ形)
    r.object::<SelectOption>("StringSelectOptionForRequest");
    r.object::<SelectOption>("StringSelectOptionResponse");
    r.object::<SelectOption>("RadioGroupOptionForRequest");
    r.object::<SelectOption>("CheckboxGroupOptionForRequest");
    r.object::<WithType<TextInput>>("TextInputComponentForModalRequest");
    r.object::<WithType<TextInput>>("TextInputComponentResponse");
    r.enumeration::<TextInputStyle>("TextInputStyleTypes");
    r.object::<WithType<Section>>("SectionComponentForMessageRequest");
    r.object::<WithType<Section>>("SectionComponentResponse");
    r.object::<WithType<TextDisplay>>("TextDisplayComponentForMessageRequest");
    r.object::<WithType<TextDisplay>>("TextDisplayComponentForModalRequest");
    r.object::<WithType<TextDisplay>>("TextDisplayComponentResponse");
    r.object::<WithType<Thumbnail>>("ThumbnailComponentForMessageRequest");
    r.object::<WithType<Thumbnail>>("ThumbnailComponentResponse");
    r.enumeration::<ThumbnailSize>("ThumbnailComponentSizes");
    r.object::<WithType<MediaGallery>>("MediaGalleryComponentForMessageRequest");
    r.object::<WithType<MediaGallery>>("MediaGalleryComponentResponse");
    r.object::<MediaGalleryItem>("MediaGalleryItemForMessageRequest");
    r.object::<MediaGalleryItem>("MediaGalleryItemResponse");
    r.object::<WithType<FileDisplay>>("FileComponentForMessageRequest");
    r.object::<WithType<FileDisplay>>("FileComponentResponse");
    r.object::<WithType<Separator>>("SeparatorComponentForMessageRequest");
    r.object::<WithType<Separator>>("SeparatorComponentResponse");
    r.enumeration::<SeparatorSpacing>("MessageComponentSeparatorSpacingSize");
    r.object::<WithType<Container>>("ContainerComponentForMessageRequest");
    r.object::<WithType<Container>>("ContainerComponentResponse");
    r.object::<WithType<Label>>("LabelComponentForModalRequest");
    r.object::<WithType<FileUpload>>("FileUploadComponentForModalRequest");
    r.object::<WithType<RadioGroup>>("RadioGroupComponentForModalRequest");
    r.object::<WithType<CheckboxGroup>>("CheckboxGroupComponentForModalRequest");
    r.object::<WithType<Checkbox>>("CheckboxComponentForModalRequest");
    r.object::<WithType<ColorPicker>>("ColorPickerComponentForModalRequest");
    r.object::<WithType<Collapsible>>("CollapsibleComponentForMessageRequest");
    // 仕様の受け取る形は `id` だけ (`type` もない)
    r.object::<Collapsible>("CollapsibleComponentResponse");
    r.object::<CollapsibleItem>("CollapsibleItemRequest");
    r.object::<WithType<OverflowMenu>>("OverflowMenuComponentForMessageRequest");
    // 仕様の受け取る形は `id` だけ (`type` もない)
    r.object::<OverflowMenu>("OverflowMenuComponentResponse");
    r.object::<OverflowMenuGroup>("OverflowMenuGroupRequest");
    r.object::<WithType<MenuActionItem>>("MenuActionItemComponentForMessageRequest");
    r.enumeration::<MenuActionItemStyle>("MenuActionItemStyleTypes");
    // 部品の中のメディア (送るときは url だけ)
    r.object::<UnfurledMedia>("UnfurledMediaRequest");
    r.object::<UnfurledMedia>("UnfurledMediaRequestWithAttachmentReferenceRequired");
    r.object::<UnfurledMedia>("UnfurledMediaResponse");
    r.object::<ContentScanMetadata>("ContentScanMetadataResponse");
}
