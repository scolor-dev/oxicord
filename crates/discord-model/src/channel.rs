//! チャンネルとスレッド。
//!
//! Discord はサーバーのチャンネル・スレッド・DM・グループ DM を同じ「チャンネル」として扱う。
//! ここでも 1 つの型 [`Channel`] にまとめ、種類によって入る項目を `Option` にする。

use std::collections::BTreeMap;
use std::fmt;

use serde::{Deserialize, Serialize};

use crate::{
    ApplicationId, ChannelId, CreateMessage, EmojiId, ForumTagId, GenericId, GuildId, Member,
    MessageId, Nullable, Permissions, Presence, Timestamp, User, UserId,
};

/// チャンネル。サーバーのチャンネル、スレッド、DM、グループ DM のどれか。
///
/// 見る権限のないチャンネルが Gateway で届くときは、`id`, `type`, `position`, `parent_id`
/// 以外が省かれることがある (`flags` に [`ChannelFlags::CHANNEL_OBFUSCATED`] が付く)。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Channel {
    pub id: ChannelId,
    #[serde(rename = "type")]
    pub kind: ChannelType,
    /// サーバーのチャンネルのとき。Gateway のサーバーのイベントの中では省かれることがある。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub guild_id: Option<GuildId>,
    /// 並び順 (同じ値なら ID 順)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub position: Option<i32>,
    /// ロール・メンバーごとの権限の上書き。
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub permission_overwrites: Vec<PermissionOverwrite>,
    /// 名前 (1-100 文字)。DM では `None`。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// トピック。フォーラムとメディアチャンネルでは投稿の案内。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub topic: Option<String>,
    #[serde(default)]
    pub nsfw: bool,
    /// 最後のメッセージ (スレッドでは最後のメッセージ、フォーラムでは最後のスレッド)。
    /// 本当にあるとは限らない。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_message_id: Option<MessageId>,
    /// ボイスチャンネルのビットレート (bps)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bitrate: Option<u32>,
    /// ボイスチャンネルの人数の上限 (0 は無制限)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub user_limit: Option<u32>,
    /// 低速モードの秒数 (0-21600)。スレッドを作るときにも効く。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rate_limit_per_user: Option<u32>,
    /// DM の相手。
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub recipients: Vec<User>,
    /// グループ DM のアイコンの画像のハッシュ。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub icon: Option<String>,
    /// グループ DM・スレッドを作った人。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub owner_id: Option<UserId>,
    /// グループ DM を作ったアプリケーション。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub application_id: Option<ApplicationId>,
    /// グループ DM をアプリケーションが管理しているか。
    #[serde(default)]
    pub managed: bool,
    /// 親。サーバーのチャンネルではカテゴリー、スレッドでは作られたチャンネル。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub parent_id: Option<ChannelId>,
    /// 最後にピン留めした時刻。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_pin_timestamp: Option<Timestamp>,
    /// ボイスのリージョン。`None` は自動。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rtc_region: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub video_quality_mode: Option<VideoQualityMode>,
    /// スレッドのメッセージ数 (最初のメッセージと消したメッセージは数えない)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message_count: Option<u32>,
    /// スレッドのメンバー数のおおよそ (50 で頭打ち)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub member_count: Option<u32>,
    /// スレッドだけが持つ情報。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub thread_metadata: Option<ThreadMetadata>,
    /// 自分がスレッドに参加していれば、その情報 (一部のエンドポイントだけ)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub member: Option<ThreadMember>,
    /// 作られるスレッドが自動でアーカイブされるまでの既定の時間。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub default_auto_archive_duration: Option<AutoArchiveDuration>,
    /// 呼び出した人のこのチャンネルでの権限 (interaction の `resolved` など)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub permissions: Option<Permissions>,
    /// アプリケーションのこのチャンネルでの権限。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub app_permissions: Option<Permissions>,
    #[serde(default)]
    pub flags: ChannelFlags,
    /// スレッドでこれまでに送られたメッセージの数 (消しても減らない)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub total_message_sent: Option<u32>,
    /// フォーラム・メディアチャンネルで使えるタグ。
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub available_tags: Vec<ForumTag>,
    /// スレッドに付いているタグ。
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub applied_tags: Vec<ForumTagId>,
    /// フォーラム・メディアチャンネルの投稿に出す既定のリアクション。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub default_reaction_emoji: Option<DefaultReaction>,
    /// 作られるスレッドの低速モードの既定の秒数。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub default_thread_rate_limit_per_user: Option<u32>,
    /// フォーラム・メディアチャンネルの投稿の既定の並び順。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub default_sort_order: Option<ForumSortOrder>,
    /// フォーラムの投稿の既定の表示。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub default_forum_layout: Option<ForumLayout>,
    /// タグで絞り込むときの既定の条件。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub default_tag_setting: Option<ThreadSearchTagSetting>,
    /// 作られたばかりのスレッドか (`THREAD_CREATE` のときだけ)。
    #[serde(default, skip_serializing_if = "crate::serde_helpers::is_false")]
    pub newly_created: bool,
}

