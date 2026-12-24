//! Domain: message (messages, components, embeds, attachments, reactions, polls, search and so on)

use oxicord_model::*;
use serde::{Deserialize, Serialize};

use crate::registry::Registry;

/// A component's inner type with `type` added.
///
/// A component's `type` is read and written by [`Component`]; the inner types ([`Button`] and so
/// on) do not have it. The spec's component types are checked as the inner type combined with
/// `type`.
#[derive(Serialize, Deserialize)]
struct WithType<T> {
    #[serde(rename = "type")]
    kind: ComponentType,
    #[serde(flatten)]
    inner: T,
}

pub fn register(r: &mut Registry) {
    // Messages (including those in search results, reply targets and forwarded snapshots)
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
    // Interaction info for commands, components and modals in one type
    r.object::<MessageInteractionMetadata>("ApplicationCommandInteractionMetadataResponse");
    r.object::<MessageInteractionMetadata>("MessageComponentInteractionMetadataResponse");
    r.object::<MessageInteractionMetadata>("ModalSubmitInteractionMetadataResponse");
    r.object::<Resolved>("ResolvedObjectsResponse");
    r.object::<PinnedMessage>("PinnedMessageResponse");
    r.object::<PinnedMessages>("PinnedMessagesResponse");
    r.exclude(
        "TypingIndicatorResponse",
        "an empty body with no fields (the typing indicator returns nothing)",
    );

    // Sending and editing (the first message of a forum thread and lobby messages use the same
    // type)
    r.object::<CreateMessage>("MessageCreateRequest");
    r.object::<CreateMessage>("BaseCreateMessageCreateRequest");
    r.object::<CreateMessage>("SDKMessageRequest");
    r.object::<EditMessage>("MessageEditRequestPartial");
    r.object::<CreateThread>("CreateForumThreadRequest");
    r.object::<AllowedMentions>("MessageAllowedMentionsRequest");
    r.enumeration::<AllowedMentionType>("AllowedMentionTypes");

    // Attachments
    r.object::<Attachment>("MessageAttachmentResponse");
    r.object::<Attachment>("AttachmentResponse");
    r.object::<AttachmentRequest>("MessageAttachmentRequest");
    r.object::<ActivitiesAttachment>("ActivitiesAttachmentResponse");

    // Embeds (the same type for received and sent ones; images, thumbnails and videos share a
    // type too)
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

    // Reactions (the emoji is a PartialEmoji)
    r.object::<Reaction>("MessageReactionResponse");
    r.object::<ReactionCountDetails>("MessageReactionCountDetailsResponse");
    r.object::<PartialEmoji>("MessageReactionEmojiResponse");
    r.enumeration::<ReactionType>("ReactionTypes");

    // Polls (the question and answer media and the answers use the same type for sending and
    // receiving)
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

    // Search and listing
    r.object::<MessageSearchResults>("GuildSearchResponse");
    r.object::<SearchIndexNotReady>("SearchIndexNotReadyResponse");
    r.object::<ThreadList>("ThreadsResponse");
    r.object::<ThreadList>("ThreadSearchResponse");
    r.enumeration::<AuthorType>("AuthorType");
    r.enumeration::<SearchHas>("HasOption");
    r.enumeration::<SearchEmbedType>("SearchableEmbedType");

    // Components (the same type for messages and modals, sent and received)
    r.enumeration::<ComponentType>("MessageComponentTypes");
    r.object::<WithType<ActionRow>>("ActionRowComponentForMessageRequest");
    r.object::<WithType<ActionRow>>("ActionRowComponentForModalRequest");
    r.object::<WithType<ActionRow>>("ActionRowComponentResponse");
    r.object::<WithType<Button>>("ButtonComponentForMessageRequest");
    r.object::<WithType<Button>>("ButtonComponentResponse");
    r.enumeration::<ButtonStyle>("ButtonStyleTypes");
    r.object::<PartialEmoji>("ComponentEmojiForRequest");
    r.object::<PartialEmoji>("ComponentEmojiResponse");
    // Select menus (string, user, role, mentionable and channel) in one type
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
    // Options (the same shape for select menus, radio buttons and checkboxes)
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
    // The spec's received shape is only `id` (no `type` either)
    r.object::<Collapsible>("CollapsibleComponentResponse");
    r.object::<CollapsibleItem>("CollapsibleItemRequest");
    r.object::<WithType<OverflowMenu>>("OverflowMenuComponentForMessageRequest");
    // The spec's received shape is only `id` (no `type` either)
    r.object::<OverflowMenu>("OverflowMenuComponentResponse");
    r.object::<OverflowMenuGroup>("OverflowMenuGroupRequest");
    r.object::<WithType<MenuActionItem>>("MenuActionItemComponentForMessageRequest");
    r.enumeration::<MenuActionItemStyle>("MenuActionItemStyleTypes");
    // Media inside components (only url when sending)
    r.object::<UnfurledMedia>("UnfurledMediaRequest");
    r.object::<UnfurledMedia>("UnfurledMediaRequestWithAttachmentReferenceRequired");
    r.object::<UnfurledMedia>("UnfurledMediaResponse");
    r.object::<ContentScanMetadata>("ContentScanMetadataResponse");
}
