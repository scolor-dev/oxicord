//! メッセージとモーダルの部品 (ボタン・セレクトメニュー・テキストなど)。
//!
//! 部品は `type` で形が変わる。[`Component`] がそれを振り分ける。送るものと受け取るものは
//! 同じ型で、受け取るときだけ入る項目 (`id` や、メディアの大きさなど) は `Option` にしている。
//! 種類と項目は公式ドキュメント (developers/components/reference.mdx) から。

use serde::de::Error as _;
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use serde_json::Value;

use crate::{AttachmentId, ChannelType, GenericId, PartialEmoji, SelectDefaultValue, SkuId};

/// 部品。
///
/// どこに置けるかは種類で決まる (メッセージの一番上・アクションロウの中・モーダルの
/// ラベルの中など)。この型は置き場所を区別しない。
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum Component {
    /// ボタンやセレクトメニューを横に並べる (メッセージ)。
    ActionRow(ActionRow),
    /// ボタン (メッセージ)。
    Button(Button),
    /// 文字列のセレクトメニュー (メッセージ・モーダル)。
    StringSelect(SelectMenu),
    /// 文字の入力欄 (モーダル)。
    TextInput(TextInput),
    /// ユーザーのセレクトメニュー (メッセージ・モーダル)。
    UserSelect(SelectMenu),
    /// ロールのセレクトメニュー (メッセージ・モーダル)。
    RoleSelect(SelectMenu),
    /// ユーザーとロールのセレクトメニュー (メッセージ・モーダル)。
    MentionableSelect(SelectMenu),
    /// チャンネルのセレクトメニュー (メッセージ・モーダル)。
    ChannelSelect(SelectMenu),
    /// 文と、その横の部品 (メッセージ)。
    Section(Section),
    /// Markdown の文 (メッセージ・モーダル)。
    TextDisplay(TextDisplay),
    /// 小さな画像 (セクションの横の部品)。
    Thumbnail(Thumbnail),
    /// 画像や動画の並び (メッセージ)。
    MediaGallery(MediaGallery),
    /// 添付したファイル (メッセージ)。
    File(FileDisplay),
    /// 部品の間のすき間 (メッセージ)。
    Separator(Separator),
    /// 部品をまとめる枠 (メッセージ)。
    Container(Container),
    /// 部品に付けるラベルと説明 (モーダル)。
    Label(Label),
    /// ファイルを上げる欄 (モーダル)。
    FileUpload(FileUpload),
    /// 1 つだけ選ぶ選択肢 (モーダル)。
    RadioGroup(RadioGroup),
    /// いくつも選べるチェックボックス (モーダル)。
    CheckboxGroup(CheckboxGroup),
    /// 1 つのチェックボックス (モーダル)。
    Checkbox(Checkbox),
    /// 開け閉めできる部品のまとまり (メッセージ)。
    Collapsible(Collapsible),
    /// 追加の操作のメニュー (メッセージ)。
    OverflowMenu(OverflowMenu),
    /// 追加の操作のメニューの項目。
    MenuActionItem(MenuActionItem),
    /// 色を選ぶ欄 (モーダル)。
    ColorPicker(ColorPicker),
    /// まだ知らない種類。受け取った JSON をそのまま持つ。
    Unknown(Value),
}

int_enum! {
    /// 部品の種類。
    ///
    /// 値は公式の仕様と公式ドキュメント (developers/components/reference.mdx の Component Types) から。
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

/// すべての種類について同じ処理を書く。`$kind` に種類、`$inner` に中身が入る。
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
    /// 種類。
    ///
    /// [`Unknown`](Self::Unknown) のときは JSON の `type` を [`ComponentType::Unknown`] にして
    /// 返す。`type` がないか u8 に収まらないときは `None`。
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

    /// メッセージの中で部品を見分ける番号 (送るときに省くと Discord が振る)。
    #[must_use]
    pub fn id(&self) -> Option<u32> {
        each_component!(self, _kind, inner => inner.id, value => {
            value
                .get("id")
                .and_then(Value::as_u64)
                .and_then(|v| u32::try_from(v).ok())
        })
    }

    /// 中に持っている部品 (アクションロウ・セクション・コンテナなどの子)。
    /// セクションの横の部品とラベルの部品も含む。折りたたみとメニューの子は含まない。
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

/// 書き出すときに `type` を足すための入れ物。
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

/// アクションロウ。ボタンと追加の操作のメニューなら 5 つまで、セレクトメニューなら 1 つを並べる。
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct ActionRow {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<u32>,
    pub components: Vec<Component>,
}

/// ボタン。
///
/// `style` によって要る項目が違う (`LINK` は `url`、`PREMIUM` は `sku_id`、ほかは `custom_id`)。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Button {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<u32>,
    pub style: ButtonStyle,
    /// ボタンの文字 (80 文字まで)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub emoji: Option<PartialEmoji>,
    /// 押されたときに届く ID (1-100 文字)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub custom_id: Option<String>,
    /// 買える SKU (`PREMIUM` のとき)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sku_id: Option<SkuId>,
    /// 開く URL (`LINK` のとき。512 文字まで)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
    /// 押せなくするか。
    #[serde(default, skip_serializing_if = "crate::serde_helpers::is_false")]
    pub disabled: bool,
}