int_enum! {
    /// チャンネルの種類。
    ///
    /// 値は公式の仕様と公式ドキュメント (developers/resources/channel.mdx の Channel Types) から
    /// (`GUILD_MEDIA` はドキュメントだけにある)。
    pub enum ChannelType: u8 {
        /// サーバーのテキストチャンネル。
        GuildText = 0,
        /// DM。
        Dm = 1,
        /// サーバーのボイスチャンネル。
        GuildVoice = 2,
        /// グループ DM。
        GroupDm = 3,
        /// カテゴリー。
        GuildCategory = 4,
        /// アナウンスチャンネル。
        GuildAnnouncement = 5,
        /// アナウンスチャンネルのスレッド。
        AnnouncementThread = 10,
        /// 公開スレッド (テキスト・フォーラム・メディアチャンネル)。
        PublicThread = 11,
        /// プライベートスレッド (招待された人とモデレーターだけが見える)。
        PrivateThread = 12,
        /// ステージチャンネル。
        GuildStageVoice = 13,
        /// ハブのサーバー一覧のチャンネル。
        GuildDirectory = 14,
        /// フォーラムチャンネル (スレッドだけを持つ)。
        GuildForum = 15,
        /// メディアチャンネル (スレッドだけを持つ。フォーラムに似ている)。
        GuildMedia = 16,
    }
}

impl ChannelType {
    /// スレッドか。
    #[must_use]
    pub const fn is_thread(self) -> bool {
        matches!(
            self,
            Self::AnnouncementThread | Self::PublicThread | Self::PrivateThread
        )
    }
}

flags! {
    /// チャンネルのフラグ。
    ///
    /// ビットは公式ドキュメント (developers/resources/channel.mdx の Channel Flags) から。
    pub struct ChannelFlags: u64 {
        /// フォーラム・メディアチャンネルの一番上にピン留めされたスレッド。
        const PINNED = 1 << 1;
        /// フォーラム・メディアチャンネルでスレッドを作るときにタグが要る。
        const REQUIRE_TAG = 1 << 4;
        /// メディアチャンネルで、埋め込みのダウンロードの選択肢を隠す。
        const HIDE_MEDIA_DOWNLOAD_OPTIONS = 1 << 15;
        /// 見る権限がないため、中身が伏せられている。
        const CHANNEL_OBFUSCATED = 1 << 17;
        /// ネタバレのチャンネル (見るには同意が要る)。
        const IS_SPOILER_CHANNEL = 1 << 21;
    }
}

int_enum! {
    /// ボイスチャンネルのカメラの画質。
    pub enum VideoQualityMode: u8 {
        /// Discord が選ぶ。
        Auto = 1,
        /// 720p。
        Full = 2,
    }
}

int_enum! {
    /// フォーラム・メディアチャンネルの投稿の並び順。
    pub enum ForumSortOrder: u8 {
        /// 最近の動きの順。
        LatestActivity = 0,
        /// 作られた順 (新しいものから)。
        CreationDate = 1,
    }
}

int_enum! {
    /// フォーラムの投稿の表示。
    pub enum ForumLayout: u8 {
        /// 決めていない。
        NotSet = 0,
        /// 一覧。
        ListView = 1,
        /// タイル。
        GalleryView = 2,
    }
}

str_enum! {
    /// タグでスレッドを絞り込むときの条件。
    pub enum ThreadSearchTagSetting {
        /// すべてのタグが付いている。
        MatchAll = "match_all",
        /// どれかのタグが付いている。
        MatchSome = "match_some",
    }
}

int_enum! {
    /// スレッドが自動でアーカイブされるまでの時間 (分)。
    pub enum AutoArchiveDuration: u16 {
        OneHour = 60,
        OneDay = 1440,
        ThreeDays = 4320,
        OneWeek = 10080,
    }
}

