//! Dispatch (op 0) の中身のうち、REST の型にないもの。
//!
//! 中身が REST の型そのもの (`CHANNEL_CREATE` の [`Channel`] など) のイベントは、
//! その型を使う。どのイベントがどの型かは [`DispatchEvent`](crate::DispatchEvent) を見る。

use std::fmt;

use serde::de::{self, Deserializer};
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::{
    Application, ApplicationId, Channel, ChannelId, Emoji, Guild, GuildId, IntegrationId,
    InviteTargetType, Member, MessageId, Nullable, PartialEmoji, Presence, ReactionType, Role,
    RoleId, ScheduledEventId, SoundboardSound, SoundboardSoundId, Sticker, ThreadMember, Timestamp,
    User, UserId,
};

/// 中身がまだ届いていない (または障害で使えない) サーバー。
///
/// `READY` の `guilds`、`GUILD_DELETE`、障害中の `GUILD_CREATE` で届く。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct UnavailableGuild {
    pub id: GuildId,
    /// 障害で使えないか。`GUILD_DELETE` で `false` (や項目なし) なら、抜けた・追い出された。
    #[serde(default)]
    pub unavailable: bool,
}

/// `GUILD_CREATE` の中身。
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(untagged)]
#[non_exhaustive]
pub enum GuildCreate {
    /// 使えるサーバー (`GUILD_CREATE` だけの項目 (`members` など) も入る)。
    Available(Box<Guild>),
    /// 障害で使えないサーバー (`unavailable` が `true` で、中身がない)。
    Unavailable(UnavailableGuild),
}

impl<'de> Deserialize<'de> for GuildCreate {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = Value::deserialize(deserializer)?;
        let unavailable = value.get("unavailable").and_then(Value::as_bool) == Some(true);
        if unavailable && value.get("name").is_none() {
            serde_json::from_value(value)
                .map(Self::Unavailable)
                .map_err(de::Error::custom)
        } else {
            serde_json::from_value(value)
                .map(Self::Available)
                .map_err(de::Error::custom)
        }
    }
}

/// `CHANNEL_INFO` (op 43 Request Channel Info の返事)。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChannelInfo {
    pub guild_id: GuildId,
    /// チャンネルごとの情報 (要求した項目だけが入る)。
    pub channels: Vec<VoiceChannelInfo>,
}

/// ボイスチャンネルの一時的な情報 (ステータスと、通話が始まった時刻)。
///
/// `CHANNEL_INFO` の `channels` の要素 (`guild_id` はない)、`VOICE_CHANNEL_STATUS_UPDATE`
/// (`voice_start_time` はない)、`VOICE_CHANNEL_START_TIME_UPDATE` (`status` はない) で届く。
/// 「項目がない (分からない)」と「null (ない)」を区別する。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct VoiceChannelInfo {
    /// チャンネル。
    pub id: ChannelId,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub guild_id: Option<GuildId>,
    /// ボイスチャンネルのステータス。null なら設定されていない。
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub status: Nullable<String>,
    /// 通話が始まった時刻 (Unix 秒)。null なら通話していない。
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub voice_start_time: Nullable<u64>,
}

/// `THREAD_LIST_SYNC`。チャンネルを見られるようになったときに、その中の進行中のスレッド。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ThreadListSync {
    pub guild_id: GuildId,
    /// スレッドを同期した親チャンネル (スレッドのないチャンネルも入る)。
    /// `None` ならサーバー全体を同期した。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub channel_ids: Option<Vec<ChannelId>>,
    /// 見られる進行中のスレッド。
    pub threads: Vec<Channel>,
    /// `threads` のうち、自分が参加しているスレッドの自分の情報。
    pub members: Vec<ThreadMember>,
}

/// `THREAD_MEMBERS_UPDATE`。スレッドに人が入った・抜けた。
///
/// `GUILD_MEMBERS` Intent がなければ、自分が入った・抜けたときだけ届く。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ThreadMembersUpdate {
    /// スレッド。
    pub id: ChannelId,
    pub guild_id: GuildId,
    /// スレッドのメンバー数のおおよそ (50 で頭打ち)。
    pub member_count: u32,
    /// 入った人 (`member` と `presence` も入る)。
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub added_members: Vec<ThreadMember>,
    /// 抜けた人。
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub removed_member_ids: Vec<UserId>,
}

/// `CHANNEL_PINS_UPDATE`。メッセージがピン留めされた・外された (ピン留めのメッセージが
/// 消されたときは届かない)。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChannelPinsUpdate {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub guild_id: Option<GuildId>,
    pub channel_id: ChannelId,
    /// 最後にピン留めした時刻。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_pin_timestamp: Option<Timestamp>,
}

/// サーバーとユーザーの組 (`GUILD_BAN_ADD`, `GUILD_BAN_REMOVE`, `GUILD_MEMBER_REMOVE`)。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GuildUser {
    pub guild_id: GuildId,
    /// BAN された・BAN を解かれた・抜けた人。
    pub user: User,
}

