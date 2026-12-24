//! Message and modal components (buttons, select menus, text, and so on).
//!
//! A component's shape depends on its `type`; [`Component`] dispatches on it. Sent and received components
//! share the same types; fields present only when receiving (such as `id` and media sizes) are `Option`.
//! Types and fields are from the official docs (developers/components/reference.mdx).

use serde::de::Error as _;
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use serde_json::Value;

use crate::{AttachmentId, ChannelType, GenericId, PartialEmoji, SelectDefaultValue, SkuId};

/// A component.
///
/// Where it can be placed depends on the type (the top level of a message, inside an action row, inside
/// a modal label, and so on). This type does not distinguish placement.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum Component {
    /// Lays out buttons and select menus horizontally (messages).
    ActionRow(ActionRow),
    /// A button (messages).
    Button(Button),
    /// A string select menu (messages, modals).
    StringSelect(SelectMenu),
    /// A text input (modals).
    TextInput(TextInput),
    /// A user select menu (messages, modals).
    UserSelect(SelectMenu),
    /// A role select menu (messages, modals).
    RoleSelect(SelectMenu),
    /// A user and role select menu (messages, modals).
    MentionableSelect(SelectMenu),
    /// A channel select menu (messages, modals).
    ChannelSelect(SelectMenu),
    /// Text with an accessory component beside it (messages).
    Section(Section),
    /// Markdown text (messages, modals).
    TextDisplay(TextDisplay),
    /// A small image (a section accessory).
    Thumbnail(Thumbnail),
    /// A gallery of images and videos (messages).
    MediaGallery(MediaGallery),
    /// An attached file (messages).
    File(FileDisplay),
    /// Spacing between components (messages).
    Separator(Separator),
    /// A container that groups components (messages).
    Container(Container),
    /// A label and description for a component (modals).
    Label(Label),
    /// A file upload field (modals).
    FileUpload(FileUpload),
    /// Single-choice options (modals).
    RadioGroup(RadioGroup),
    /// Multi-select checkboxes (modals).
    CheckboxGroup(CheckboxGroup),
    /// A single checkbox (modals).
    Checkbox(Checkbox),
    /// A collapsible group of components (messages).
    Collapsible(Collapsible),
    /// An overflow menu of extra actions (messages).
    OverflowMenu(OverflowMenu),
    /// An item of an overflow menu.
    MenuActionItem(MenuActionItem),
    /// A color picker field (modals).
    ColorPicker(ColorPicker),
    /// A type not known yet. Holds the received JSON as-is.
    Unknown(Value),
}

int_enum! {
    /// The type of a component.
    ///
    /// Values are from the `OpenAPI` spec and the official docs (Component Types in developers/components/reference.mdx).
    pub enum ComponentType: u8 {
        ActionRow = 1,
        Button = 2,
        StringSelect = 3,
        TextInput = 4,
        UserSelect = 5,
        RoleSelect = 6,
        MentionableSelect = 7,
        ChannelSelect = 8,
        Section = 9,
        TextDisplay = 10,
        Thumbnail = 11,
        MediaGallery = 12,
        File = 13,
        Separator = 14,
        Container = 17,
        Label = 18,
        FileUpload = 19,
        RadioGroup = 21,
        CheckboxGroup = 22,
        Checkbox = 23,
        Collapsible = 24,
        OverflowMenu = 25,
        MenuActionItem = 26,
        ColorPicker = 28,
    }
}

