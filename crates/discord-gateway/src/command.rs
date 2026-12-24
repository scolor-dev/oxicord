//! Gateway に送るコマンドと、それを送るハンドル。

use std::sync::{Arc, Weak};
use std::time::Duration;

use discord_model::{
    GatewayCommand, GatewayVoiceStateUpdate, RequestChannelInfo, RequestGuildMembers,
    RequestSoundboardSounds, UpdatePresence,
};
use serde::Serialize;
use tokio::sync::{mpsc, watch};

/// op 4 の内容 (discord-model の [`GatewayVoiceStateUpdate`])。
///
/// REST のステージの状態を変える `discord_model::EditVoiceState` とは別物。
pub type UpdateVoiceState = GatewayVoiceStateUpdate;

/// Gateway に送るコマンド。中身の型は discord-model にある。
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(untagged)]
#[non_exhaustive]
pub enum Command {
    /// op 3: ステータスやアクティビティを変える。
    UpdatePresence(UpdatePresence),
    /// op 4: VC への参加・移動・退出。結果は `VOICE_STATE_UPDATE` と
    /// `VOICE_SERVER_UPDATE` で届く。
    UpdateVoiceState(UpdateVoiceState),
    /// op 8: サーバーのメンバーを要求する。結果は `GUILD_MEMBERS_CHUNK` で届く。
    RequestGuildMembers(RequestGuildMembers),
    /// op 31: サーバーのサウンドボードの音を要求する。結果は `SOUNDBOARD_SOUNDS` で届く。
    RequestSoundboardSounds(RequestSoundboardSounds),
    /// op 43: チャンネルの一時的な情報 (ボイスチャンネルのステータスなど) を要求する。
    /// 結果は `CHANNEL_INFO` で届く。
    RequestChannelInfo(RequestChannelInfo),
}

impl Command {
    pub(crate) fn opcode(&self) -> u8 {
        let opcode = match self {
            Self::UpdatePresence(_) => UpdatePresence::OPCODE,
            Self::UpdateVoiceState(_) => UpdateVoiceState::OPCODE,
            Self::RequestGuildMembers(_) => RequestGuildMembers::OPCODE,
            Self::RequestSoundboardSounds(_) => RequestSoundboardSounds::OPCODE,
            Self::RequestChannelInfo(_) => RequestChannelInfo::OPCODE,
        };
        opcode.value()
    }
}

/// ハンドルからコマンドを送れなかった。
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
#[non_exhaustive]
pub enum GatewayHandleError {
    /// Gateway タスクが終わっている (終了を指示した、回復できない切断で止まったなど)。
    #[error("gateway task has stopped")]
    Closed,
    /// 送り先のシャードを、この [`ShardGroup`](crate::ShardGroup) では動かしていない
    /// ([`Sharding::ids`](crate::Sharding::ids) で一部だけを動かしているとき)。
    #[error("shard {0} is not run by this shard group")]
    ShardNotRunning(u32),
}

/// Gateway へコマンドを送るハンドル。Clone して配れる。
///
/// すべてのハンドルが drop されると Gateway は終了する。
#[derive(Debug, Clone)]
pub struct GatewayHandle {
    commands: mpsc::Sender<Command>,
    // 終了指示はコマンドと別の経路にして、接続中や送信制限中でもすぐ届くようにする。
    // すべてのハンドルが drop されたことも、この送り手がなくなることで Gateway に伝わる
    shutdown: Arc<watch::Sender<bool>>,
    latency: watch::Receiver<Option<Duration>>,
}

impl GatewayHandle {
    pub(crate) fn new(
        commands: mpsc::Sender<Command>,
        shutdown: watch::Sender<bool>,
        latency: watch::Receiver<Option<Duration>>,
    ) -> Self {
        Self {
            commands,
            shutdown: Arc::new(shutdown),
            latency,
        }
    }

    /// コマンドを送る。
    ///
    /// 送信は Ready / Resumed の後に行われる。また、Discord の送信制限 (60 秒に 120 回) の
    /// うちハートビートと Identify / Resume の分を残すため、コマンドは 60 秒に 115 回まで。
    /// 送れるようになるまではキューで待つ。この関数はキューに入った時点で返る。
    pub async fn send(&self, command: Command) -> Result<(), GatewayHandleError> {
        self.commands
            .send(command)
            .await
            .map_err(|_| GatewayHandleError::Closed)
    }