int_enum! {
    /// ボタンの見た目と動き。
    pub enum ButtonStyle: u8 {
        /// いちばん勧める操作。
        Primary = 1,
        /// ほかの操作。
        Secondary = 2,
        /// 成功・確定。
        Success = 3,
        /// 取り消せない操作。
        Danger = 4,
        /// URL を開く。
        Link = 5,
        /// 買う。
        Premium = 6,
    }
}

/// セレクトメニュー (文字列・ユーザー・ロール・ユーザーとロール・チャンネル)。
///
/// 種類は [`Component`] の側で決まる。`options` は文字列のときだけ、`channel_types` は
/// チャンネルのときだけ、`default_values` はそれ以外のときだけ使う。
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct SelectMenu {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<u32>,
    /// 選ばれたときに届く ID (1-100 文字)。
    pub custom_id: String,
    /// 選択肢 (文字列のとき。25 個まで)。
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub options: Vec<SelectOption>,
    /// 出すチャンネルの種類 (チャンネルのとき)。
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub channel_types: Vec<ChannelType>,
    /// 何も選んでいないときの文字 (150 文字まで)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub placeholder: Option<String>,
    /// 最初から選んでおく値 (ユーザー・ロール・チャンネルのとき)。
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub default_values: Vec<SelectDefaultValue>,
    /// 選ぶ数の下限 (0-25。省くと 1)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub min_values: Option<u8>,
    /// 選ぶ数の上限 (1-25。省くと 1)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_values: Option<u8>,
    /// モーダルで、選ばないと送れないか (省くと `true`。メッセージでは無視される)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub required: Option<bool>,
    /// 選べなくするか (メッセージだけ。モーダルで使うとエラー)。
    #[serde(default, skip_serializing_if = "crate::serde_helpers::is_false")]
    pub disabled: bool,
}

/// 選択肢 (文字列のセレクトメニュー・ラジオボタン・チェックボックスの並び)。
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct SelectOption {
    /// 見せる名前 (100 文字まで)。
    pub label: String,
    /// 選ばれたときに届く値 (100 文字まで)。
    pub value: String,
    /// 説明 (100 文字まで)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// 絵文字 (セレクトメニューだけ)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub emoji: Option<PartialEmoji>,
    /// 最初から選んでおくか。
    #[serde(default, skip_serializing_if = "crate::serde_helpers::is_false")]
    pub default: bool,
}

/// 文字の入力欄 (モーダル)。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TextInput {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<u32>,
    /// 送られたときに届く ID (1-100 文字)。
    pub custom_id: String,
    pub style: TextInputStyle,
    /// 欄の名前 (45 文字まで。古い形。[`Label`] で包むほうがよい)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
    /// 文字数の下限 (0-4000)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub min_length: Option<u16>,
    /// 文字数の上限 (1-4000)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_length: Option<u16>,
    /// 入力しないと送れないか (省くと `true`)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub required: Option<bool>,
    /// 最初から入れておく文字 (4000 文字まで)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub value: Option<String>,
    /// 空のときに出す文字 (100 文字まで)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub placeholder: Option<String>,
}

int_enum! {
    /// 文字の入力欄の形。
    pub enum TextInputStyle: u8 {
        /// 1 行。
        Short = 1,
        /// 複数行。
        Paragraph = 2,
    }
}

/// セクション。1-3 個の文と、その横の部品 (ボタン・サムネイル・追加の操作のメニュー)。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Section {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<u32>,
    /// 文 ([`TextDisplay`])。
    pub components: Vec<Component>,
    /// 横の部品。
    pub accessory: Box<Component>,
}

/// Markdown の文。メンションも使える。
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct TextDisplay {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<u32>,
    /// 文 (メッセージやモーダルの文の部品を合わせて 4000 文字まで)。
    pub content: String,
}

