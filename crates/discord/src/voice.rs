//! VC への参加・退出の段取り (メインの Gateway と discord-voice をまたぐ)。
//!
//! ```text
//! join: Gateway に Voice State Update (op 4) を送る
//!   ─▶ 自分の VOICE_STATE_UPDATE (session_id) と VOICE_SERVER_UPDATE (endpoint, token)
//!      がそろうのを待つ ─▶ discord-voice で接続する
//! 接続したあと: VOICE_SERVER_UPDATE がまた届いたら (サーバーの移動) 接続に伝え、
//!   自分の VOICE_STATE_UPDATE が変わったら (セッションやチャンネル) 接続に伝える。
//! ```

use std::collections::HashMap;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use discord_gateway::{GatewayHandle, GatewayHandleError};
use discord_model::{
    ChannelId, DispatchEvent, GatewayVoiceStateUpdate, GuildId, UserId, VoiceServerUpdate,
    VoiceSessionId, VoiceState, VoiceToken,
};
use discord_voice::{Voice, VoiceConfig, VoiceHandle, VoiceServer};
use tokio::sync::{oneshot, watch};

use crate::event::Event;

/// 参加を待つ時間 ([`Discord::join`](crate::Discord::join) が使う)。
pub(crate) const JOIN_TIMEOUT: Duration = Duration::from_secs(10);