/// 権限の上書き。
///
/// 送るときは `allow` / `deny` を省くと `"0"` になる。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PermissionOverwrite {
    /// ロールかユーザーの ID (`type` で決まる)。
    pub id: GenericId,
    #[serde(rename = "type")]
    pub kind: PermissionOverwriteType,
    #[serde(default)]
    pub allow: Permissions,
    #[serde(default)]
    pub deny: Permissions,
}

int_enum! {
    /// 権限の上書きの対象の種類。
    pub enum PermissionOverwriteType: u8 {
        Role = 0,
        Member = 1,
    }
}

/// スレッドだけが持つ情報。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ThreadMetadata {
    pub archived: bool,
    /// 動きがないとき、この時間でアーカイブされる。
    pub auto_archive_duration: AutoArchiveDuration,
    /// アーカイブの状態が最後に変わった時刻。
    pub archive_timestamp: Option<Timestamp>,
    /// ロックされているか (`MANAGE_THREADS` がないとアーカイブを解けない)。
    pub locked: bool,
    /// モデレーター以外がほかの人を招待できるか (プライベートスレッドだけ)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub invitable: Option<bool>,
    /// 作られた時刻 (2022-01-09 より後に作られたスレッドだけ)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub create_timestamp: Option<Timestamp>,
}

/// スレッドに参加している人。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ThreadMember {
    /// スレッド。`GUILD_CREATE` の中では省かれる。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<ChannelId>,
    /// `GUILD_CREATE` の中では省かれる。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub user_id: Option<UserId>,
    /// 最後に参加した時刻。
    pub join_timestamp: Timestamp,
    /// 通知などの設定 (中身のビットは公開されていない)。
    #[serde(default)]
    pub flags: u64,
    /// メンバーの情報 (`with_member=true` で一覧を取ったときと、Gateway の
    /// `THREAD_MEMBERS_UPDATE` の `added_members`)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub member: Option<Member>,
    /// プレゼンス (Gateway の `THREAD_MEMBERS_UPDATE` の `added_members` だけ。null のこともある)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub presence: Option<Box<Presence>>,
    /// サーバー (Gateway の `THREAD_MEMBER_UPDATE` だけ)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub guild_id: Option<GuildId>,
}

/// フォーラム・メディアチャンネルの投稿に出す既定のリアクション。
/// `emoji_id` と `emoji_name` のどちらか一方が入る。
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct DefaultReaction {
    /// サーバーのカスタム絵文字。
    pub emoji_id: Option<EmojiId>,
    /// Unicode の絵文字。
    pub emoji_name: Option<String>,
}

/// フォーラム・メディアチャンネルのタグ。
///
/// 受け取るときは `id` が必ずある。チャンネルを作る・変えるときに送るものでは、
/// 新しいタグは `id` を省き、既にあるタグは `id` を入れる。
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct ForumTag {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<ForumTagId>,
    /// 名前 (0-20 文字)。
    pub name: String,
    /// `MANAGE_THREADS` を持つ人だけが付け外しできるか。
    #[serde(default)]
    pub moderated: bool,
    /// サーバーのカスタム絵文字 (`emoji_name` とどちらか一方まで)。
    pub emoji_id: Option<EmojiId>,
    /// Unicode の絵文字。
    pub emoji_name: Option<String>,
}

/// サーバーにチャンネルを作る (`POST /guilds/{id}/channels`)。
///
/// 入れなかった項目は既定の値になる。
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct CreateGuildChannel {
    /// 名前 (1-100 文字)。
    pub name: String,
    #[serde(rename = "type", skip_serializing_if = "Option::is_none")]
    pub kind: Option<ChannelType>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub topic: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bitrate: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub user_limit: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rate_limit_per_user: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub position: Option<i32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub permission_overwrites: Option<Vec<PermissionOverwrite>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub parent_id: Option<ChannelId>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub nsfw: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rtc_region: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub video_quality_mode: Option<VideoQualityMode>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub default_auto_archive_duration: Option<AutoArchiveDuration>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub default_reaction_emoji: Option<DefaultReaction>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub available_tags: Option<Vec<ForumTag>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub default_sort_order: Option<ForumSortOrder>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub default_forum_layout: Option<ForumLayout>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub default_thread_rate_limit_per_user: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub default_tag_setting: Option<ThreadSearchTagSetting>,
    /// 公式ドキュメントにだけある項目。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub flags: Option<ChannelFlags>,
}

