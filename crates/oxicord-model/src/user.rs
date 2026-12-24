//! ユーザー。

use serde::{Deserialize, Serialize};

use crate::{GuildId, Locale, Nullable, SkuId, UserId};

/// Discord のユーザー。
///
/// `GET /users/@me` で届く自分の情報 (`mfa_enabled`, `locale`, `email` など) もこの型で読む。
/// それらは自分以外のユーザーでは `None`。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct User {
    pub id: UserId,
    pub username: String,
    /// 旧来のタグ (`#0001` の数字部分)。移行済みのユーザーは `"0"`。
    #[serde(default)]
    pub discriminator: String,
    /// 表示名。設定していなければ `None`。
    pub global_name: Option<String>,
    /// アバターの画像のハッシュ。
    pub avatar: Option<String>,
    /// bot かどうか。人のユーザーでは項目ごと省かれることがある。
    #[serde(default)]
    pub bot: bool,
    /// Discord 公式のシステムユーザーかどうか。
    #[serde(default)]
    pub system: bool,
    /// 二段階認証を有効にしているか (自分の情報のときだけ)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mfa_enabled: Option<bool>,
    /// バナーの画像のハッシュ。
    pub banner: Option<String>,
    /// バナーの色 (0xRRGGBB)。
    pub accent_color: Option<u32>,
    /// 選んでいる言語 (自分の情報のときだけ)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub locale: Option<Locale>,
    /// メールアドレスを確認済みか (`email` スコープのときだけ)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub verified: Option<bool>,
    /// メールアドレス (`email` スコープのときだけ)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub email: Option<String>,
    /// アカウントのフラグ。
    #[serde(default)]
    pub flags: UserFlags,
    /// Nitro の種類 (自分の情報のときだけ)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub premium_type: Option<PremiumType>,
    /// 公開されているフラグ (バッジ)。
    #[serde(default)]
    pub public_flags: UserFlags,
    /// アバターの飾り。
    pub avatar_decoration_data: Option<AvatarDecorationData>,
    /// コレクション (ネームプレートなど)。
    pub collectibles: Option<Collectibles>,
    /// プロフィールに出しているサーバー (サーバータグ)。
    pub primary_guild: Option<PrimaryGuild>,
}

impl User {
    /// 画面に出す名前。表示名がなければユーザー名。
    #[must_use]
    pub fn display_name(&self) -> &str {
        self.global_name.as_deref().unwrap_or(&self.username)
    }
}

flags! {
    /// ユーザーのフラグ。
    ///
    /// ビットは公式ドキュメント (developers/resources/user.mdx の User Flags) から。
    pub struct UserFlags: u64 {
        /// Discord の社員。
        const STAFF = 1 << 0;
        /// パートナーサーバーの所有者。
        const PARTNER = 1 << 1;
        /// `HypeSquad` Events のメンバー。
        const HYPESQUAD = 1 << 2;
        /// バグハンター (レベル 1)。
        const BUG_HUNTER_LEVEL_1 = 1 << 3;
        /// `HypeSquad` Bravery。
        const HYPESQUAD_ONLINE_HOUSE_1 = 1 << 6;
        /// `HypeSquad` Brilliance。
        const HYPESQUAD_ONLINE_HOUSE_2 = 1 << 7;
        /// `HypeSquad` Balance。
        const HYPESQUAD_ONLINE_HOUSE_3 = 1 << 8;
        /// 初期の Nitro サポーター。
        const PREMIUM_EARLY_SUPPORTER = 1 << 9;
        /// チーム (ユーザーではない)。
        const TEAM_PSEUDO_USER = 1 << 10;
        /// バグハンター (レベル 2)。
        const BUG_HUNTER_LEVEL_2 = 1 << 14;
        /// 認証済みの bot。
        const VERIFIED_BOT = 1 << 16;
        /// 初期の認証済み bot 開発者。
        const VERIFIED_DEVELOPER = 1 << 17;
        /// モデレータープログラムの修了者。
        const CERTIFIED_MODERATOR = 1 << 18;
        /// HTTP の interaction だけを使う bot (オンラインのメンバー一覧に出る)。
        const BOT_HTTP_INTERACTIONS = 1 << 19;
    }
}

int_enum! {
    /// Nitro の種類。
    pub enum PremiumType: u8 {
        None = 0,
        /// Nitro Classic。
        NitroClassic = 1,
        /// Nitro。
        Nitro = 2,
        /// Nitro Basic。
        NitroBasic = 3,
    }
}

