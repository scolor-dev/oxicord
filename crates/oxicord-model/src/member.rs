//! サーバーのメンバー。

use serde::{Deserialize, Serialize};

use crate::{
    AvatarDecorationData, BearerToken, ChannelId, Collectibles, GuildId, Nullable, Permissions,
    RoleId, Timestamp, User,
};

/// サーバーのメンバー。
///
/// 送られてくる場所によって省かれる項目がある。
/// - `MESSAGE_CREATE` / `MESSAGE_UPDATE` と interaction の `resolved` では `user` がない。
/// - `GUILD_` 以外のイベントでは `pending` がない (`false` になる)。
/// - Gateway の `GUILD_MEMBER_ADD` / `GUILD_MEMBER_UPDATE` では `guild_id` が入る。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Member {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub user: Option<User>,
    /// サーバーでのニックネーム。
    pub nick: Option<String>,
    /// サーバーでのアバターの画像のハッシュ。
    pub avatar: Option<String>,
    /// サーバーでのバナーの画像のハッシュ。
    pub banner: Option<String>,
    pub roles: Vec<RoleId>,
    /// 参加した時刻。ゲストとして招待されたメンバー (`VOICE_STATE_UPDATE`) では null。
    pub joined_at: Option<Timestamp>,
    /// ブーストを始めた時刻。
    pub premium_since: Option<Timestamp>,
    /// サーバーでスピーカーミュートされているか。
    #[serde(default)]
    pub deaf: bool,
    /// サーバーでミュートされているか。
    #[serde(default)]
    pub mute: bool,
    #[serde(default)]
    pub flags: MemberFlags,
    /// メンバーシップスクリーニングをまだ通っていないか。
    #[serde(default)]
    pub pending: bool,
    /// チャンネルでの権限 (上書きを含む)。interaction で届くときと、自分のメンバー情報のときだけ。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub permissions: Option<Permissions>,
    /// タイムアウトが終わる時刻。タイムアウトされていなければ `None` (過去の時刻のこともある)。
    pub communication_disabled_until: Option<Timestamp>,
    /// サーバーでのアバターの飾り。
    pub avatar_decoration_data: Option<AvatarDecorationData>,
    /// サーバーでのコレクション。
    pub collectibles: Option<Collectibles>,
    /// サーバー (Gateway の `GUILD_MEMBER_ADD` / `GUILD_MEMBER_UPDATE` だけ。
    /// 公式ドキュメントにだけある)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub guild_id: Option<GuildId>,
}

flags! {
    /// メンバーのフラグ。
    ///
    /// ビットは公式ドキュメント (developers/resources/guild.mdx の Guild Member Flags) から。
    pub struct MemberFlags: u64 {
        /// 抜けてから入り直した。
        const DID_REJOIN = 1 << 0;
        /// オンボーディングを終えた。
        const COMPLETED_ONBOARDING = 1 << 1;
        /// サーバーの認証レベルの条件を免除されている (変更できる)。
        const BYPASSES_VERIFICATION = 1 << 2;
        /// オンボーディングを始めた。
        const STARTED_ONBOARDING = 1 << 3;
        /// ゲスト (招待されたボイスチャンネルにだけ入れる)。
        const IS_GUEST = 1 << 4;
        /// サーバーガイドの新メンバー向けの行動を始めた。
        const STARTED_HOME_ACTIONS = 1 << 5;
        /// サーバーガイドの新メンバー向けの行動を終えた。
        const COMPLETED_HOME_ACTIONS = 1 << 6;
        /// ユーザー名・表示名・ニックネームが `AutoMod` に止められている。
        const AUTOMOD_QUARANTINED_USERNAME = 1 << 7;
        /// DM の設定の案内を閉じた。
        const DM_SETTINGS_UPSELL_ACKNOWLEDGED = 1 << 9;
        /// サーバータグが `AutoMod` に止められている。
        const AUTOMOD_QUARANTINED_GUILD_TAG = 1 << 10;
    }
}

/// `OAuth2` のアクセストークンでユーザーをサーバーに入れる
/// (`PUT /guilds/{id}/members/{user_id}`)。
///
/// トークンには `guilds.join` のスコープが要る。認証は、同じアプリの bot のトークンで行う。
/// `access_token` 以外は省ける (それぞれ書いた権限が要る)。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AddGuildMember {
    /// 入れるユーザーのアクセストークン。
    pub access_token: BearerToken,
    /// ニックネーム (`MANAGE_NICKNAMES`)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub nick: Option<String>,
    /// ロール (`MANAGE_ROLES`)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub roles: Option<Vec<RoleId>>,
    /// ボイスでミュートするか (`MUTE_MEMBERS`)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mute: Option<bool>,
    /// ボイスでスピーカーを切るか (`DEAFEN_MEMBERS`)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub deaf: Option<bool>,
    /// フラグ (仕様にだけある)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub flags: Option<MemberFlags>,
}

