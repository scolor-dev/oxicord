//! The steps for joining and leaving voice channels (spanning the main Gateway and oxicord-voice).
//!
//! ```text
//! join: send Voice State Update (op 4) to the Gateway
//!   ─▶ wait until both our own VOICE_STATE_UPDATE (session_id) and VOICE_SERVER_UPDATE
//!      (endpoint, token) have arrived ─▶ connect with oxicord-voice
//! After connecting: when VOICE_SERVER_UPDATE arrives again (server move), tell the connection;
//!   when our own VOICE_STATE_UPDATE changes (session or channel), tell the connection.
//! ```

use std::collections::HashMap;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use oxicord_gateway::{GatewayHandle, GatewayHandleError};
use oxicord_model::{
    ChannelId, DispatchEvent, GatewayVoiceStateUpdate, GuildId, UserId, VoiceServerUpdate,
    VoiceSessionId, VoiceState, VoiceToken,
};
use oxicord_voice::{Voice, VoiceConfig, VoiceHandle, VoiceServer};
use tokio::sync::{oneshot, watch};

use crate::event::Event;

/// How long to wait for a join (used by [`Discord::join`](crate::Discord::join)).
pub(crate) const JOIN_TIMEOUT: Duration = Duration::from_secs(10);

/// Why joining a voice channel failed.
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum JoinError {
    /// The main Gateway is not running.
    #[error("the gateway is not running")]
    Gateway(#[source] GatewayHandleError),
    /// The voice server assignment (`VOICE_STATE_UPDATE` and `VOICE_SERVER_UPDATE`) did not
    /// arrive from Discord (no permission to join the channel, the channel is full, etc.).
    #[error("timed out waiting for Discord to assign a voice server")]
    Timeout,
    /// Another join or leave started in the same guild.
    #[error("the join was superseded by another join or leave in the same guild")]
    Cancelled,
}

/// Our own voice state (per guild).
#[derive(Default)]
struct GuildVoice {
    channel_id: Option<ChannelId>,
    session_id: Option<VoiceSessionId>,
    /// The `endpoint` (`None` while being reassigned) and `token` from `VOICE_SERVER_UPDATE`.
    server: Option<(Option<String>, VoiceToken)>,
    /// The `join` waiting to join.
    waiter: Option<oneshot::Sender<(VoiceSessionId, VoiceServer)>>,
    /// The connected voice channel.
    handle: Option<VoiceHandle>,
    /// The number of the last `join` started (so that a timed-out `join` does not clear a later
    /// `join`'s state).
    join_id: u64,
}

impl GuildVoice {
    /// Hands the completed information to the waiting `join`.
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

/// What to tell the connected voice channel (sent after releasing the lock).
enum Notify {
    Server(VoiceHandle, Option<VoiceServer>),
    Session(VoiceHandle, VoiceSessionId, ChannelId),
}

/// The state of the voice steps. Advanced by watching Gateway events.
pub(crate) struct VoiceRouter {
    /// Our own (the bot's) ID. Known from Ready.
    me: watch::Sender<Option<UserId>>,
    guilds: Mutex<HashMap<GuildId, GuildVoice>>,
    /// The number of the next `join` (from 1; 0 means no `join` has started).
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

    /// Watches a Gateway event.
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
        // If the connection task has ended this cannot be delivered, which is fine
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
        if g.waiter.is_some() && (state.channel_id.is_none() || state.channel_id != g.channel_id) {
            return None;
        }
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
            // Left (kicked). Discord closes the connection, which ends it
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

    /// Joins a voice channel.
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
            // If a previous join was waiting, that `join` becomes Cancelled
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
                // Clear the state this `join` left. Also clear it when timing out after the
                // assignment arrived (`waiter` is gone). Do not clear a later `join`'s state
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
            // Another join or leave started while waiting
            _ => {
                voice.handle.shutdown();
                Err(JoinError::Cancelled)
            }
        }
    }

    /// Leaves a voice channel.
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
    /// Pretends our own ID is known (same as seeing Ready).
    pub(crate) fn set_me(&self, user_id: UserId) {
        self.me.send_replace(Some(user_id));
    }

    /// The number of guilds with state.
    pub(crate) fn guild_count(&self) -> usize {
        self.lock().len()
    }

    /// Pretends the voice server assignment is complete and hands it to the waiting `join`. Returns
    /// `true` if handed over.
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
