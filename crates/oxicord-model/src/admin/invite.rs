//! 招待 (developers/resources/invite.mdx) とバニティ URL。

use serde::{Deserialize, Serialize};

use crate::{
    Application, ApplicationId, ChannelId, ChannelType, GuildFeature, GuildId, Member, MessageId,
    NsfwLevel, Permissions, RoleColors, RoleId, ScheduledEvent, Timestamp, User, UserId,
    VerificationLevel, WelcomeScreen,
};

/// 招待。
///
/// `GET /invites/{code}`、`GET /channels/{id}/invites`、`GET /guilds/{id}/invites`、
/// `POST /channels/{id}/invites` で届く。仕様はサーバー・グループ DM・フレンドの招待で
/// 型を分けているが、1 つの型にまとめた。種類によって入らない項目は `None` になる。
/// 招待の作り手の情報 (`uses`, `max_uses`, `max_age`, `temporary`, `created_at`) は、
/// `MANAGE_GUILD` があるときなどに入る。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Invite {
    #[serde(rename = "type")]
    pub kind: InviteType,
    /// 招待のコード。
    pub code: String,
    /// 招待先のサーバー (一部の項目だけ。サーバーの招待のとき)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub guild: Option<InviteGuild>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub guild_id: Option<GuildId>,
    /// 招待先のチャンネル (一部の項目だけ)。
    pub channel: Option<InviteChannel>,
    /// 作った人。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub inviter: Option<User>,
    /// ボイスチャンネルの招待の、開くものの種類。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub target_type: Option<InviteTargetType>,
    /// 配信を見せる人 (`STREAM` のとき)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub target_user: Option<User>,
    /// 開くアプリ (`EMBEDDED_APPLICATION` のとき。一部の項目だけ)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub target_application: Option<Application>,
    /// 開くチャンネル (仕様にだけある)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub target_channel_id: Option<ChannelId>,
    /// 開くメッセージ (仕様にだけある)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub target_message_id: Option<MessageId>,
    /// オンラインの人数のおおよそ (`with_counts=true` のとき)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub approximate_presence_count: Option<u32>,
    /// メンバーの人数のおおよそ (`with_counts=true` のとき。グループ DM では人数)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub approximate_member_count: Option<u32>,
    /// 切れる時刻 (切れないなら null)。
    pub expires_at: Option<Timestamp>,
    /// イベント (`guild_scheduled_event_id` を付けて取ったとき)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub guild_scheduled_event: Option<ScheduledEvent>,
    /// サーバーの招待のフラグ。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub flags: Option<InviteFlags>,
    /// 招待を受けた人に付くロール (一部の項目だけ)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub roles: Option<Vec<InviteRole>>,
    /// 使われた回数。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub uses: Option<u32>,
    /// 使える回数 (0 なら無制限)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_uses: Option<u32>,
    /// 使える秒数 (0 なら無期限)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_age: Option<u32>,
    /// 一時的なメンバーとして入れるか (ロールを付けないと、切断したときに追い出す)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub temporary: Option<bool>,
    /// 作った時刻。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_at: Option<Timestamp>,
    /// 招待した人が連絡先にいるか (仕様にだけある)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_contact: Option<bool>,
    /// 招待した人のフレンドの数 (フレンドの招待。仕様にだけある)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub friends_count: Option<u32>,
    /// 参加した人がニックネームを変えられるか (仕様にだけある)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_nickname_changeable: Option<bool>,
    /// ステージの様子 (非推奨。公式ドキュメントにだけある)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stage_instance: Option<InviteStageInstance>,
}

/// 招待先のサーバー (一部の項目だけ)。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct InviteGuild {
    pub id: GuildId,
    pub name: String,
    /// 招待の背景の画像のハッシュ。
    pub splash: Option<String>,
    /// バナーの画像のハッシュ。
    pub banner: Option<String>,
    pub description: Option<String>,
    /// アイコンの画像のハッシュ。
    pub icon: Option<String>,
    #[serde(default)]
    pub features: Vec<GuildFeature>,
    pub verification_level: Option<VerificationLevel>,
    /// バニティ URL のコード。
    pub vanity_url_code: Option<String>,
    pub nsfw_level: Option<NsfwLevel>,
    pub nsfw: Option<bool>,
    /// ブーストの数。
    #[serde(default)]
    pub premium_subscription_count: u32,
    /// ようこそ画面 (コミュニティサーバーのとき。公式ドキュメントにだけある)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub welcome_screen: Option<WelcomeScreen>,
}

/// 招待先のチャンネル (一部の項目だけ)。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct InviteChannel {
    pub id: ChannelId,
    #[serde(rename = "type")]
    pub kind: ChannelType,
    pub name: Option<String>,
    /// アイコンの画像のハッシュ (グループ DM のとき)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub icon: Option<String>,
    /// 年齢制限があるか。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub nsfw: Option<bool>,
    /// 参加している人 (グループ DM のとき)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub recipients: Option<Vec<InviteChannelRecipient>>,
}

/// 招待先のグループ DM に参加している人 (一部の項目だけ)。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct InviteChannelRecipient {
    pub id: UserId,
    pub username: String,
    /// アバターの画像のハッシュ。
    pub avatar: Option<String>,
}