/// チャンネルを変える (`PATCH /channels/{id}`)。
///
/// サーバーのチャンネル・スレッド・グループ DM のどれにも使う (種類によって使える項目が違う)。
/// 入れなかった項目はそのまま。[`Nullable`] の項目は null を送ると消える (既定に戻る)。
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct UpdateChannel {
    /// 名前 (1-100 文字)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// グループ DM のアイコン (data URI)。
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub icon: Nullable<String>,
    /// 種類 (テキストとアナウンスの間だけ変えられる)。
    #[serde(rename = "type", skip_serializing_if = "Option::is_none")]
    pub kind: Option<ChannelType>,
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub position: Nullable<i32>,
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub topic: Nullable<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub nsfw: Option<bool>,
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub rate_limit_per_user: Nullable<u32>,
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub bitrate: Nullable<u32>,
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub user_limit: Nullable<u32>,
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub permission_overwrites: Nullable<Vec<PermissionOverwrite>>,
    /// カテゴリー。null でカテゴリーから出す。
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub parent_id: Nullable<ChannelId>,
    /// ボイスのリージョン。null で自動。
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub rtc_region: Nullable<String>,
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub video_quality_mode: Nullable<VideoQualityMode>,
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub default_auto_archive_duration: Nullable<AutoArchiveDuration>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub flags: Option<ChannelFlags>,
    /// フォーラム・メディアチャンネルのタグ (全部を送り直す)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub available_tags: Option<Vec<ForumTag>>,
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub default_reaction_emoji: Nullable<DefaultReaction>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub default_thread_rate_limit_per_user: Option<u32>,
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub default_sort_order: Nullable<ForumSortOrder>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub default_forum_layout: Option<ForumLayout>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub default_tag_setting: Option<ThreadSearchTagSetting>,
    /// スレッドをアーカイブするか。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub archived: Option<bool>,
    /// スレッドが自動でアーカイブされるまでの時間。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub auto_archive_duration: Option<AutoArchiveDuration>,
    /// スレッドをロックするか。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub locked: Option<bool>,
    /// プライベートスレッドに、モデレーター以外がほかの人を招待できるか。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub invitable: Option<bool>,
    /// スレッドに付けるタグ (5 個まで)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub applied_tags: Option<Vec<ForumTagId>>,
}

/// スレッドを作る (`POST /channels/{id}/messages/{id}/threads` と `POST /channels/{id}/threads`)。
///
/// メッセージから作るときは `type` と `invitable` を使わない。
/// フォーラム・メディアチャンネルでは `message` (最初のメッセージ) が要り、`applied_tags` も使える。
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct CreateThread {
    /// 名前 (1-100 文字)。
    pub name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub auto_archive_duration: Option<AutoArchiveDuration>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rate_limit_per_user: Option<u32>,
    /// スレッドの種類 (省くとプライベートスレッド)。
    #[serde(rename = "type", skip_serializing_if = "Option::is_none")]
    pub kind: Option<ChannelType>,
    /// プライベートスレッドに、モデレーター以外がほかの人を招待できるか。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub invitable: Option<bool>,
    /// フォーラム・メディアチャンネルのスレッドに付けるタグ (5 個まで)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub applied_tags: Option<Vec<ForumTagId>>,
    /// フォーラム・メディアチャンネルのスレッドの最初のメッセージ。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message: Option<CreateMessage>,
}

/// DM・グループ DM を開く (`POST /users/@me/channels`)。
///
/// DM なら `recipient_id`、グループ DM なら `access_tokens` と `nicks` を入れる。
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct CreatePrivateChannel {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub recipient_id: Option<UserId>,
    /// グループ DM に入れる人の `OAuth2` のアクセストークン (`gdm.join` スコープ)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub access_tokens: Option<Vec<String>>,
    /// グループ DM での各ユーザーのニックネーム。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub nicks: Option<BTreeMap<UserId, String>>,
}

/// 権限の上書きを作る・変える (`PUT /channels/{id}/permissions/{overwrite_id}`)。
///
/// 対象 (ロールかユーザー) の ID はパスに入れる。`allow` / `deny` を省くと 0 になる。
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct EditChannelPermissions {
    #[serde(rename = "type", skip_serializing_if = "Option::is_none")]
    pub kind: Option<PermissionOverwriteType>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub allow: Option<Permissions>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub deny: Option<Permissions>,
}

/// サーバーのチャンネルの並び順を変える (`PATCH /guilds/{id}/channels` の配列の要素)。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChannelPosition {
    pub id: ChannelId,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub position: Option<i32>,
    /// 親のカテゴリ。null でカテゴリの外に出す。
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub parent_id: Nullable<ChannelId>,
    /// カテゴリを移すとき、カテゴリの権限に合わせるか。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lock_permissions: Option<bool>,
}