impl AddGuildMember {
    /// アクセストークンだけを入れて作る (ほかの項目は `None`)。
    #[must_use]
    pub fn new(access_token: impl Into<BearerToken>) -> Self {
        Self {
            access_token: access_token.into(),
            nick: None,
            roles: None,
            mute: None,
            deaf: None,
            flags: None,
        }
    }
}

/// メンバーを変える (`PATCH /guilds/{id}/members/{user_id}`)。
///
/// 送った項目だけが変わる。項目ごとに書いた権限が要る。
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct EditMember {
    /// ニックネーム (`MANAGE_NICKNAMES`)。null で消す。
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub nick: Nullable<String>,
    /// ロール (`MANAGE_ROLES`)。ここに書いたものだけになる。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub roles: Option<Vec<RoleId>>,
    /// ボイスでミュートするか (`MUTE_MEMBERS`)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mute: Option<bool>,
    /// ボイスでスピーカーを切るか (`DEAFEN_MEMBERS`)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub deaf: Option<bool>,
    /// 移すボイスチャンネル (`MOVE_MEMBERS`)。null でボイスから切断する。
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub channel_id: Nullable<ChannelId>,
    /// タイムアウトが終わる時刻 (`MODERATE_MEMBERS`。28 日先まで)。null で解く。
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub communication_disabled_until: Nullable<Timestamp>,
    /// フラグ (`MANAGE_GUILD` などが要る。変えられるのは `BYPASSES_VERIFICATION` だけ)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub flags: Option<MemberFlags>,
}

/// 自分のメンバー情報を変える (`PATCH /guilds/{id}/members/@me`)。
///
/// 送った項目だけが変わる。null で消す。
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct EditCurrentMember {
    /// ニックネーム (`CHANGE_NICKNAME`)。
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub nick: Nullable<String>,
    /// サーバーでのアバター (data URI)。
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub avatar: Nullable<String>,
    /// サーバーでのバナー (data URI)。
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub banner: Nullable<String>,
    /// サーバーでの自己紹介。
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub bio: Nullable<String>,
}

/// 自分のニックネームを変える (`PATCH /guilds/{id}/members/@me/nick`。非推奨。
/// 代わりに [`EditCurrentMember`] を使う)。
///
/// 成功したときの応答も同じ形 (変えたあとのニックネーム) として読む。
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct EditCurrentUserNick {
    /// ニックネーム (`CHANGE_NICKNAME`)。null で消す。
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub nick: Nullable<String>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decodes_documented_example() {
        // 公式ドキュメントの Guild Member の例 (user は中身を足した)
        let member: Member = serde_json::from_str(
            r#"{
              "user": {"id": "1", "username": "nelly", "discriminator": "0", "avatar": null, "global_name": null},
              "nick": "NOT API SUPPORT",
              "avatar": null,
              "banner": null,
              "roles": [],
              "joined_at": "2015-04-26T06:26:56.936000+00:00",
              "deaf": false,
              "mute": false
            }"#,
        )
        .unwrap();
        assert_eq!(member.nick.as_deref(), Some("NOT API SUPPORT"));
        assert!(member.joined_at.is_some());
        assert!(member.flags.is_empty());
        assert!(!member.pending);
        assert_eq!(member.user.unwrap().username, "nelly");
    }

    #[test]
    fn decodes_member_without_user() {
        // MESSAGE_CREATE の member には user がない
        let member: Member = serde_json::from_str(
            r#"{"roles":["2"],"premium_since":null,"pending":false,"nick":null,"mute":false,
                "joined_at":"2020-01-01T00:00:00+00:00","flags":3,"deaf":false,
                "communication_disabled_until":null,"banner":null,"avatar":null}"#,
        )
        .unwrap();
        assert!(member.user.is_none());
        assert_eq!(member.roles, vec![RoleId::new(2)]);
        assert!(
            member
                .flags
                .contains(MemberFlags::DID_REJOIN | MemberFlags::COMPLETED_ONBOARDING)
        );
    }

    #[test]
    fn hides_the_access_token_of_add_guild_member() {
        let member = AddGuildMember::new("secret-access");
        assert!(!format!("{member:?}").contains("secret-"), "{member:?}");
        assert_eq!(
            serde_json::to_value(&member).unwrap(),
            serde_json::json!({"access_token": "secret-access"})
        );
    }
}
