//! Gateway に送るもの (公式ドキュメントの Send Events)。
//!
//! 送る側の都合で作る型だが、受け取った JSON (テストや記録) も読めるよう
//! `Deserialize` も持つ。

use serde::{Deserialize, Serialize};

use crate::{
    Activity, ChannelId, GatewayCapabilities, GuildId, Intents, Opcode, Status, Token, UserId,
};

/// Gateway に送るものの `d` の型。送るときの op コードを持つ。
pub trait GatewayCommand: Serialize {
    /// 送るときの op コード。
    const OPCODE: Opcode;
}

/// op 1: ハートビート。最後に受け取ったシーケンス番号 (まだなければ `None` で null)。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Heartbeat(pub Option<u64>);

impl GatewayCommand for Heartbeat {
    const OPCODE: Opcode = Opcode::Heartbeat;
}

/// op 2: 新しいセッションを始める。
///
/// トークンは [`Token`] なので Debug には出ない。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Identify {
    pub token: Token,
    /// 受け取るイベントの種類。
    pub intents: Intents,
    pub properties: ConnectionProperties,
    /// ペイロードの圧縮に対応しているか (既定は `false`)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub compress: Option<bool>,
    /// このメンバー数を超えるサーバーでは、オフラインのメンバーを送らない (50-250。既定は 50)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub large_threshold: Option<u8>,
    /// シャーディング ([シャードの番号, シャードの数])。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub shard: Option<[u32; 2]>,
    /// 接続したときのプレゼンス。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub presence: Option<UpdatePresence>,
    /// Gateway のふるまいを選ぶビット (既定は 0)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub capabilities: Option<GatewayCapabilities>,
}

impl Identify {
    /// 必須の項目だけで作る。
    #[must_use]
    pub fn new(
        token: impl Into<Token>,
        intents: Intents,
        properties: ConnectionProperties,
    ) -> Self {
        Self {
            token: token.into(),
            intents,
            properties,
            compress: None,
            large_threshold: None,
            shard: None,
            presence: None,
            capabilities: None,
        }
    }
}

impl GatewayCommand for Identify {
    const OPCODE: Opcode = Opcode::Identify;
}

/// Identify の `properties` (接続元の情報)。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ConnectionProperties {
    /// OS。
    pub os: String,
    /// ライブラリの名前。
    pub browser: String,
    /// ライブラリの名前。
    pub device: String,
}

/// op 6: 切れたセッションを再開する。
///
/// トークンは [`Token`] なので Debug には出ない。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Resume {
    pub token: Token,
    /// READY の `session_id`。
    pub session_id: String,
    /// 最後に受け取ったシーケンス番号。
    pub seq: u64,
}

impl GatewayCommand for Resume {
    const OPCODE: Opcode = Opcode::Resume;
}

/// op 8: サーバーのメンバーを要求する。結果は `GUILD_MEMBERS_CHUNK` で届く。
///
/// `query` か `user_ids` のどちらかを指定する。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RequestGuildMembers {
    pub guild_id: GuildId,
    /// 名前の前方一致。空文字で全員 (`GUILD_MEMBERS` Intent が必要)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub query: Option<String>,
    /// `query` のときの最大数 (0 で無制限)。
    pub limit: u32,
    /// プレゼンスも要るか (`GUILD_PRESENCES` Intent が必要)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub presences: Option<bool>,
    /// 欲しいユーザー (100 人まで)。公式ドキュメントでは 1 つの ID でもよいので、読むときは
    /// どちらも受け付ける (書くときは配列)。
    #[serde(
        default,
        with = "crate::serde_helpers::id_list",
        skip_serializing_if = "Option::is_none"
    )]
    pub user_ids: Option<Vec<UserId>>,
    /// 返事 (`GUILD_MEMBERS_CHUNK`) と対応づけるための文字列 (32 バイトまで)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub nonce: Option<String>,
}

impl GatewayCommand for RequestGuildMembers {
    const OPCODE: Opcode = Opcode::RequestGuildMembers;
}

/// op 31: サーバーのサウンドボードの音を要求する。結果はサーバーごとに `SOUNDBOARD_SOUNDS` で届く。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RequestSoundboardSounds {
    pub guild_ids: Vec<GuildId>,
}

impl GatewayCommand for RequestSoundboardSounds {
    const OPCODE: Opcode = Opcode::RequestSoundboardSounds;
}

/// op 43: サーバーのチャンネルの一時的な情報を要求する。結果は `CHANNEL_INFO` で届く。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RequestChannelInfo {
    pub guild_id: GuildId,
    /// 欲しい項目。
    pub fields: Vec<ChannelInfoField>,
}

impl GatewayCommand for RequestChannelInfo {
    const OPCODE: Opcode = Opcode::RequestChannelInfo;
}

str_enum! {
    /// [`RequestChannelInfo`] で要求できる項目。
    pub enum ChannelInfoField {
        /// ボイスチャンネルのステータス。
        Status = "status",
        /// ボイスチャンネルで通話が始まった時刻。
        VoiceStartTime = "voice_start_time",
    }
}

/// op 4: VC への参加・移動・退出。結果は `VOICE_STATE_UPDATE` と `VOICE_SERVER_UPDATE` で届く。
///
/// REST のステージの状態を変える [`UpdateVoiceState`](crate::UpdateVoiceState) とは別物。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct GatewayVoiceStateUpdate {
    pub guild_id: GuildId,
    /// 参加するボイスチャンネル。`None` (null) で退出。
    pub channel_id: Option<ChannelId>,
    /// 自分でミュートするか。
    pub self_mute: bool,
    /// 自分でスピーカーミュートするか。
    pub self_deaf: bool,
}

impl GatewayCommand for GatewayVoiceStateUpdate {
    const OPCODE: Opcode = Opcode::VoiceStateUpdate;
}

/// op 3: ステータスやアクティビティを変える (Identify の `presence` にも使う)。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct UpdatePresence {
    /// AFK になった時刻 (Unix ミリ秒)。AFK でなければ `None` (null)。
    pub since: Option<u64>,
    pub activities: Vec<Activity>,
    pub status: Status,
    /// AFK か。
    pub afk: bool,
}

impl UpdatePresence {
    /// アクティビティなしで、ステータスだけを設定する。
    #[must_use]
    pub fn status(status: Status) -> Self {
        Self {
            since: None,
            activities: Vec::new(),
            status,
            afk: false,
        }
    }

    /// アクティビティを足す。
    #[must_use]
    pub fn activity(mut self, activity: Activity) -> Self {
        self.activities.push(activity);
        self
    }
}

impl GatewayCommand for UpdatePresence {
    const OPCODE: Opcode = Opcode::PresenceUpdate;
}