/// 小さな画像 (セクションの横の部品)。
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct Thumbnail {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<u32>,
    pub media: UnfurledMedia,
    /// 代替テキスト (1024 文字まで)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// ネタバレ (ぼかす) か。
    #[serde(default, skip_serializing_if = "crate::serde_helpers::is_false")]
    pub spoiler: bool,
    /// 大きさ (省くと `LARGE_RESPONSIVE`)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub size: Option<ThumbnailSize>,
}

int_enum! {
    /// サムネイルの大きさ。
    pub enum ThumbnailSize: u8 {
        /// 広い画面では大、スマートフォンでは中。
        LargeResponsive = 0,
        /// いつも大。
        Large = 1,
        /// 広い画面では中、スマートフォンでは小。
        MediumResponsive = 2,
        /// いつも中。
        Medium = 3,
        /// いつも小。
        Small = 4,
    }
}

/// 画像や動画の並び (1-10 個)。
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct MediaGallery {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<u32>,
    pub items: Vec<MediaGalleryItem>,
}

/// 画像や動画の並びの 1 つ。
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct MediaGalleryItem {
    pub media: UnfurledMedia,
    /// 代替テキスト (1024 文字まで)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// ネタバレ (ぼかす) か。
    #[serde(default, skip_serializing_if = "crate::serde_helpers::is_false")]
    pub spoiler: bool,
}

/// 添付したファイル。`file` の URL は `attachment://ファイル名` だけ使える。
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct FileDisplay {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<u32>,
    pub file: UnfurledMedia,
    /// ネタバレ (ぼかす) か。
    #[serde(default, skip_serializing_if = "crate::serde_helpers::is_false")]
    pub spoiler: bool,
    /// ファイル名 (受け取るときだけ)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// 大きさ (バイト。受け取るときだけ)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub size: Option<u64>,
}

/// 部品の間のすき間。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Separator {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<u32>,
    /// 線を引くか (省くと `true`)。
    #[serde(default = "crate::serde_helpers::default_true")]
    pub divider: bool,
    /// すき間の大きさ (省くと `SMALL`)。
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
    /// すき間の大きさ。
    pub enum SeparatorSpacing: u8 {
        Small = 1,
        Large = 2,
    }
}

/// 部品をまとめる枠。
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct Container {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<u32>,
    /// 中の部品 (アクションロウ・文・セクション・メディア・すき間・ファイル・折りたたみ)。
    pub components: Vec<Component>,
    /// 左の線の色 (0xRRGGBB)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub accent_color: Option<u32>,
    /// ネタバレ (ぼかす) か。
    #[serde(default, skip_serializing_if = "crate::serde_helpers::is_false")]
    pub spoiler: bool,
}

/// 部品に付けるラベルと説明 (モーダル)。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Label {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<u32>,
    /// ラベル (45 文字まで)。
    pub label: String,
    /// 説明 (100 文字まで)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// 中の部品 (入力欄・セレクトメニュー・ファイル・ラジオボタン・チェックボックス・色)。
    pub component: Box<Component>,
}

/// ファイルを上げる欄 (モーダル)。
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct FileUpload {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<u32>,
    /// 送られたときに届く ID (1-100 文字)。
    pub custom_id: String,
    /// ファイルの数の下限 (0-10。省くと 1)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub min_values: Option<u8>,
    /// ファイルの数の上限 (1-10。省くと 1)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_values: Option<u8>,
    /// 上げないと送れないか (省くと `true`)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub required: Option<bool>,
    /// 受け付けるファイル (`image`, `video`, `audio` か、`.pdf` のような拡張子。10 個まで)。
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub file_types: Vec<String>,
}

/// 1 つだけ選ぶ選択肢 (モーダル)。
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct RadioGroup {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<u32>,
    /// 送られたときに届く ID (1-100 文字)。
    pub custom_id: String,
    /// 選択肢 (2-10 個)。
    pub options: Vec<SelectOption>,
    /// 選ばないと送れないか (省くと `true`)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub required: Option<bool>,
}

/// いくつも選べるチェックボックスの並び (モーダル)。
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct CheckboxGroup {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<u32>,
    /// 送られたときに届く ID (1-100 文字)。
    pub custom_id: String,
    /// 選択肢 (1-10 個)。
    pub options: Vec<SelectOption>,
    /// 選ぶ数の下限 (0-10。省くと 1)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub min_values: Option<u8>,
    /// 選ぶ数の上限 (1-10。省くと選択肢の数)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_values: Option<u8>,
    /// 選ばないと送れないか (省くと `true`)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub required: Option<bool>,
}

/// 1 つのチェックボックス (モーダル)。
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct Checkbox {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<u32>,
    /// 送られたときに届く ID (1-100 文字)。
    pub custom_id: String,
    /// 最初からチェックしておくか。
    #[serde(default, skip_serializing_if = "crate::serde_helpers::is_false")]
    pub default: bool,
}