/// Writes the same code for every type. `$kind` is bound to the type, `$inner` to the contents.
macro_rules! each_component {
    ($value:expr, $kind:ident, $inner:ident => $body:expr, $unknown:ident => $other:expr) => {
        match $value {
            Component::ActionRow($inner) => {
                let $kind = ComponentType::ActionRow;
                $body
            }
            Component::Button($inner) => {
                let $kind = ComponentType::Button;
                $body
            }
            Component::StringSelect($inner) => {
                let $kind = ComponentType::StringSelect;
                $body
            }
            Component::TextInput($inner) => {
                let $kind = ComponentType::TextInput;
                $body
            }
            Component::UserSelect($inner) => {
                let $kind = ComponentType::UserSelect;
                $body
            }
            Component::RoleSelect($inner) => {
                let $kind = ComponentType::RoleSelect;
                $body
            }
            Component::MentionableSelect($inner) => {
                let $kind = ComponentType::MentionableSelect;
                $body
            }
            Component::ChannelSelect($inner) => {
                let $kind = ComponentType::ChannelSelect;
                $body
            }
            Component::Section($inner) => {
                let $kind = ComponentType::Section;
                $body
            }
            Component::TextDisplay($inner) => {
                let $kind = ComponentType::TextDisplay;
                $body
            }
            Component::Thumbnail($inner) => {
                let $kind = ComponentType::Thumbnail;
                $body
            }
            Component::MediaGallery($inner) => {
                let $kind = ComponentType::MediaGallery;
                $body
            }
            Component::File($inner) => {
                let $kind = ComponentType::File;
                $body
            }
            Component::Separator($inner) => {
                let $kind = ComponentType::Separator;
                $body
            }
            Component::Container($inner) => {
                let $kind = ComponentType::Container;
                $body
            }
            Component::Label($inner) => {
                let $kind = ComponentType::Label;
                $body
            }
            Component::FileUpload($inner) => {
                let $kind = ComponentType::FileUpload;
                $body
            }
            Component::RadioGroup($inner) => {
                let $kind = ComponentType::RadioGroup;
                $body
            }
            Component::CheckboxGroup($inner) => {
                let $kind = ComponentType::CheckboxGroup;
                $body
            }
            Component::Checkbox($inner) => {
                let $kind = ComponentType::Checkbox;
                $body
            }
            Component::Collapsible($inner) => {
                let $kind = ComponentType::Collapsible;
                $body
            }
            Component::OverflowMenu($inner) => {
                let $kind = ComponentType::OverflowMenu;
                $body
            }
            Component::MenuActionItem($inner) => {
                let $kind = ComponentType::MenuActionItem;
                $body
            }
            Component::ColorPicker($inner) => {
                let $kind = ComponentType::ColorPicker;
                $body
            }
            Component::Unknown($unknown) => $other,
        }
    };
}

impl Component {
    /// The type.
    ///
    /// For [`Unknown`](Self::Unknown), returns the JSON `type` as [`ComponentType::Unknown`].
    /// Returns `None` if `type` is missing or does not fit in a u8.
    #[must_use]
    pub fn kind(&self) -> Option<ComponentType> {
        each_component!(self, kind, _inner => Some(kind), value => {
            value
                .get("type")
                .and_then(Value::as_u64)
                .and_then(|v| u8::try_from(v).ok())
                .map(ComponentType::Unknown)
        })
    }

    /// A number identifying the component within the message (assigned by Discord if omitted when sending).
    #[must_use]
    pub fn id(&self) -> Option<u32> {
        each_component!(self, _kind, inner => inner.id, value => {
            value
                .get("id")
                .and_then(Value::as_u64)
                .and_then(|v| u32::try_from(v).ok())
        })
    }

    /// The components it holds (children of action rows, sections, containers, and so on).
    /// Includes section accessories and label components. Does not include children of collapsibles and menus.
    #[must_use]
    pub fn children(&self) -> Vec<&Self> {
        match self {
            Self::ActionRow(row) => row.components.iter().collect(),
            Self::Section(section) => section
                .components
                .iter()
                .chain(std::iter::once(section.accessory.as_ref()))
                .collect(),
            Self::Container(container) => container.components.iter().collect(),
            Self::Label(label) => vec![label.component.as_ref()],
            _ => Vec::new(),
        }
    }
}

/// A wrapper that adds `type` when serializing.
#[derive(Serialize)]
struct TaggedComponent<'a, T> {
    #[serde(rename = "type")]
    kind: ComponentType,
    #[serde(flatten)]
    inner: &'a T,
}