/// `GUILD_EMOJIS_UPDATE`。サーバーの絵文字 (すべて)。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GuildEmojisUpdate {
    pub guild_id: GuildId,
    pub emojis: Vec<Emoji>,
}

/// `GUILD_STICKERS_UPDATE`。サーバーのスタンプ (すべて)。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GuildStickersUpdate {
    pub guild_id: GuildId,
    pub stickers: Vec<Sticker>,
}

/// `GUILD_INTEGRATIONS_UPDATE`。サーバーの連携が変わった。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct GuildIntegrationsUpdate {
    pub guild_id: GuildId,
}

/// `GUILD_MEMBERS_CHUNK` (op 8 Request Guild Members の返事)。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GuildMembersChunk {
    pub guild_id: GuildId,
    pub members: Vec<Member>,
    /// 何番目の返事か (0 から `chunk_count` - 1)。
    pub chunk_index: u32,
    /// 返事の数。
    pub chunk_count: u32,
    /// 要求した `user_ids` のうち、見つからなかったもの。
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub not_found: Vec<UserId>,
    /// `presences: true` で要求したとき、メンバーのプレゼンス。
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub presences: Vec<Presence>,
    /// 要求に付けた `nonce`。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub nonce: Option<String>,
}

/// サーバーとロールの組 (`GUILD_ROLE_CREATE`, `GUILD_ROLE_UPDATE`)。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GuildRole {
    pub guild_id: GuildId,
    pub role: Role,
}

/// `GUILD_ROLE_DELETE`。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct GuildRoleDelete {
    pub guild_id: GuildId,
    pub role_id: RoleId,
}

/// イベントへの興味あり・なし (`GUILD_SCHEDULED_EVENT_USER_ADD`,
/// `GUILD_SCHEDULED_EVENT_USER_REMOVE`)。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct GuildScheduledEventUser {
    pub guild_scheduled_event_id: ScheduledEventId,
    pub user_id: UserId,
    pub guild_id: GuildId,
}

/// `GUILD_SOUNDBOARD_SOUND_DELETE`。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct GuildSoundboardSoundDelete {
    pub sound_id: SoundboardSoundId,
    pub guild_id: GuildId,
}

/// サーバーのサウンドボードの音 (`GUILD_SOUNDBOARD_SOUNDS_UPDATE` と、op 31 Request
/// Soundboard Sounds の返事の `SOUNDBOARD_SOUNDS`)。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct GuildSoundboardSounds {
    pub soundboard_sounds: Vec<SoundboardSound>,
    pub guild_id: GuildId,
}

/// `INTEGRATION_DELETE`。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct IntegrationDelete {
    pub id: IntegrationId,
    pub guild_id: GuildId,
    /// bot・`OAuth2` のアプリの連携のとき、そのアプリ。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub application_id: Option<ApplicationId>,
}

/// `INVITE_CREATE`。
///
/// REST の [`Invite`](crate::Invite) とは形が違う (`channel` ではなく `channel_id`、`type` がない)
/// ので別の型にしている。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct InviteCreate {
    pub channel_id: ChannelId,
    /// 招待のコード。
    pub code: String,
    /// 作った時刻。
    pub created_at: Timestamp,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub guild_id: Option<GuildId>,
    /// 作った人。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub inviter: Option<User>,
    /// 使える秒数 (0 なら無期限)。
    pub max_age: u32,
    /// 使える回数 (0 なら無制限)。
    pub max_uses: u32,
    /// ボイスチャンネルの招待の、開くものの種類。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub target_type: Option<InviteTargetType>,
    /// 配信を見せる人 (`STREAM` のとき)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub target_user: Option<User>,
    /// 開くアプリ (`EMBEDDED_APPLICATION` のとき。一部の項目だけ)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub target_application: Option<Application>,
    /// 一時的なメンバーとして入れるか (ロールを付けないと、切断したときに追い出す)。
    pub temporary: bool,
    /// 使われた回数 (いつも 0)。
    pub uses: u32,
    /// 切れる時刻 (切れないなら `None`)。
    pub expires_at: Option<Timestamp>,
    /// 招待を受けた人に付くロール。
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub role_ids: Vec<RoleId>,
}

/// `INVITE_DELETE`。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct InviteDelete {
    pub channel_id: ChannelId,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub guild_id: Option<GuildId>,
    /// 招待のコード。
    pub code: String,
}

/// `MESSAGE_DELETE`。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct MessageDelete {
    pub id: MessageId,
    pub channel_id: ChannelId,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub guild_id: Option<GuildId>,
}

/// `MESSAGE_DELETE_BULK`。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MessageDeleteBulk {
    pub ids: Vec<MessageId>,
    pub channel_id: ChannelId,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub guild_id: Option<GuildId>,
}