/// 招待を受けた人に付くロール (一部の項目だけ)。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct InviteRole {
    pub id: RoleId,
    pub name: String,
    pub position: i32,
    /// 色 (非推奨。`colors` を使う)。
    #[serde(default)]
    pub color: u32,
    #[serde(default)]
    pub colors: RoleColors,
    /// アイコンの画像のハッシュ。
    pub icon: Option<String>,
    /// 絵文字のアイコン。
    pub unicode_emoji: Option<String>,
    /// 権限 (仕様にだけある)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub permissions: Option<Permissions>,
}

/// 招待先のステージの様子 (非推奨。公式ドキュメントにだけある)。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct InviteStageInstance {
    /// 話している人 (一部の項目だけ)。
    #[serde(default)]
    pub members: Vec<Member>,
    /// 参加している人数。
    pub participant_count: u32,
    /// 話している人数。
    pub speaker_count: u32,
    /// 話題 (1-120 文字)。
    pub topic: String,
}

int_enum! {
    /// 招待の種類。
    pub enum InviteType: u8 {
        /// サーバー。
        Guild = 0,
        /// グループ DM。
        GroupDm = 1,
        /// フレンド。
        Friend = 2,
    }
}

int_enum! {
    /// ボイスチャンネルの招待で開くものの種類。
    pub enum InviteTargetType: u8 {
        /// 配信。
        Stream = 1,
        /// 埋め込みのアプリ (アクティビティ)。
        EmbeddedApplication = 2,
        /// ロールのサブスクリプションの購入 (仕様にだけある)。
        RoleSubscriptionsPurchase = 3,
    }
}

flags! {
    /// サーバーの招待のフラグ (公式ドキュメントの Guild Invite Flags)。
    pub struct InviteFlags: u64 {
        /// ボイスチャンネルへのゲストの招待。
        const IS_GUEST_INVITE = 1 << 0;
    }
}

/// 招待を作る (`POST /channels/{id}/invites`)。
///
/// 仕様はサーバーのチャンネルとグループ DM で型を分けているが、グループ DM で使えるのは
/// `max_age` だけなので 1 つの型にまとめた。入れなかった項目は既定の値になる。
/// `target_users_file` (招待を受けられる人の CSV) は `multipart/form-data` のファイルで送る。
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct CreateInvite {
    /// 使える秒数 (0 なら無期限。サーバーは 0-5184000、グループ DM は 1-2592000。省くと 86400)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_age: Option<u32>,
    /// 使える回数 (0-100。0 なら無制限。省くと 0)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_uses: Option<u32>,
    /// 一時的なメンバーとして入れるか (省くと `false`)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub temporary: Option<bool>,
    /// 似た招待を使い回さず、必ず新しく作るか (省くと `false`)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub unique: Option<bool>,
    /// ボイスチャンネルの招待で開くものの種類。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub target_type: Option<InviteTargetType>,
    /// 配信を見せる人 (`STREAM` のとき)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub target_user_id: Option<UserId>,
    /// 開くアプリ (`EMBEDDED_APPLICATION` のとき。`EMBEDDED` のフラグが要る)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub target_application_id: Option<ApplicationId>,
    /// 招待を受けた人に付けるロール (250 個まで。仕様ではカンマ区切りの文字列も取る)。
    #[serde(
        default,
        with = "crate::serde_helpers::id_list",
        skip_serializing_if = "Option::is_none"
    )]
    pub role_ids: Option<Vec<RoleId>>,
    /// 招待を受けられる人 (1000 人まで。仕様ではカンマ区切りの文字列も取る)。
    #[serde(
        default,
        with = "crate::serde_helpers::id_list",
        skip_serializing_if = "Option::is_none"
    )]
    pub target_user_ids: Option<Vec<UserId>>,
}

/// 招待を受けられる人を足す・外す
/// (`POST /invites/{code}/target-users/bulk-add`, `.../bulk-delete`。仕様に名前のない型)。
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct InviteTargetUsers {
    /// 足す・外す人 (1-1000 人)。
    pub user_ids: Vec<UserId>,
}

/// 招待を受けられる人の CSV を読み込む処理の状態
/// (`GET /invites/{code}/target-users/job-status`)。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TargetUsersJobStatus {
    pub status: TargetUsersJobStatusType,
    /// 読み込む人数。
    pub total_users: u32,
    /// 読み込んだ人数。
    pub processed_users: u32,
    pub created_at: Option<Timestamp>,
    pub completed_at: Option<Timestamp>,
    /// 失敗したときの理由。
    pub error_message: Option<String>,
}

int_enum! {
    /// 招待を受けられる人を読み込む処理の状態。
    pub enum TargetUsersJobStatusType: u8 {
        /// 既定の値 (仕様の `UNSPECIFIED`)。
        Unspecified = 0,
        /// 処理中。
        Processing = 1,
        /// 終わった。
        Completed = 2,
        /// 失敗した (`error_message` に理由)。
        Failed = 3,
    }
}

/// サーバーのバニティ URL (`GET /guilds/{id}/vanity-url`)。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct VanityUrl {
    /// コード (設定していなければ null)。
    pub code: Option<String>,
    /// 使われた回数。
    #[serde(default)]
    pub uses: u32,
    /// エラー (仕様にだけある)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<VanityUrlError>,
}

/// バニティ URL のエラー (仕様にだけある)。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct VanityUrlError {
    pub message: String,
    pub code: i32,
}
