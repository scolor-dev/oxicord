//! スタンプとスタンプのパック。

use discord_model::{
    CreateSticker, EditSticker, GuildId, Sticker, StickerId, StickerPack, StickerPackId,
    StickerPacks,
};

use crate::route::route;
use crate::{Body, File, Form, Request, Route};

/// `GET /guilds/{guild_id}/stickers`: サーバーのスタンプ。
#[derive(Debug, Clone, Copy)]
pub struct ListGuildStickers {
    pub guild_id: GuildId,
}

impl ListGuildStickers {
    #[must_use]
    pub fn new(guild_id: GuildId) -> Self {
        Self { guild_id }
    }
}

impl Request for ListGuildStickers {
    type Response = Vec<Sticker>;

    fn route(&self) -> Route {
        route!(GET "/guilds/{guild_id}/stickers", guild_id = self.guild_id)
    }
}

/// `POST /guilds/{guild_id}/stickers`: スタンプを作る (`CREATE_GUILD_EXPRESSIONS`)。
///
/// 画像 (PNG / APNG / GIF / Lottie の JSON。512 KiB まで) を `file` で送る。
#[derive(Debug, Clone)]
pub struct CreateGuildSticker {
    pub guild_id: GuildId,
    pub body: CreateSticker,
    pub file: File,
    pub reason: Option<String>,
}

impl CreateGuildSticker {
    #[must_use]
    pub fn new(guild_id: GuildId, body: CreateSticker, file: File) -> Self {
        Self {
            guild_id,
            body,
            file,
            reason: None,
        }
    }
}

audit_log_reason!(CreateGuildSticker);

impl Request for CreateGuildSticker {
    type Response = Sticker;

    fn route(&self) -> Route {
        route!(POST "/guilds/{guild_id}/stickers", guild_id = self.guild_id)
    }

    fn body(&self) -> Result<Body, serde_json::Error> {
        let form = Form::new().fields(&self.body)?.file("file", &self.file);
        Ok(Body::Multipart(form))
    }

    fn audit_log_reason(&self) -> Option<&str> {
        self.reason.as_deref()
    }
}

/// `GET /guilds/{guild_id}/stickers/{sticker_id}`: サーバーのスタンプの情報。
#[derive(Debug, Clone, Copy)]
pub struct GetGuildSticker {
    pub guild_id: GuildId,
    pub sticker_id: StickerId,
}

impl GetGuildSticker {
    #[must_use]
    pub fn new(guild_id: GuildId, sticker_id: StickerId) -> Self {
        Self {
            guild_id,
            sticker_id,
        }
    }
}

impl Request for GetGuildSticker {
    type Response = Sticker;

    fn route(&self) -> Route {
        route!(
            GET "/guilds/{guild_id}/stickers/{sticker_id}",
            guild_id = self.guild_id,
            sticker_id = self.sticker_id,
        )
    }
}

/// `PATCH /guilds/{guild_id}/stickers/{sticker_id}`: スタンプの名前・説明・タグを変える。
#[derive(Debug, Clone)]
pub struct UpdateGuildSticker {
    pub guild_id: GuildId,
    pub sticker_id: StickerId,
    pub body: EditSticker,
    pub reason: Option<String>,
}

impl UpdateGuildSticker {
    #[must_use]
    pub fn new(guild_id: GuildId, sticker_id: StickerId, body: EditSticker) -> Self {
        Self {
            guild_id,
            sticker_id,
            body,
            reason: None,
        }
    }
}

audit_log_reason!(UpdateGuildSticker);

impl Request for UpdateGuildSticker {
    type Response = Sticker;

    fn route(&self) -> Route {
        route!(
            PATCH "/guilds/{guild_id}/stickers/{sticker_id}",
            guild_id = self.guild_id,
            sticker_id = self.sticker_id,
        )
    }

    fn body(&self) -> Result<Body, serde_json::Error> {
        Body::json(&self.body)
    }

    fn audit_log_reason(&self) -> Option<&str> {
        self.reason.as_deref()
    }
}

/// `DELETE /guilds/{guild_id}/stickers/{sticker_id}`: スタンプを消す。
#[derive(Debug, Clone)]
pub struct DeleteGuildSticker {
    pub guild_id: GuildId,
    pub sticker_id: StickerId,
    pub reason: Option<String>,
}

impl DeleteGuildSticker {
    #[must_use]
    pub fn new(guild_id: GuildId, sticker_id: StickerId) -> Self {
        Self {
            guild_id,
            sticker_id,
            reason: None,
        }
    }
}

audit_log_reason!(DeleteGuildSticker);

impl Request for DeleteGuildSticker {
    type Response = ();

    fn route(&self) -> Route {
        route!(
            DELETE "/guilds/{guild_id}/stickers/{sticker_id}",
            guild_id = self.guild_id,
            sticker_id = self.sticker_id,
        )
    }

    fn audit_log_reason(&self) -> Option<&str> {
        self.reason.as_deref()
    }
}

/// `GET /stickers/{sticker_id}`: スタンプ (標準のものも) の情報。
#[derive(Debug, Clone, Copy)]
pub struct GetSticker {
    pub sticker_id: StickerId,
}

impl GetSticker {
    #[must_use]
    pub fn new(sticker_id: StickerId) -> Self {
        Self { sticker_id }
    }
}

impl Request for GetSticker {
    type Response = Sticker;

    fn route(&self) -> Route {
        route!(GET "/stickers/{sticker_id}", sticker_id = self.sticker_id)
    }
}

/// `GET /sticker-packs`: 標準のスタンプのパックの一覧。
#[derive(Debug, Clone, Copy)]
pub struct ListStickerPacks;

impl Request for ListStickerPacks {
    type Response = StickerPacks;

    fn route(&self) -> Route {
        route!(GET "/sticker-packs")
    }
}

/// `GET /sticker-packs/{pack_id}`: 標準のスタンプのパック。
#[derive(Debug, Clone, Copy)]
pub struct GetStickerPack {
    pub pack_id: StickerPackId,
}

impl GetStickerPack {
    #[must_use]
    pub fn new(pack_id: StickerPackId) -> Self {
        Self { pack_id }
    }
}

impl Request for GetStickerPack {
    type Response = StickerPack;

    fn route(&self) -> Route {
        route!(GET "/sticker-packs/{pack_id}", pack_id = self.pack_id)
    }
}