/// リアクションが付いた・外された (`MESSAGE_REACTION_ADD`, `MESSAGE_REACTION_REMOVE`)。
///
/// `member`, `message_author_id`, `burst_colors` は `MESSAGE_REACTION_ADD` だけにある。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MessageReaction {
    pub user_id: UserId,
    pub channel_id: ChannelId,
    pub message_id: MessageId,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub guild_id: Option<GuildId>,
    /// リアクションを付けた人 (サーバーのとき)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub member: Option<Member>,
    /// 絵文字 (`id`, `name`, `animated` だけ)。
    pub emoji: PartialEmoji,
    /// リアクションを付けられたメッセージを送った人。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message_author_id: Option<UserId>,
    /// スーパーリアクションか。
    #[serde(default)]
    pub burst: bool,
    /// スーパーリアクションの色 (`#rrggbb`)。
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub burst_colors: Vec<String>,
    /// リアクションの種類。
    #[serde(rename = "type")]
    pub kind: ReactionType,
}

/// `MESSAGE_REACTION_REMOVE_ALL`。リアクションがすべて外された。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct MessageReactionRemoveAll {
    pub channel_id: ChannelId,
    pub message_id: MessageId,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub guild_id: Option<GuildId>,
}

/// `MESSAGE_REACTION_REMOVE_EMOJI`。ある絵文字のリアクションがすべて外された。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MessageReactionRemoveEmoji {
    pub channel_id: ChannelId,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub guild_id: Option<GuildId>,
    pub message_id: MessageId,
    /// 外された絵文字 (`id`, `name`, `animated` だけ)。
    pub emoji: PartialEmoji,
}

/// 投票した・取り消した (`MESSAGE_POLL_VOTE_ADD`, `MESSAGE_POLL_VOTE_REMOVE`)。
/// 複数選べる投票では、選択肢ごとに届く。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct MessagePollVote {
    pub user_id: UserId,
    pub channel_id: ChannelId,
    pub message_id: MessageId,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub guild_id: Option<GuildId>,
    /// 選択肢の ID。
    pub answer_id: u32,
}

/// `TYPING_START`。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TypingStart {
    pub channel_id: ChannelId,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub guild_id: Option<GuildId>,
    pub user_id: UserId,
    /// 入力を始めた時刻 (Unix 秒)。
    pub timestamp: u64,
    /// 入力している人 (サーバーのとき)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub member: Option<Member>,
}

/// `VOICE_CHANNEL_EFFECT_SEND`。自分のいるボイスチャンネルで、だれかが絵文字のリアクションや
/// サウンドボードの音を送った。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct VoiceChannelEffectSend {
    pub channel_id: ChannelId,
    pub guild_id: GuildId,
    /// 送った人。
    pub user_id: UserId,
    /// 絵文字 (絵文字のリアクションとサウンドボードのとき)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub emoji: Option<PartialEmoji>,
    /// 絵文字のアニメーションの種類 (絵文字のリアクションとサウンドボードのとき)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub animation_type: Option<VoiceChannelEffectAnimationType>,
    /// 絵文字のアニメーションの ID (絵文字のリアクションとサウンドボードのとき)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub animation_id: Option<u64>,
    /// サウンドボードの音 (サウンドボードのとき。既定の音では小さな数値)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sound_id: Option<SoundboardSoundId>,
    /// サウンドボードの音量 (0-1。サウンドボードのとき)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sound_volume: Option<f64>,
}

int_enum! {
    /// ボイスチャンネルで送った絵文字のアニメーションの種類。
    pub enum VoiceChannelEffectAnimationType: u8 {
        /// Nitro の人が送る派手なアニメーション (`PREMIUM`)。
        Premium = 0,
        /// ふつうのアニメーション (`BASIC`)。
        Basic = 1,
    }
}

/// `VOICE_SERVER_UPDATE`。VC に参加したときと、ボイスサーバーが変わったときに届く。
///
/// `token` は VC の接続に使う秘密の値なので、Debug には出さない。
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct VoiceServerUpdate {
    /// VC の接続に使うトークン。
    pub token: String,
    pub guild_id: GuildId,
    /// ボイスサーバーのホスト。`None` なら、いまのサーバーがなくなって割り当て直している
    /// (切断して、次の `VOICE_SERVER_UPDATE` を待つ)。
    pub endpoint: Option<String>,
}

impl fmt::Debug for VoiceServerUpdate {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("VoiceServerUpdate")
            .field("token", &"<redacted>")
            .field("guild_id", &self.guild_id)
            .field("endpoint", &self.endpoint)
            .finish()
    }
}

/// `WEBHOOKS_UPDATE`。チャンネルの Webhook が作られた・変わった・消された。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct WebhooksUpdate {
    pub guild_id: GuildId,
    pub channel_id: ChannelId,
}