/// 色を選ぶ欄 (モーダル)。
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct ColorPicker {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<u32>,
    /// 送られたときに届く ID (1-100 文字)。
    pub custom_id: String,
    /// 選ばないと送れないか (省くと `true`)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub required: Option<bool>,
    /// 最初に選んでおく色 (0xRRGGBB)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub default: Option<u32>,
}

/// 開け閉めできる部品のまとまり (1-10 個)。
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct Collapsible {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<u32>,
    #[serde(default)]
    pub items: Vec<CollapsibleItem>,
}

/// 開け閉めできる部品のまとまりの 1 つ。
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct CollapsibleItem {
    /// 見出し (1-100 文字)。
    pub label: String,
    /// 見出しの下の文 (1-100 文字)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// 最初から開いておくか。
    #[serde(default, skip_serializing_if = "crate::serde_helpers::is_false")]
    pub expanded: bool,
    /// 開いたときに出す部品 (アクションロウ・セクション・文・メディア・ファイル・すき間)。
    pub components: Vec<Component>,
}

/// 追加の操作のメニュー (1-8 個のまとまり。項目は合わせて 8 個まで)。
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct OverflowMenu {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<u32>,
    #[serde(default)]
    pub groups: Vec<OverflowMenuGroup>,
}

/// 追加の操作のメニューのまとまり。
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct OverflowMenuGroup {
    /// 見出し (1-80 文字)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
    /// 項目 ([`MenuActionItem`]。1-8 個)。
    pub components: Vec<Component>,
}

/// 追加の操作のメニューの項目。
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct MenuActionItem {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<u32>,
    /// 項目の文字 (1-80 文字)。
    pub label: String,
    /// 選ばれたときに届く ID (1-100 文字)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub custom_id: Option<String>,
    /// 開く URL (`LINK` のとき。512 文字まで)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
    /// 見た目と動き (省くと `DEFAULT`)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub style: Option<MenuActionItemStyle>,
    /// 選べなくするか。
    #[serde(default, skip_serializing_if = "crate::serde_helpers::is_false")]
    pub disabled: bool,
    /// 項目の下の文 (1-100 文字)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub emoji: Option<PartialEmoji>,
}

int_enum! {
    /// 追加の操作のメニューの項目の見た目と動き。
    pub enum MenuActionItemStyle: u8 {
        /// ふつうの操作。
        Default = 1,
        /// 取り消せない操作。
        Danger = 2,
        /// URL を開く。
        Link = 3,
    }
}

/// 部品の中のメディア (URL か `attachment://ファイル名`)。
///
/// 送るときは `url` だけを決められる。ほかは Discord が入れる。
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct UnfurledMedia {
    pub url: String,
    /// Discord を通した URL。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub proxy_url: Option<String>,
    /// 画像・動画の高さ。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub height: Option<u32>,
    /// 画像・動画の幅。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub width: Option<u32>,
    /// 画像・動画の仮の絵 (thumbhash)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub placeholder: Option<String>,
    /// `placeholder` の版。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub placeholder_version: Option<u32>,
    /// メディアタイプ。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub content_type: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub flags: Option<UnfurledMediaFlags>,
    /// Discord の内容の検査の結果 (検査したとき)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub content_scan_metadata: Option<ContentScanMetadata>,
    /// 添付として上げたとき、その添付。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub attachment_id: Option<AttachmentId>,
    /// メディアの ID (何の ID かは公式ドキュメントにない)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<GenericId>,
}

flags! {
    /// 部品の中のメディアのフラグ。
    ///
    /// ビットは公式ドキュメント (developers/components/reference.mdx の Unfurled Media Item Flags) から。
    pub struct UnfurledMediaFlags: u64 {
        /// 動く画像。
        const IS_ANIMATED = 1 << 0;
    }
}

/// Discord の内容の検査の結果。
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct ContentScanMetadata {
    #[serde(default)]
    pub flags: ContentScanFlags,
}

flags! {
    /// Discord の内容の検査の結果のフラグ。
    ///
    /// ビットは公式ドキュメント (developers/components/reference.mdx の Content Scan Metadata Flags) から。
    pub struct ContentScanFlags: u64 {
        /// 露骨な内容。
        const IS_EXPLICIT_CONTENT = 1 << 0;
        /// 残虐な内容。
        const IS_GORE_CONTENT = 1 << 1;
        /// 自傷の内容。
        const IS_SELF_HARM_CONTENT = 1 << 2;
    }
}