/// VC に参加できなかった理由。
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum JoinError {
    /// メインの Gateway が止まっている。
    #[error("the gateway is not running")]
    Gateway(#[source] GatewayHandleError),
    /// Discord から音声サーバーの割り当て (`VOICE_STATE_UPDATE` と `VOICE_SERVER_UPDATE`) が
    /// 届かなかった (チャンネルに入る権限がない、チャンネルが満員など)。
    #[error("timed out waiting for Discord to assign a voice server")]
    Timeout,
    /// 同じサーバーで、ほかの参加か退出が始まった。
    #[error("the join was superseded by another join or leave in the same guild")]
    Cancelled,
}

/// 自分の VC の状態 (サーバーごと)。
#[derive(Default)]
struct GuildVoice {
    channel_id: Option<ChannelId>,
    session_id: Option<VoiceSessionId>,
    /// `VOICE_SERVER_UPDATE` の `endpoint` (`None` なら割り当て直し中) と `token`。
    server: Option<(Option<String>, VoiceToken)>,
    /// 参加を待っている `join`。
    waiter: Option<oneshot::Sender<(VoiceSessionId, VoiceServer)>>,
    /// 接続している VC。
    handle: Option<VoiceHandle>,
    /// 最後に始まった `join` の番号 (時間切れの `join` が、あとの `join` の状態を消さないため)。
    join_id: u64,
}

impl GuildVoice {
    /// 待っている `join` に、そろった情報を渡す。
    fn try_complete(&mut self) {
        let (Some(session_id), Some((Some(endpoint), token))) = (&self.session_id, &self.server)
        else {
            return;
        };
        if let Some(waiter) = self.waiter.take() {
            let _ = waiter.send((
                session_id.clone(),
                VoiceServer::new(endpoint.clone(), token.clone()),
            ));
        }
    }
}

/// 接続中の VC に伝えること (ロックを外してから送る)。
enum Notify {
    Server(VoiceHandle, Option<VoiceServer>),
    Session(VoiceHandle, VoiceSessionId, ChannelId),
}

/// VC の段取りの状態。Gateway のイベントを見て進める。
pub(crate) struct VoiceRouter {
    /// 自分 (bot) の ID。Ready で分かる。
    me: watch::Sender<Option<UserId>>,
    guilds: Mutex<HashMap<GuildId, GuildVoice>>,
    /// 次の `join` の番号 (1 から。0 は `join` が始めていない状態)。
    next_join_id: AtomicU64,
}

impl VoiceRouter {
    pub(crate) fn new() -> Self {
        Self {
            me: watch::Sender::new(None),
            guilds: Mutex::new(HashMap::new()),
            next_join_id: AtomicU64::new(1),
        }
    }

    fn lock(&self) -> MutexGuard<'_, HashMap<GuildId, GuildVoice>> {
        self.guilds.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Gateway のイベントを見る。
    pub(crate) async fn observe(&self, event: &Event) {
        let notify = match event {
            Event::Ready(ready) => {
                self.me.send_replace(Some(ready.user.id));
                None
            }
            Event::Dispatch(DispatchEvent::VoiceStateUpdate(state)) => self.on_voice_state(state),
            Event::Dispatch(DispatchEvent::VoiceServerUpdate(update)) => {
                self.on_voice_server(update)
            }
            _ => None,
        };
        // 接続のタスクが終わっていたら伝えられないが、それでよい
        match notify {
            Some(Notify::Server(handle, server)) => {
                let _ = handle.update_server(server).await;
            }
            Some(Notify::Session(handle, session_id, channel_id)) => {
                let _ = handle.update_session(session_id, channel_id).await;
            }
            None => {}
        }
    }

    fn on_voice_state(&self, state: &VoiceState) -> Option<Notify> {
        let guild_id = state.guild_id?;
        if Some(state.user_id) != *self.me.borrow() {
            return None;
        }
        let mut guilds = self.lock();
        let g = guilds.get_mut(&guild_id)?;
        let changed = g.session_id.as_ref().map(VoiceSessionId::expose)
            != Some(state.session_id.as_str())
            || g.channel_id != state.channel_id;
        g.session_id = Some(VoiceSessionId::new(state.session_id.clone()));
        g.channel_id = state.channel_id;
        if g.waiter.is_some() {
            g.try_complete();
            return None;
        }
        match (state.channel_id, &g.handle) {
            // 抜けた (蹴られた)。接続は Discord に閉じられて終わる
            (None, _) => {
                guilds.remove(&guild_id);
                None
            }
            (Some(channel_id), Some(handle)) if changed => Some(Notify::Session(
                handle.clone(),
                VoiceSessionId::new(state.session_id.clone()),
                channel_id,
            )),
            _ => None,
        }
    }

    fn on_voice_server(&self, update: &VoiceServerUpdate) -> Option<Notify> {
        let mut guilds = self.lock();
        let g = guilds.get_mut(&update.guild_id)?;
        let token = update.token.clone();
        g.server = Some((update.endpoint.clone(), token.clone()));
        if g.waiter.is_some() {
            g.try_complete();
            return None;
        }
        let handle = g.handle.clone()?;
        let server = update
            .endpoint
            .clone()
            .map(|endpoint| VoiceServer::new(endpoint, token));
        Some(Notify::Server(handle, server))
    }

    /// VC に参加する。
    pub(crate) async fn join(
        &self,
        gateway: &GatewayHandle,
        guild_id: GuildId,
        channel_id: ChannelId,
        wait: Duration,
    ) -> Result<Voice, JoinError> {
        let (tx, rx) = oneshot::channel();
        let join_id = self.next_join_id.fetch_add(1, Ordering::Relaxed);
        let previous = {
            let mut guilds = self.lock();
            let g = guilds.entry(guild_id).or_default();
            // 前の参加を待っていたら、その `join` は Cancelled になる
            g.join_id = join_id;
            g.waiter = Some(tx);
            g.session_id = None;
            g.server = None;
            g.channel_id = Some(channel_id);
            g.handle.take()
        };
        if let Some(previous) = previous {
            previous.shutdown();
        }
        gateway
            .update_voice_state(GatewayVoiceStateUpdate {
                guild_id,
                channel_id: Some(channel_id),
                self_mute: false,
                self_deaf: false,
            })
            .await
            .map_err(JoinError::Gateway)?;

        let joined = tokio::time::timeout(wait, async {
            let (session_id, server) = rx.await.map_err(|_| JoinError::Cancelled)?;
            let me = self
                .me
                .subscribe()
                .wait_for(Option::is_some)
                .await
                .map_err(|_| JoinError::Cancelled)?
                .expect("waited for some");
            Ok::<_, JoinError>((me, session_id, server))
        })
        .await;
        let (me, session_id, server) = match joined {
            Ok(Ok(v)) => v,
            Ok(Err(e)) => return Err(e),
            Err(_) => {
                // この `join` が残した状態を消す。割り当てが届いたあと (`waiter` はもうない)
                // に時間切れになったときも消す。あとから始まった `join` の状態は消さない
                let mut guilds = self.lock();
                if guilds
                    .get(&guild_id)
                    .is_some_and(|g| g.join_id == join_id && g.handle.is_none())
                {
                    guilds.remove(&guild_id);
                }
                return Err(JoinError::Timeout);
            }
        };

        let voice = Voice::spawn(VoiceConfig::new(
            guild_id, channel_id, me, session_id, server,
        ));
        let mut guilds = self.lock();
        match guilds.get_mut(&guild_id) {
            Some(g) if g.join_id == join_id => {
                g.handle = Some(voice.handle.clone());
                Ok(voice)
            }
            // 待っているあいだに、別の参加か退出が始まった
            _ => {
                voice.handle.shutdown();
                Err(JoinError::Cancelled)
            }
        }
    }

    /// VC から抜ける。
    pub(crate) async fn leave(
        &self,
        gateway: &GatewayHandle,
        guild_id: GuildId,
    ) -> Result<(), GatewayHandleError> {
        if let Some(g) = self.lock().remove(&guild_id)
            && let Some(handle) = g.handle
        {
            handle.shutdown();
        }
        gateway
            .update_voice_state(GatewayVoiceStateUpdate {
                guild_id,
                channel_id: None,
                self_mute: false,
                self_deaf: false,
            })
            .await
    }
}

#[cfg(test)]
impl VoiceRouter {
    /// 自分の ID が分かったことにする (Ready を見たときと同じ)。
    pub(crate) fn set_me(&self, user_id: UserId) {
        self.me.send_replace(Some(user_id));
    }

    /// 状態を持っているサーバーの数。
    pub(crate) fn guild_count(&self) -> usize {
        self.lock().len()
    }

    /// 音声サーバーの割り当てがそろったことにして、待っている `join` に渡す。渡せたら `true`。
    pub(crate) fn assign(
        &self,
        guild_id: GuildId,
        session_id: &str,
        endpoint: &str,
        token: &str,
    ) -> bool {
        let mut guilds = self.lock();
        let Some(g) = guilds.get_mut(&guild_id) else {
            return false;
        };
        g.session_id = Some(VoiceSessionId::new(session_id));
        g.server = Some((Some(endpoint.to_owned()), VoiceToken::new(token)));
        g.try_complete();
        g.waiter.is_none()
    }
}