impl Serialize for Component {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        each_component!(self, kind, inner => TaggedComponent { kind, inner }.serialize(serializer),
            value => value.serialize(serializer))
    }
}

impl<'de> Deserialize<'de> for Component {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        fn read<'de, T: Deserialize<'de>, E: serde::de::Error>(value: Value) -> Result<T, E> {
            T::deserialize(value).map_err(E::custom)
        }

        let value = Value::deserialize(deserializer)?;
        let kind = value
            .get("type")
            .and_then(Value::as_u64)
            .ok_or_else(|| D::Error::missing_field("type"))?;
        let Ok(kind) = u8::try_from(kind) else {
            return Ok(Self::Unknown(value));
        };
        Ok(match ComponentType::from(kind) {
            ComponentType::ActionRow => Self::ActionRow(read(value)?),
            ComponentType::Button => Self::Button(read(value)?),
            ComponentType::StringSelect => Self::StringSelect(read(value)?),
            ComponentType::TextInput => Self::TextInput(read(value)?),
            ComponentType::UserSelect => Self::UserSelect(read(value)?),
            ComponentType::RoleSelect => Self::RoleSelect(read(value)?),
            ComponentType::MentionableSelect => Self::MentionableSelect(read(value)?),
            ComponentType::ChannelSelect => Self::ChannelSelect(read(value)?),
            ComponentType::Section => Self::Section(read(value)?),
            ComponentType::TextDisplay => Self::TextDisplay(read(value)?),
            ComponentType::Thumbnail => Self::Thumbnail(read(value)?),
            ComponentType::MediaGallery => Self::MediaGallery(read(value)?),
            ComponentType::File => Self::File(read(value)?),
            ComponentType::Separator => Self::Separator(read(value)?),
            ComponentType::Container => Self::Container(read(value)?),
            ComponentType::Label => Self::Label(read(value)?),
            ComponentType::FileUpload => Self::FileUpload(read(value)?),
            ComponentType::RadioGroup => Self::RadioGroup(read(value)?),
            ComponentType::CheckboxGroup => Self::CheckboxGroup(read(value)?),
            ComponentType::Checkbox => Self::Checkbox(read(value)?),
            ComponentType::Collapsible => Self::Collapsible(read(value)?),
            ComponentType::OverflowMenu => Self::OverflowMenu(read(value)?),
            ComponentType::MenuActionItem => Self::MenuActionItem(read(value)?),
            ComponentType::ColorPicker => Self::ColorPicker(read(value)?),
            ComponentType::Unknown(_) => Self::Unknown(value),
        })
    }
}

/// An action row. Holds up to 5 buttons and overflow menus, or 1 select menu.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct ActionRow {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<u32>,
    pub components: Vec<Component>,
}

/// A button.
///
/// The required fields depend on `style` (`url` for `LINK`, `sku_id` for `PREMIUM`, `custom_id` otherwise).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Button {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<u32>,
    pub style: ButtonStyle,
    /// The button text (up to 80 characters).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub emoji: Option<PartialEmoji>,
    /// The ID delivered when clicked (1-100 characters).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub custom_id: Option<String>,
    /// The purchasable SKU (for `PREMIUM`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sku_id: Option<SkuId>,
    /// The URL to open (for `LINK`; up to 512 characters).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
    /// Whether it is disabled.
    #[serde(default, skip_serializing_if = "crate::serde_helpers::is_false")]
    pub disabled: bool,
}

int_enum! {
    /// The look and behavior of a button.
    pub enum ButtonStyle: u8 {
        /// The most recommended action.
        Primary = 1,
        /// Other actions.
        Secondary = 2,
        /// Success or confirmation.
        Success = 3,
        /// An irreversible action.
        Danger = 4,
        /// Opens a URL.
        Link = 5,
        /// Purchases.
        Premium = 6,
    }
}