    /// ステータスやアクティビティを変える (op 3)。[`send`](Self::send) と同じく送る。
    pub async fn update_presence(
        &self,
        presence: UpdatePresence,
    ) -> Result<(), GatewayHandleError> {
        self.send(Command::UpdatePresence(presence)).await
    }

    /// VC への参加・移動・退出 (op 4)。結果は `VOICE_STATE_UPDATE` と
    /// `VOICE_SERVER_UPDATE` で届く。[`send`](Self::send) と同じく送る。
    pub async fn update_voice_state(
        &self,
        update: UpdateVoiceState,
    ) -> Result<(), GatewayHandleError> {
        self.send(Command::UpdateVoiceState(update)).await
    }

    /// サーバーのメンバーを要求する (op 8)。結果は `GUILD_MEMBERS_CHUNK` で届く。
    /// [`send`](Self::send) と同じく送る。
    pub async fn request_guild_members(
        &self,
        request: RequestGuildMembers,
    ) -> Result<(), GatewayHandleError> {
        self.send(Command::RequestGuildMembers(request)).await
    }

    /// 最後のハートビートが往復するのにかかった時間。まだ測れていなければ `None`。
    #[must_use]
    pub fn latency(&self) -> Option<Duration> {
        *self.latency.borrow()
    }

    /// 接続を正常に閉じて Gateway タスクを終了させる。どの状態でもすぐに受け付ける。
    pub fn shutdown(&self) {
        self.shutdown.send_replace(true);
    }

    /// 終了だけを指示できる弱い参照。これを持っていても「すべてのハンドルが drop された」
    /// の判定には数えない (シャードをまとめるタスクが、ほかのシャードを止めるのに使う)。
    pub(crate) fn stopper(&self) -> Stopper {
        Stopper(Arc::downgrade(&self.shutdown))
    }
}

/// [`GatewayHandle::stopper`] の戻り値。
pub(crate) struct Stopper(Weak<watch::Sender<bool>>);

impl Stopper {
    /// まだ動いていれば終了を指示する。
    pub fn shutdown(&self) {
        if let Some(tx) = self.0.upgrade() {
            tx.send_replace(true);
        }
    }
}

#[cfg(test)]
mod tests {
    use discord_model::{Activity, ChannelInfoField, GuildId, Status};

    use super::*;
    use crate::payload::encode;

    #[test]
    fn encodes_voice_state_update() {
        let c = Command::UpdateVoiceState(UpdateVoiceState {
            guild_id: GuildId::new(1),
            channel_id: None,
            self_mute: false,
            self_deaf: true,
        });
        assert_eq!(
            encode(c.opcode(), &c).unwrap(),
            r#"{"op":4,"d":{"guild_id":"1","channel_id":null,"self_mute":false,"self_deaf":true}}"#
        );
    }

    #[test]
    fn encodes_presence() {
        let c = Command::UpdatePresence(
            UpdatePresence::status(Status::Idle).activity(Activity::custom("おやすみ中")),
        );
        assert_eq!(
            encode(c.opcode(), &c).unwrap(),
            r#"{"op":3,"d":{"since":null,"activities":[{"name":"Custom Status","type":4,"state":"おやすみ中"}],"status":"idle","afk":false}}"#
        );
    }

    #[test]
    fn encodes_request_guild_members() {
        let c = Command::RequestGuildMembers(RequestGuildMembers {
            guild_id: GuildId::new(1),
            query: Some(String::new()),
            limit: 0,
            presences: None,
            user_ids: None,
            nonce: Some("n".into()),
        });
        assert_eq!(
            encode(c.opcode(), &c).unwrap(),
            r#"{"op":8,"d":{"guild_id":"1","query":"","limit":0,"nonce":"n"}}"#
        );
    }

    #[test]
    fn encodes_soundboard_and_channel_info_requests() {
        let c = Command::RequestSoundboardSounds(RequestSoundboardSounds {
            guild_ids: vec![GuildId::new(1)],
        });
        assert_eq!(
            encode(c.opcode(), &c).unwrap(),
            r#"{"op":31,"d":{"guild_ids":["1"]}}"#
        );
        let c = Command::RequestChannelInfo(RequestChannelInfo {
            guild_id: GuildId::new(1),
            fields: vec![ChannelInfoField::Status, ChannelInfoField::VoiceStartTime],
        });
        assert_eq!(
            encode(c.opcode(), &c).unwrap(),
            r#"{"op":43,"d":{"guild_id":"1","fields":["status","voice_start_time"]}}"#
        );
    }
}