/// グループ DM にユーザーを入れる (`PUT /channels/{id}/recipients/{user_id}`)。
#[derive(Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct AddGroupDmRecipient {
    /// 入れるユーザーの `OAuth2` のアクセストークン (`gdm.join` スコープ)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub access_token: Option<String>,
    /// グループ DM でのニックネーム。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub nick: Option<String>,
}

// アクセストークンを出さない
impl fmt::Debug for AddGroupDmRecipient {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("AddGroupDmRecipient")
            .field(
                "access_token",
                &self.access_token.as_ref().map(|_| "<redacted>"),
            )
            .field("nick", &self.nick)
            .finish()
    }
}

/// ボイスチャンネルの状態の文を変える (`PUT /channels/{id}/voice-status`)。
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct EditVoiceChannelStatus {
    /// 状態の文 (500 文字まで)。`None` (null) で消す。
    pub status: Option<String>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decodes_guild_text_channel() {
        // 公式ドキュメントの Guild Text Channel の例
        let channel: Channel = serde_json::from_str(
            r#"{
              "id": "41771983423143937",
              "guild_id": "41771983423143937",
              "name": "general",
              "type": 0,
              "position": 6,
              "permission_overwrites": [],
              "rate_limit_per_user": 2,
              "nsfw": true,
              "topic": "24/7 chat about how to gank Mike #2",
              "last_message_id": "155117677105512449",
              "parent_id": "399942396007890945",
              "default_auto_archive_duration": 60
            }"#,
        )
        .unwrap();
        assert_eq!(channel.kind, ChannelType::GuildText);
        assert_eq!(channel.name.as_deref(), Some("general"));
        assert_eq!(channel.rate_limit_per_user, Some(2));
        assert!(channel.nsfw);
        assert_eq!(
            channel.default_auto_archive_duration,
            Some(AutoArchiveDuration::OneHour)
        );
    }

    #[test]
    fn decodes_dm_channel() {
        // 公式ドキュメントの DM Channel の例
        let channel: Channel = serde_json::from_str(
            r#"{
              "last_message_id": "3343820033257021450",
              "type": 1,
              "id": "319674150115610528",
              "recipients": [
                {"username": "test", "discriminator": "9999", "id": "82198898841029460",
                 "avatar": "33ecab261d4681afa4d85a04691c4a01"}
              ]
            }"#,
        )
        .unwrap();
        assert_eq!(channel.kind, ChannelType::Dm);
        assert_eq!(channel.recipients[0].username, "test");
        assert_eq!(channel.guild_id, None);
    }

    #[test]
    fn decodes_thread_channel() {
        // 公式ドキュメントの Thread Channel の例
        let channel: Channel = serde_json::from_str(
            r#"{
              "id": "41771983423143937",
              "guild_id": "41771983423143937",
              "parent_id": "41771983423143937",
              "owner_id": "41771983423143937",
              "name": "don't buy dota-2",
              "type": 11,
              "last_message_id": "155117677105512449",
              "message_count": 1,
              "member_count": 5,
              "rate_limit_per_user": 2,
              "thread_metadata": {
                "archived": false,
                "auto_archive_duration": 1440,
                "archive_timestamp": "2021-04-12T23:40:39.855793+00:00",
                "locked": false
              },
              "total_message_sent": 1
            }"#,
        )
        .unwrap();
        assert!(channel.kind.is_thread());
        let meta = channel.thread_metadata.unwrap();
        assert_eq!(meta.auto_archive_duration, AutoArchiveDuration::OneDay);
        assert!(meta.archive_timestamp.is_some());
        assert_eq!(channel.total_message_sent, Some(1));
    }

    #[test]
    fn tells_clear_from_untouched_in_update_channel() {
        let update = UpdateChannel {
            name: Some("雑談".into()),
            parent_id: Nullable::Null,
            ..UpdateChannel::default()
        };
        assert_eq!(
            serde_json::to_string(&update).unwrap(),
            r#"{"name":"雑談","parent_id":null}"#
        );
    }

    #[test]
    fn decodes_overwrite_bits_from_string_and_number() {
        let o: PermissionOverwrite =
            serde_json::from_str(r#"{"id":"1","type":0,"allow":"1024","deny":0}"#).unwrap();
        assert!(o.allow.contains(Permissions::VIEW_CHANNEL));
        assert!(o.deny.is_empty());
        assert_eq!(
            serde_json::to_string(&o).unwrap(),
            r#"{"id":"1","type":0,"allow":"1024","deny":"0"}"#
        );
    }
}
