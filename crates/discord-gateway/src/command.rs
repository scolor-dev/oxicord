//! Gateway に送るコマンドと、それを送るハンドル。

use std::sync::Arc;
use std::time::Duration;

use discord_model::Id;
use serde::Serialize;
use tokio::sync::{mpsc, watch};

use crate::payload::opcode;

/// Gateway に送るコマンド。
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(untagged)]
pub enum Command {
    /// op 3: ステータスやアクティビティを変える。
    UpdatePresence(UpdatePresence),
    /// op 4: VC への参加・移動・退出。結果は VOICE_STATE_UPDATE と
    /// VOICE_SERVER_UPDATE で届く。
    UpdateVoiceState(UpdateVoiceState),
    /// op 8: サーバーのメンバーを要求する。結果は GUILD_MEMBERS_CHUNK で届く。
    RequestGuildMembers(RequestGuildMembers),
}

impl Command {
    pub(crate) fn opcode(&self) -> u8 {
        match self {
            Command::UpdatePresence(_) => opcode::PRESENCE_UPDATE,
            Command::UpdateVoiceState(_) => opcode::VOICE_STATE_UPDATE,
            Command::RequestGuildMembers(_) => opcode::REQUEST_GUILD_MEMBERS,
        }
    }
}

/// op 3 の内容。
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct UpdatePresence {
    /// AFK になった時刻 (Unix ミリ秒)。AFK でなければ None。
    pub since: Option<u64>,
    pub activities: Vec<Activity>,
    pub status: Status,
    pub afk: bool,
}

impl UpdatePresence {
    /// アクティビティなしで、ステータスだけを設定する。
    pub fn status(status: Status) -> Self {
        Self {
            since: None,
            activities: Vec::new(),
            status,
            afk: false,
        }
    }

    pub fn activity(mut self, activity: Activity) -> Self {
        self.activities.push(activity);
        self
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Status {
    Online,
    Idle,
    Dnd,
    Invisible,
}

/// bot が設定できるアクティビティ (Playing / Listening to などの表示)。
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Activity {
    pub name: String,
    #[serde(rename = "type")]
    pub kind: ActivityKind,
    /// カスタムステータスの文言 ([`ActivityKind::Custom`] のとき)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub state: Option<String>,
    /// 配信の URL ([`ActivityKind::Streaming`] のとき)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
}

impl Activity {
    pub fn new(kind: ActivityKind, name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            kind,
            state: None,
            url: None,
        }
    }

    /// カスタムステータス (「〇〇中」のような一言)。
    pub fn custom(text: impl Into<String>) -> Self {
        Self {
            name: "Custom Status".into(),
            kind: ActivityKind::Custom,
            state: Some(text.into()),
            url: None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ActivityKind {
    Playing,
    Streaming,
    Listening,
    Watching,
    Custom,
    Competing,
}

impl Serialize for ActivityKind {
    fn serialize<S: serde::Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        s.serialize_u8(match self {
            ActivityKind::Playing => 0,
            ActivityKind::Streaming => 1,
            ActivityKind::Listening => 2,
            ActivityKind::Watching => 3,
            ActivityKind::Custom => 4,
            ActivityKind::Competing => 5,
        })
    }
}

/// op 4 の内容。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct UpdateVoiceState {
    pub guild_id: Id,
    /// `None` で退出。
    pub channel_id: Option<Id>,
    pub self_mute: bool,
    pub self_deaf: bool,
}

/// op 8 の内容。`query` か `user_ids` のどちらかを指定する。
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct RequestGuildMembers {
    pub guild_id: Id,
    /// 名前の前方一致。空文字で全員 (GUILD_MEMBERS Intent が必要)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub query: Option<String>,
    /// `query` のときの最大数 (0 で無制限)。
    pub limit: u32,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub presences: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub user_ids: Option<Vec<Id>>,
    /// 返事 (GUILD_MEMBERS_CHUNK) と対応づけるための文字列 (32 バイトまで)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub nonce: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum HandleError {
    #[error("gateway task has stopped")]
    Closed,
}

/// Gateway へコマンドを送るハンドル。Clone して配れる。
///
/// すべてのハンドルが drop されると Gateway は終了する。
#[derive(Debug, Clone)]
pub struct GatewayHandle {
    commands: mpsc::Sender<Command>,
    // 終了指示はコマンドと別の経路にして、接続中や送信制限中でもすぐ届くようにする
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
    pub async fn send(&self, command: Command) -> Result<(), HandleError> {
        self.commands
            .send(command)
            .await
            .map_err(|_| HandleError::Closed)
    }

    pub async fn update_presence(&self, presence: UpdatePresence) -> Result<(), HandleError> {
        self.send(Command::UpdatePresence(presence)).await
    }

    pub async fn update_voice_state(&self, update: UpdateVoiceState) -> Result<(), HandleError> {
        self.send(Command::UpdateVoiceState(update)).await
    }

    pub async fn request_guild_members(
        &self,
        request: RequestGuildMembers,
    ) -> Result<(), HandleError> {
        self.send(Command::RequestGuildMembers(request)).await
    }

    /// 最後のハートビートが往復するのにかかった時間。まだ測れていなければ None。
    pub fn latency(&self) -> Option<Duration> {
        *self.latency.borrow()
    }

    /// 接続を正常に閉じて Gateway タスクを終了させる。どの状態でもすぐに受け付ける。
    pub fn shutdown(&self) {
        self.shutdown.send_replace(true);
    }
}

/// 終了指示を待つ。ハンドルがすべて drop された場合も終了とみなす。
pub(crate) async fn shutdown_requested(rx: &mut watch::Receiver<bool>) {
    let _ = rx.wait_for(|&requested| requested).await;
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::payload::encode;

    #[test]
    fn encodes_voice_state_update() {
        let c = Command::UpdateVoiceState(UpdateVoiceState {
            guild_id: Id(1),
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
            guild_id: Id(1),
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
}
