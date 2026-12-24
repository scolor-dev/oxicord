//! スタンプ。

use serde::{Deserialize, Serialize};

use crate::{GenericId, GuildId, Nullable, SkuId, StickerId, StickerPackId, User};

/// スタンプ。公式のスタンプ (パックに入っているもの) とサーバーのスタンプの両方。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Sticker {
    pub id: StickerId,
    /// 公式のスタンプのとき、入っているパック。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pack_id: Option<StickerPackId>,
    pub name: String,
    pub description: Option<String>,
    /// 候補に出すための語 (公式のスタンプではカンマ区切り)。
    pub tags: String,
    #[serde(rename = "type")]
    pub kind: StickerType,
    pub format_type: Option<StickerFormatType>,
    /// サーバーのスタンプが使えるか (ブーストが減って使えなくなると `false`)。省かれたら `true`。
    #[serde(default = "crate::serde_helpers::default_true")]
    pub available: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub guild_id: Option<GuildId>,
    /// サーバーのスタンプを登録したユーザー (権限があるときだけ)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub user: Option<User>,
    /// 公式のスタンプの、パックの中での並び順。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sort_value: Option<i32>,
}

int_enum! {
    /// スタンプの種類。
    pub enum StickerType: u8 {
        /// 公式のスタンプ (パックに入っている)。
        Standard = 1,
        /// サーバーのスタンプ。
        Guild = 2,
    }
}

int_enum! {
    /// スタンプの画像の形式。
    pub enum StickerFormatType: u8 {
        Png = 1,
        Apng = 2,
        Lottie = 3,
        Gif = 4,
    }
}

/// 公式のスタンプのパック。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StickerPack {
    pub id: StickerPackId,
    pub stickers: Vec<Sticker>,
    pub name: String,
    pub sku_id: SkuId,
    /// 表紙に出すスタンプ。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cover_sticker_id: Option<StickerId>,
    pub description: Option<String>,
    /// バナーの画像の ID。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub banner_asset_id: Option<GenericId>,
}

/// スタンプのパックの一覧 (`GET /sticker-packs`)。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StickerPacks {
    pub sticker_packs: Vec<StickerPack>,
}

/// サーバーのスタンプを作るときの、ファイル以外の項目 (`POST /guilds/{id}/stickers`)。
///
/// JSON ではなく `multipart/form-data` の項目として、画像のファイル (`file`) と一緒に送る。
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct CreateSticker {
    /// 名前 (2-30 文字)。
    pub name: String,
    /// 自動補完・候補に使う語 (200 文字まで)。
    pub tags: String,
    /// 説明 (空か 2-100 文字)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
}

/// サーバーのスタンプを変える (`PATCH /guilds/{id}/stickers/{sticker_id}`)。送った項目だけが変わる。
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct EditSticker {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tags: Option<String>,
    /// 説明。null で消す。
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub description: Nullable<String>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decodes_documented_example() {
        // 公式ドキュメントの Sticker の例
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
