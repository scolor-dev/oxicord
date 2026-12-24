//! Stickers.

use serde::{Deserialize, Serialize};

use crate::{GenericId, GuildId, Nullable, SkuId, StickerId, StickerPackId, User};

/// A sticker. Covers both standard stickers (those in packs) and server stickers.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Sticker {
    pub id: StickerId,
    /// For a standard sticker, the pack it belongs to.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pack_id: Option<StickerPackId>,
    pub name: String,
    pub description: Option<String>,
    /// Words used for suggestions (comma-separated for standard stickers).
    pub tags: String,
    #[serde(rename = "type")]
    pub kind: StickerType,
    pub format_type: Option<StickerFormatType>,
    /// Whether a server sticker is usable (`false` when it becomes unusable because boosts were lost). `true` if omitted.
    #[serde(default = "crate::serde_helpers::default_true")]
    pub available: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub guild_id: Option<GuildId>,
    /// The user who uploaded the server sticker (only with the required permissions).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub user: Option<User>,
    /// The sort order of a standard sticker within its pack.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sort_value: Option<i32>,
}

int_enum! {
    /// The type of a sticker.
    pub enum StickerType: u8 {
        /// A standard sticker (in a pack).
        Standard = 1,
        /// A server sticker.
        Guild = 2,
    }
}

int_enum! {
    /// The image format of a sticker.
    pub enum StickerFormatType: u8 {
        Png = 1,
        Apng = 2,
        Lottie = 3,
        Gif = 4,
    }
}

/// A pack of standard stickers.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StickerPack {
    pub id: StickerPackId,
    pub stickers: Vec<Sticker>,
    pub name: String,
    pub sku_id: SkuId,
    /// The sticker shown on the cover.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cover_sticker_id: Option<StickerId>,
    pub description: Option<String>,
    /// The ID of the banner image.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub banner_asset_id: Option<GenericId>,
}

/// A list of sticker packs (`GET /sticker-packs`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StickerPacks {
    pub sticker_packs: Vec<StickerPack>,
}

/// The non-file fields used when creating a server sticker (`POST /guilds/{id}/stickers`).
///
/// Sent not as JSON but as `multipart/form-data` fields, together with the image file (`file`).
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct CreateSticker {
    /// The name (2-30 characters).
    pub name: String,
    /// Words used for autocomplete and suggestions (up to 200 characters).
    pub tags: String,
    /// The description (empty or 2-100 characters).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
}

/// Edits a server sticker (`PATCH /guilds/{id}/stickers/{sticker_id}`). Only the fields sent are changed.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct EditSticker {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tags: Option<String>,
    /// The description. Null clears it.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub description: Nullable<String>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decodes_documented_example() {
        // The Sticker example from the official docs
        let sticker: Sticker = serde_json::from_str(
            r#"{
              "id": "749054660769218631",
              "name": "Wave",
              "tags": "wumpus, hello, sup, hi",
              "type": 1,
              "format_type": 3,
              "description": "Wumpus waves hello",
              "pack_id": "847199849233514549",
              "sort_value": 12
            }"#,
        )
        .unwrap();
        assert_eq!(sticker.kind, StickerType::Standard);
        assert_eq!(sticker.format_type, Some(StickerFormatType::Lottie));
        assert_eq!(
            sticker.pack_id,
            Some(StickerPackId::new(847_199_849_233_514_549))
        );
        assert_eq!(sticker.sort_value, Some(12));
        assert!(sticker.available);
    }
}