/// A select menu (string, user, role, user and role, or channel).
///
/// The kind is determined by [`Component`]. `options` is used only for strings, `channel_types` only for
/// channels, and `default_values` only for the others.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct SelectMenu {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<u32>,
    /// The ID delivered when selected (1-100 characters).
    pub custom_id: String,
    /// The options (for strings; up to 25).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub options: Vec<SelectOption>,
    /// The channel types to show (for channels).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub channel_types: Vec<ChannelType>,
    /// Text shown when nothing is selected (up to 150 characters).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub placeholder: Option<String>,
    /// Values selected by default (for users, roles, and channels).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub default_values: Vec<SelectDefaultValue>,
    /// The minimum number of selections (0-25; 1 if omitted).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub min_values: Option<u8>,
    /// The maximum number of selections (1-25; 1 if omitted).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_values: Option<u8>,
    /// In a modal, whether a selection is required to submit (`true` if omitted; ignored in messages).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub required: Option<bool>,
    /// Whether it is disabled (messages only; an error in modals).
    #[serde(default, skip_serializing_if = "crate::serde_helpers::is_false")]
    pub disabled: bool,
}

/// An option (for string select menus, radio groups, and checkbox groups).
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct SelectOption {
    /// The displayed name (up to 100 characters).
    pub label: String,
    /// The value delivered when selected (up to 100 characters).
    pub value: String,
    /// The description (up to 100 characters).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// The emoji (select menus only).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub emoji: Option<PartialEmoji>,
    /// Whether it is selected by default.
    #[serde(default, skip_serializing_if = "crate::serde_helpers::is_false")]
    pub default: bool,
}

/// A text input (modals).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TextInput {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<u32>,
    /// The ID delivered on submit (1-100 characters).
    pub custom_id: String,
    pub style: TextInputStyle,
    /// The field name (up to 45 characters; legacy; wrapping it in a [`Label`] is preferred).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
    /// The minimum length (0-4000).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub min_length: Option<u16>,
    /// The maximum length (1-4000).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_length: Option<u16>,
    /// Whether input is required to submit (`true` if omitted).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub required: Option<bool>,
    /// Text prefilled from the start (up to 4000 characters).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub value: Option<String>,
    /// Text shown when empty (up to 100 characters).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub placeholder: Option<String>,
}

int_enum! {
    /// The style of a text input.
    pub enum TextInputStyle: u8 {
        /// Single line.
        Short = 1,
        /// Multiple lines.
        Paragraph = 2,
    }
}

/// A section: 1-3 texts with an accessory component beside them (a button, thumbnail, or overflow menu).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Section {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<u32>,
    /// The texts ([`TextDisplay`]).
    pub components: Vec<Component>,
    /// The accessory.
    pub accessory: Box<Component>,
}

/// Markdown text. Mentions can be used.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct TextDisplay {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<u32>,
    /// The text (up to 4000 characters across all text components of a message or modal).
    pub content: String,
}

/// A small image (a section accessory).
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct Thumbnail {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<u32>,
    pub media: UnfurledMedia,
    /// Alt text (up to 1024 characters).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// Whether it is a spoiler (blurred).
    #[serde(default, skip_serializing_if = "crate::serde_helpers::is_false")]
    pub spoiler: bool,
    /// The size (`LARGE_RESPONSIVE` if omitted).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub size: Option<ThumbnailSize>,
}

int_enum! {
    /// The size of a thumbnail.
    pub enum ThumbnailSize: u8 {
        /// Large on wide screens, medium on smartphones.
        LargeResponsive = 0,
        /// Always large.
        Large = 1,
        /// Medium on wide screens, small on smartphones.
        MediumResponsive = 2,
        /// Always medium.
        Medium = 3,
        /// Always small.
        Small = 4,
    }
}

/// A gallery of images and videos (1-10 items).
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct MediaGallery {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<u32>,
    pub items: Vec<MediaGalleryItem>,
}