/// アバターの飾り。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AvatarDecorationData {
    /// 飾りの画像のハッシュ。
    pub asset: String,
    /// 飾りの SKU。
    pub sku_id: Option<SkuId>,
}

/// ユーザーのコレクション。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Collectibles {
    pub nameplate: Option<Nameplate>,
}

/// ネームプレート (メンバー一覧で名前の背景に出る飾り)。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Nameplate {
    pub sku_id: Option<SkuId>,
    /// 画像のパス。
    pub asset: String,
    /// ラベル (今は使われていない)。
    pub label: String,
    /// 背景の色。
    pub palette: NameplatePalette,
}

str_enum! {
    /// ネームプレートの背景の色。
    pub enum NameplatePalette {
        Crimson = "crimson",
        Berry = "berry",
        Sky = "sky",
        Teal = "teal",
        Forest = "forest",
        BubbleGum = "bubble_gum",
        Violet = "violet",
        Cobalt = "cobalt",
        Clover = "clover",
        Lemon = "lemon",
        White = "white",
        Black = "black",
    }
}

/// プロフィールに出しているサーバー (サーバータグ)。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PrimaryGuild {
    pub identity_guild_id: Option<GuildId>,
    /// サーバータグを出しているか。サーバーがタグに対応しなくなったときなどは null。
    pub identity_enabled: Option<bool>,
    /// タグの文字 (4 文字まで)。
    pub tag: Option<String>,
    /// タグのバッジの画像のハッシュ。
    pub badge: Option<String>,
}

/// 自分 (bot) のアカウントを変える (`PATCH /users/@me`)。
///
/// 送った項目だけが変わる。
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct EditCurrentUser {
    /// ユーザー名 (2-32 文字)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub username: Option<String>,
    /// アバター (data URI。null で消す)。
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub avatar: Nullable<String>,
    /// バナー (data URI。null で消す)。
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub banner: Nullable<String>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decodes_without_global_name() {
        let user: User = serde_json::from_str(r#"{"id":"1","username":"oxicord"}"#).unwrap();
        assert_eq!(user.global_name, None);
        assert!(!user.bot);
        assert_eq!(user.display_name(), "oxicord");
    }

    #[test]
    fn decodes_null_global_name() {
        let user: User = serde_json::from_str(
            r#"{"id":"1","username":"oxicord","global_name":null,"bot":true}"#,
        )
        .unwrap();
        assert_eq!(user.global_name, None);
        assert!(user.bot);
        assert_eq!(user.display_name(), "oxicord");
    }

    #[test]
    fn decodes_global_name() {
        let user: User = serde_json::from_str(
            r#"{"id":"1","username":"oxicord","global_name":"Oxi","bot":false}"#,
        )
        .unwrap();
        assert_eq!(user.id, UserId::new(1));
        assert_eq!(user.global_name.as_deref(), Some("Oxi"));
        assert!(!user.bot);
        assert_eq!(user.display_name(), "Oxi");
    }

    #[test]
    fn decodes_documented_example() {
        // 公式ドキュメントの User の例
        let user: User = serde_json::from_str(
            r#"{
              "id": "80351110224678912",
              "username": "Nelly",
              "discriminator": "1337",
              "avatar": "8342729096ea3675442027381ff50dfe",
              "verified": true,
              "email": "nelly@discord.com",
              "flags": 64,
              "banner": "06c16474723fe537c283b8efa61a30c8",
              "accent_color": 16711680,
              "premium_type": 1,
              "public_flags": 64,
              "avatar_decoration_data": {
                "sku_id": "1144058844004233369",
                "asset": "a_fed43ab12698df65902ba06727e20c0e"
              },
              "collectibles": {
                "nameplate": {
                  "sku_id": "2247558840304243311",
                  "asset": "nameplates/nameplates/twilight/",
                  "label": "",
                  "palette": "cobalt"
                }
              },
              "primary_guild": {
                "identity_guild_id": "1234647491267808778",
                "identity_enabled": true,
                "tag": "DISC",
                "badge": "7d1734ae5a615e82bc7a4033b98fade8"
              }
            }"#,
        )
        .unwrap();
        assert_eq!(user.discriminator, "1337");
        assert_eq!(user.flags, UserFlags::HYPESQUAD_ONLINE_HOUSE_1);
        assert_eq!(user.premium_type, Some(PremiumType::NitroClassic));
        assert_eq!(user.accent_color, Some(0xFF0000));
        let nameplate = user.collectibles.unwrap().nameplate.unwrap();
        assert_eq!(nameplate.palette, NameplatePalette::Cobalt);
        assert_eq!(user.primary_guild.unwrap().tag.as_deref(), Some("DISC"));
    }
}