/// One item of a gallery of images and videos.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct MediaGalleryItem {
    pub media: UnfurledMedia,
    /// Alt text (up to 1024 characters).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// Whether it is a spoiler (blurred).
    #[serde(default, skip_serializing_if = "crate::serde_helpers::is_false")]
    pub spoiler: bool,
}

/// An attached file. The `file` URL may only be `attachment://<filename>`.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct FileDisplay {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<u32>,
    pub file: UnfurledMedia,
    /// Whether it is a spoiler (blurred).
    #[serde(default, skip_serializing_if = "crate::serde_helpers::is_false")]
    pub spoiler: bool,
    /// The file name (only when receiving).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// The size (bytes; only when receiving).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub size: Option<u64>,
}

/// Spacing between components.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Separator {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<u32>,
    /// Whether to draw a divider line (`true` if omitted).
    #[serde(default = "crate::serde_helpers::default_true")]
    pub divider: bool,
    /// The spacing size (`SMALL` if omitted).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub spacing: Option<SeparatorSpacing>,
}

impl Default for Separator {
    fn default() -> Self {
        Self {
            id: None,
            divider: true,
            spacing: None,
        }
    }
}

int_enum! {
    /// The spacing size.
    pub enum SeparatorSpacing: u8 {
        Small = 1,
        Large = 2,
    }
}

/// A container that groups components.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct Container {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<u32>,
    /// The inner components (action rows, texts, sections, media, separators, files, collapsibles).
    pub components: Vec<Component>,
    /// The accent color on the left (0xRRGGBB).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub accent_color: Option<u32>,
    /// Whether it is a spoiler (blurred).
    #[serde(default, skip_serializing_if = "crate::serde_helpers::is_false")]
    pub spoiler: bool,
}

/// A label and description for a component (modals).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Label {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<u32>,
    /// The label (up to 45 characters).
    pub label: String,
    /// The description (up to 100 characters).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// The inner component (a text input, select menu, file upload, radio group, checkbox, or color picker).
    pub component: Box<Component>,
}

/// A file upload field (modals).
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct FileUpload {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<u32>,
    /// The ID delivered on submit (1-100 characters).
    pub custom_id: String,
    /// The minimum number of files (0-10; 1 if omitted).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub min_values: Option<u8>,
    /// The maximum number of files (1-10; 1 if omitted).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_values: Option<u8>,
    /// Whether an upload is required to submit (`true` if omitted).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub required: Option<bool>,
    /// Accepted files (`image`, `video`, `audio`, or extensions such as `.pdf`; up to 10).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub file_types: Vec<String>,
}

/// Single-choice options (modals).
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct RadioGroup {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<u32>,
    /// The ID delivered on submit (1-100 characters).
    pub custom_id: String,
    /// The options (2-10).
    pub options: Vec<SelectOption>,
    /// Whether a selection is required to submit (`true` if omitted).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub required: Option<bool>,
}

/// A group of multi-select checkboxes (modals).
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct CheckboxGroup {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<u32>,
    /// The ID delivered on submit (1-100 characters).
    pub custom_id: String,
    /// The options (1-10).
    pub options: Vec<SelectOption>,
    /// The minimum number of selections (0-10; 1 if omitted).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub min_values: Option<u8>,
    /// The maximum number of selections (1-10; the number of options if omitted).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_values: Option<u8>,
    /// Whether a selection is required to submit (`true` if omitted).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub required: Option<bool>,
}

/// A single checkbox (modals).
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct Checkbox {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<u32>,
    /// The ID delivered on submit (1-100 characters).
    pub custom_id: String,
    /// Whether it is checked by default.
    #[serde(default, skip_serializing_if = "crate::serde_helpers::is_false")]
    pub default: bool,
}

/// A color picker field (modals).
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct ColorPicker {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<u32>,
    /// The ID delivered on submit (1-100 characters).
    pub custom_id: String,
    /// Whether a selection is required to submit (`true` if omitted).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub required: Option<bool>,
    /// The color selected by default (0xRRGGBB).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub default: Option<u32>,
}

/// A collapsible group of components (1-10 items).
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct Collapsible {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<u32>,
    #[serde(default)]
    pub items: Vec<CollapsibleItem>,
}

/// One item of a collapsible group of components.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct CollapsibleItem {
    /// The heading (1-100 characters).
    pub label: String,
    /// Text below the heading (1-100 characters).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// Whether it is expanded by default.
    #[serde(default, skip_serializing_if = "crate::serde_helpers::is_false")]
    pub expanded: bool,
    /// The components shown when expanded (action rows, sections, texts, media, files, separators).
    pub components: Vec<Component>,
}

/// An overflow menu of extra actions (1-8 groups; up to 8 items in total).
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct OverflowMenu {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<u32>,
    #[serde(default)]
    pub groups: Vec<OverflowMenuGroup>,
}

/// A group in an overflow menu.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct OverflowMenuGroup {
    /// The heading (1-80 characters).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
    /// The items ([`MenuActionItem`]; 1-8).
    pub components: Vec<Component>,
}

/// An item of an overflow menu.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct MenuActionItem {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<u32>,
    /// The item text (1-80 characters).
    pub label: String,
    /// The ID delivered when selected (1-100 characters).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub custom_id: Option<String>,
    /// The URL to open (for `LINK`; up to 512 characters).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
    /// The look and behavior (`DEFAULT` if omitted).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub style: Option<MenuActionItemStyle>,
    /// Whether it is disabled.
    #[serde(default, skip_serializing_if = "crate::serde_helpers::is_false")]
    pub disabled: bool,
    /// Text below the item (1-100 characters).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub emoji: Option<PartialEmoji>,
}

int_enum! {
    /// The look and behavior of an overflow menu item.
    pub enum MenuActionItemStyle: u8 {
        /// A regular action.
        Default = 1,
        /// An irreversible action.
        Danger = 2,
        /// Opens a URL.
        Link = 3,
    }
}

/// Media inside a component (a URL or `attachment://<filename>`).
///
/// Only `url` can be set when sending. Discord fills in the rest.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct UnfurledMedia {
    pub url: String,
    /// The proxied URL.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub proxy_url: Option<String>,
    /// The height of an image or video.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub height: Option<u32>,
    /// The width of an image or video.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub width: Option<u32>,
    /// A placeholder image for an image or video (thumbhash).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub placeholder: Option<String>,
    /// The version of `placeholder`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub placeholder_version: Option<u32>,
    /// The media type.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub content_type: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub flags: Option<UnfurledMediaFlags>,
    /// The result of Discord's content scan (if scanned).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub content_scan_metadata: Option<ContentScanMetadata>,
    /// If uploaded as an attachment, that attachment.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub attachment_id: Option<AttachmentId>,
    /// The media ID (the official docs do not say what it identifies).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<GenericId>,
}

flags! {
    /// Flags of media inside a component.
    ///
    /// Bits are from the official docs (Unfurled Media Item Flags in developers/components/reference.mdx).
    pub struct UnfurledMediaFlags: u64 {
        /// An animated image.
        const IS_ANIMATED = 1 << 0;
    }
}

/// The result of Discord's content scan.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct ContentScanMetadata {
    #[serde(default)]
    pub flags: ContentScanFlags,
}

flags! {
    /// Flags of the result of Discord's content scan.
    ///
    /// Bits are from the official docs (Content Scan Metadata Flags in developers/components/reference.mdx).
    pub struct ContentScanFlags: u64 {
        /// Explicit content.
        const IS_EXPLICIT_CONTENT = 1 << 0;
        /// Gore.
        const IS_GORE_CONTENT = 1 << 1;
        /// Self-harm content.
        const IS_SELF_HARM_CONTENT = 1 << 2;
    }
}
