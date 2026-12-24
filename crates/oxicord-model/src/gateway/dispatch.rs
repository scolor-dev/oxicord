//! Dispatch (op 0) event names, and [`DispatchEvent`], which dispatches the contents by event name.

use serde::de::DeserializeOwned;
use serde_json::Value;

use crate::{
    AuditLogEntry, AutoModerationActionExecution, AutoModerationRule, Channel, ChannelInfo,
    ChannelPinsUpdate, Entitlement, Guild, GuildCommandPermissions, GuildCreate, GuildEmojisUpdate,
    GuildIntegrationsUpdate, GuildMembersChunk, GuildRole, GuildRoleDelete,
    GuildScheduledEventUser, GuildSoundboardSoundDelete, GuildSoundboardSounds,
    GuildStickersUpdate, GuildUser, Integration, IntegrationDelete, Interaction, InviteCreate,
    InviteDelete, Known, Member, Message, MessageDelete, MessageDeleteBulk, MessagePollVote,
    MessageReaction, MessageReactionRemoveAll, MessageReactionRemoveEmoji, Presence, RateLimited,
    Ready, ScheduledEvent, SoundboardSound, StageInstance, Subscription, ThreadListSync,
    ThreadMember, ThreadMembersUpdate, TypingStart, UnavailableGuild, User, VoiceChannelEffectSend,
    VoiceChannelInfo, VoiceServerUpdate, VoiceState, WebhooksUpdate,
};

str_enum! {
    /// A Gateway Dispatch (op 0) event name (`t`).
    ///
    /// Values combine the `OpenAPI` spec (`ActionTypes`) and the official docs
    /// (Receive Events in developers/events/gateway-events.mdx).
    /// The `OpenAPI` spec's `ActionTypes` is not referenced anywhere (the spec has no types for event contents).
    pub enum DispatchEventName {
        Ready = "READY",
        Resumed = "RESUMED",
        RateLimited = "RATE_LIMITED",
        ApplicationCommandPermissionsUpdate = "APPLICATION_COMMAND_PERMISSIONS_UPDATE",
        AutoModerationRuleCreate = "AUTO_MODERATION_RULE_CREATE",
        AutoModerationRuleUpdate = "AUTO_MODERATION_RULE_UPDATE",
        AutoModerationRuleDelete = "AUTO_MODERATION_RULE_DELETE",
        AutoModerationActionExecution = "AUTO_MODERATION_ACTION_EXECUTION",
        ChannelCreate = "CHANNEL_CREATE",
        ChannelUpdate = "CHANNEL_UPDATE",
        ChannelDelete = "CHANNEL_DELETE",
        /// Only in the official docs.
        ChannelInfo = "CHANNEL_INFO",
        ChannelPinsUpdate = "CHANNEL_PINS_UPDATE",
        ThreadCreate = "THREAD_CREATE",
        ThreadUpdate = "THREAD_UPDATE",
        ThreadDelete = "THREAD_DELETE",
        ThreadListSync = "THREAD_LIST_SYNC",
        ThreadMemberUpdate = "THREAD_MEMBER_UPDATE",
        ThreadMembersUpdate = "THREAD_MEMBERS_UPDATE",
        EntitlementCreate = "ENTITLEMENT_CREATE",
        EntitlementUpdate = "ENTITLEMENT_UPDATE",
        EntitlementDelete = "ENTITLEMENT_DELETE",
        GuildCreate = "GUILD_CREATE",
        GuildUpdate = "GUILD_UPDATE",
        GuildDelete = "GUILD_DELETE",
        GuildAuditLogEntryCreate = "GUILD_AUDIT_LOG_ENTRY_CREATE",
        GuildBanAdd = "GUILD_BAN_ADD",
        GuildBanRemove = "GUILD_BAN_REMOVE",
        GuildEmojisUpdate = "GUILD_EMOJIS_UPDATE",
        GuildStickersUpdate = "GUILD_STICKERS_UPDATE",
        GuildIntegrationsUpdate = "GUILD_INTEGRATIONS_UPDATE",
        GuildMemberAdd = "GUILD_MEMBER_ADD",
        GuildMemberRemove = "GUILD_MEMBER_REMOVE",
        GuildMemberUpdate = "GUILD_MEMBER_UPDATE",
        GuildMembersChunk = "GUILD_MEMBERS_CHUNK",
        GuildRoleCreate = "GUILD_ROLE_CREATE",
        GuildRoleUpdate = "GUILD_ROLE_UPDATE",
        GuildRoleDelete = "GUILD_ROLE_DELETE",
        GuildScheduledEventCreate = "GUILD_SCHEDULED_EVENT_CREATE",
        GuildScheduledEventUpdate = "GUILD_SCHEDULED_EVENT_UPDATE",
        GuildScheduledEventDelete = "GUILD_SCHEDULED_EVENT_DELETE",
        GuildScheduledEventUserAdd = "GUILD_SCHEDULED_EVENT_USER_ADD",
        GuildScheduledEventUserRemove = "GUILD_SCHEDULED_EVENT_USER_REMOVE",
        GuildSoundboardSoundCreate = "GUILD_SOUNDBOARD_SOUND_CREATE",
        GuildSoundboardSoundUpdate = "GUILD_SOUNDBOARD_SOUND_UPDATE",
        GuildSoundboardSoundDelete = "GUILD_SOUNDBOARD_SOUND_DELETE",
        /// Only in the official docs.
        GuildSoundboardSoundsUpdate = "GUILD_SOUNDBOARD_SOUNDS_UPDATE",
        /// Only in the official docs.
        SoundboardSounds = "SOUNDBOARD_SOUNDS",
        IntegrationCreate = "INTEGRATION_CREATE",
        IntegrationUpdate = "INTEGRATION_UPDATE",
        IntegrationDelete = "INTEGRATION_DELETE",
        InteractionCreate = "INTERACTION_CREATE",
        InviteCreate = "INVITE_CREATE",
        InviteDelete = "INVITE_DELETE",
        MessageCreate = "MESSAGE_CREATE",
        MessageUpdate = "MESSAGE_UPDATE",
        MessageDelete = "MESSAGE_DELETE",
        MessageDeleteBulk = "MESSAGE_DELETE_BULK",
        MessageReactionAdd = "MESSAGE_REACTION_ADD",
        MessageReactionRemove = "MESSAGE_REACTION_REMOVE",
        MessageReactionRemoveAll = "MESSAGE_REACTION_REMOVE_ALL",
        MessageReactionRemoveEmoji = "MESSAGE_REACTION_REMOVE_EMOJI",
        /// Only in the official docs.
        MessagePollVoteAdd = "MESSAGE_POLL_VOTE_ADD",
        /// Only in the official docs.
        MessagePollVoteRemove = "MESSAGE_POLL_VOTE_REMOVE",
        PresenceUpdate = "PRESENCE_UPDATE",
        StageInstanceCreate = "STAGE_INSTANCE_CREATE",
        StageInstanceUpdate = "STAGE_INSTANCE_UPDATE",
        StageInstanceDelete = "STAGE_INSTANCE_DELETE",
        /// Only in the official docs.
        SubscriptionCreate = "SUBSCRIPTION_CREATE",
        /// Only in the official docs.
        SubscriptionUpdate = "SUBSCRIPTION_UPDATE",
        /// Only in the official docs.
        SubscriptionDelete = "SUBSCRIPTION_DELETE",
        TypingStart = "TYPING_START",
        UserUpdate = "USER_UPDATE",
        /// Only in the official docs.
        VoiceChannelEffectSend = "VOICE_CHANNEL_EFFECT_SEND",
        /// Only in the official docs.
        VoiceChannelStartTimeUpdate = "VOICE_CHANNEL_START_TIME_UPDATE",
        VoiceChannelStatusUpdate = "VOICE_CHANNEL_STATUS_UPDATE",
        VoiceStateUpdate = "VOICE_STATE_UPDATE",
        VoiceServerUpdate = "VOICE_SERVER_UPDATE",
        WebhooksUpdate = "WEBHOOKS_UPDATE",
        /// Only in the `OpenAPI` spec (a Webhook Events name; not delivered over the Gateway).
        LobbyMessageCreate = "LOBBY_MESSAGE_CREATE",
        /// Only in the `OpenAPI` spec (a Webhook Events name; not delivered over the Gateway).
        LobbyMessageUpdate = "LOBBY_MESSAGE_UPDATE",
        /// Only in the `OpenAPI` spec (a Webhook Events name; not delivered over the Gateway).
        LobbyMessageDelete = "LOBBY_MESSAGE_DELETE",
        /// Only in the `OpenAPI` spec (a Webhook Events name; not delivered over the Gateway).
        GameDirectMessageCreate = "GAME_DIRECT_MESSAGE_CREATE",
        /// Only in the `OpenAPI` spec (a Webhook Events name; not delivered over the Gateway).
        GameDirectMessageUpdate = "GAME_DIRECT_MESSAGE_UPDATE",
        /// Only in the `OpenAPI` spec (a Webhook Events name; not delivered over the Gateway).
        GameDirectMessageDelete = "GAME_DIRECT_MESSAGE_DELETE",
        /// Only in the `OpenAPI` spec (a Webhook Events name; not delivered over the Gateway).
        ApplicationAuthorized = "APPLICATION_AUTHORIZED",
        /// Only in the `OpenAPI` spec (a Webhook Events name; not delivered over the Gateway).
        ApplicationDeauthorized = "APPLICATION_DEAUTHORIZED",
        /// Only in the `OpenAPI` spec (a Webhook Events name; not delivered over the Gateway).
        QuestUserEnrollment = "QUEST_USER_ENROLLMENT",
    }
}

/// Event names only in the `OpenAPI` spec's `ActionTypes`, not delivered over the Gateway.
///
/// These are Webhook Events (events delivered over HTTP) names; their content types are in the official docs
/// (developers/events/webhook-events.mdx). In [`DispatchEvent`] they become [`DispatchEvent::Unknown`]
/// (read those delivered over HTTP with [`WebhookEvent`](crate::WebhookEvent)).
pub const WEBHOOK_ONLY_EVENTS: &[&str] = &[
    "LOBBY_MESSAGE_CREATE",
    "LOBBY_MESSAGE_UPDATE",
    "LOBBY_MESSAGE_DELETE",
    "GAME_DIRECT_MESSAGE_CREATE",
    "GAME_DIRECT_MESSAGE_UPDATE",
    "GAME_DIRECT_MESSAGE_DELETE",
    "APPLICATION_AUTHORIZED",
    "APPLICATION_DEAUTHORIZED",
    "QUEST_USER_ENROLLMENT",
];

/// Builds [`DispatchEvent`] from the content type of each event name.
///
/// Variant names match the variants of [`DispatchEventName`] (so the variant can be chosen by name).
macro_rules! dispatch_events {
    ($( $(#[$meta:meta])* $variant:ident($ty:ty), )*) => {
        /// A typed Dispatch (op 0) event.
        ///
        /// Built from the event name (`t`) and contents (`d`) with [`DispatchEvent::from_value`] /
        /// [`DispatchEvent::from_json`]. Unknown event names (and [`WEBHOOK_ONLY_EVENTS`]) become
        /// [`DispatchEvent::Unknown`].
        #[derive(Debug, Clone, PartialEq)]
        #[non_exhaustive]
        pub enum DispatchEvent {
            $( $(#[$meta])* $variant($ty), )*
            /// `RESUMED`. Resume finished (missed events have arrived before this).
            Resumed,
            /// An event not typed yet. Holds the name and contents as-is.
            Unknown {
                name: String,
                data: Value,
            },
        }

        impl DispatchEvent {
            /// Builds one from the event name and the contents as a JSON value.
            ///
            /// Returns [`DispatchEvent::Unknown`] for an unknown event name. For a known event name,
            /// returns an error if the contents do not match the type.
            pub fn from_value(name: &str, data: Value) -> serde_json::Result<Self> {
                Self::decode(name, Data::Value(data))
            }

            /// Builds one from the event name and the contents as a JSON string.
            pub fn from_json(name: &str, data: &str) -> serde_json::Result<Self> {
                Self::decode(name, Data::Str(data))
            }

            fn decode(name: &str, data: Data<'_>) -> serde_json::Result<Self> {
                Ok(match DispatchEventName::from(name) {
                    $( DispatchEventName::$variant => Self::$variant(data.decode()?), )*
                    DispatchEventName::Resumed => Self::Resumed,
                    _ => Self::Unknown {
                        name: name.to_owned(),
                        data: data.decode()?,
                    },
                })
            }

            /// Returns the event name.
            #[must_use]
            pub fn name(&self) -> DispatchEventName {
                match self {
                    $( Self::$variant(_) => DispatchEventName::$variant, )*
                    Self::Resumed => DispatchEventName::Resumed,
                    Self::Unknown { name, .. } => DispatchEventName::from(name.as_str()),
                }
            }
        }
    };
}

dispatch_events! {
    /// `READY`. Identify succeeded.
    Ready(Box<Ready>),
    /// `RATE_LIMITED`. Something sent hit the rate limit.
    RateLimited(RateLimited),
    /// `APPLICATION_COMMAND_PERMISSIONS_UPDATE`. Command permissions changed.
    ApplicationCommandPermissionsUpdate(Box<GuildCommandPermissions>),
    /// `AUTO_MODERATION_RULE_CREATE` (requires the `MANAGE_GUILD` permission).
    AutoModerationRuleCreate(Box<AutoModerationRule>),
    /// `AUTO_MODERATION_RULE_UPDATE`.
    AutoModerationRuleUpdate(Box<AutoModerationRule>),
    /// `AUTO_MODERATION_RULE_DELETE`.
    AutoModerationRuleDelete(Box<AutoModerationRule>),
    /// `AUTO_MODERATION_ACTION_EXECUTION`. A rule was triggered and an action was taken.
    AutoModerationActionExecution(Box<AutoModerationActionExecution>),
    /// `CHANNEL_CREATE`.
    ChannelCreate(Box<Channel>),
    /// `CHANNEL_UPDATE` (not sent when only `last_message_id` changes).
    ChannelUpdate(Box<Channel>),
    /// `CHANNEL_DELETE`.
    ChannelDelete(Box<Channel>),
    /// `CHANNEL_INFO` (the reply to op 43 Request Channel Info).
    ChannelInfo(ChannelInfo),
    /// `CHANNEL_PINS_UPDATE`.
    ChannelPinsUpdate(ChannelPinsUpdate),
    /// `THREAD_CREATE`. Includes `newly_created` when created, and `member` when the bot is added to a
    /// private thread.
    ThreadCreate(Box<Channel>),
    /// `THREAD_UPDATE`.
    ThreadUpdate(Box<Channel>),
    /// `THREAD_DELETE` (only `id`, `guild_id`, `parent_id`, and `type`).
    ThreadDelete(Box<Channel>),
    /// `THREAD_LIST_SYNC`.
    ThreadListSync(ThreadListSync),
    /// `THREAD_MEMBER_UPDATE`. The bot's own thread member info changed (includes `guild_id`).
    ThreadMemberUpdate(Box<ThreadMember>),
    /// `THREAD_MEMBERS_UPDATE`.
    ThreadMembersUpdate(ThreadMembersUpdate),
    /// `ENTITLEMENT_CREATE`.
    EntitlementCreate(Box<Entitlement>),
    /// `ENTITLEMENT_UPDATE`.
    EntitlementUpdate(Box<Entitlement>),
    /// `ENTITLEMENT_DELETE`.
    EntitlementDelete(Box<Entitlement>),
    /// `GUILD_CREATE`.
    GuildCreate(GuildCreate),
    /// `GUILD_UPDATE`.
    GuildUpdate(Box<Guild>),
    /// `GUILD_DELETE`. If `unavailable` is `false`, the bot left or was removed.
    GuildDelete(UnavailableGuild),
    /// `GUILD_AUDIT_LOG_ENTRY_CREATE` (includes `guild_id`).
    GuildAuditLogEntryCreate(Box<AuditLogEntry>),
    /// `GUILD_BAN_ADD`.
    GuildBanAdd(Box<GuildUser>),
    /// `GUILD_BAN_REMOVE`.
    GuildBanRemove(Box<GuildUser>),
    /// `GUILD_EMOJIS_UPDATE`.
    GuildEmojisUpdate(GuildEmojisUpdate),
    /// `GUILD_STICKERS_UPDATE`.
    GuildStickersUpdate(GuildStickersUpdate),
    /// `GUILD_INTEGRATIONS_UPDATE`.
    GuildIntegrationsUpdate(GuildIntegrationsUpdate),
    /// `GUILD_MEMBER_ADD` (includes `guild_id`).
    GuildMemberAdd(Box<Member>),
    /// `GUILD_MEMBER_REMOVE`.
    GuildMemberRemove(Box<GuildUser>),
    /// `GUILD_MEMBER_UPDATE` (includes `guild_id` and `user`).
    GuildMemberUpdate(Box<Member>),
    /// `GUILD_MEMBERS_CHUNK` (the reply to op 8 Request Guild Members).
    GuildMembersChunk(Box<GuildMembersChunk>),
    /// `GUILD_ROLE_CREATE`.
    GuildRoleCreate(Box<GuildRole>),
    /// `GUILD_ROLE_UPDATE`.
    GuildRoleUpdate(Box<GuildRole>),
    /// `GUILD_ROLE_DELETE`.
    GuildRoleDelete(GuildRoleDelete),
    /// `GUILD_SCHEDULED_EVENT_CREATE`.
    GuildScheduledEventCreate(Box<ScheduledEvent>),
    /// `GUILD_SCHEDULED_EVENT_UPDATE`.
    GuildScheduledEventUpdate(Box<ScheduledEvent>),
    /// `GUILD_SCHEDULED_EVENT_DELETE`.
    GuildScheduledEventDelete(Box<ScheduledEvent>),
    /// `GUILD_SCHEDULED_EVENT_USER_ADD`.
    GuildScheduledEventUserAdd(GuildScheduledEventUser),
    /// `GUILD_SCHEDULED_EVENT_USER_REMOVE`.
    GuildScheduledEventUserRemove(GuildScheduledEventUser),
    /// `GUILD_SOUNDBOARD_SOUND_CREATE`.
    GuildSoundboardSoundCreate(Box<SoundboardSound>),
    /// `GUILD_SOUNDBOARD_SOUND_UPDATE`.
    GuildSoundboardSoundUpdate(Box<SoundboardSound>),
    /// `GUILD_SOUNDBOARD_SOUND_DELETE`.
    GuildSoundboardSoundDelete(GuildSoundboardSoundDelete),
    /// `GUILD_SOUNDBOARD_SOUNDS_UPDATE`.
    GuildSoundboardSoundsUpdate(GuildSoundboardSounds),
    /// `SOUNDBOARD_SOUNDS` (the reply to op 31 Request Soundboard Sounds).
    SoundboardSounds(GuildSoundboardSounds),
    /// `INTEGRATION_CREATE` (includes `guild_id`; no `user`).
    IntegrationCreate(Box<Integration>),
    /// `INTEGRATION_UPDATE` (includes `guild_id`; no `user`).
    IntegrationUpdate(Box<Integration>),
    /// `INTEGRATION_DELETE`.
    IntegrationDelete(IntegrationDelete),
    /// `INTERACTION_CREATE`.
    InteractionCreate(Box<Interaction>),
    /// `INVITE_CREATE`.
    InviteCreate(Box<InviteCreate>),
    /// `INVITE_DELETE`.
    InviteDelete(InviteDelete),
    /// `MESSAGE_CREATE` (includes `guild_id`, `member`, and so on).
    MessageCreate(Box<Message>),
    /// `MESSAGE_UPDATE` (includes the same fields as `MESSAGE_CREATE`; `tts` is always `false`).
    MessageUpdate(Box<Message>),
    /// `MESSAGE_DELETE`.
    MessageDelete(MessageDelete),
    /// `MESSAGE_DELETE_BULK`.
    MessageDeleteBulk(MessageDeleteBulk),
    /// `MESSAGE_REACTION_ADD`.
    MessageReactionAdd(Box<MessageReaction>),
    /// `MESSAGE_REACTION_REMOVE`.
    MessageReactionRemove(Box<MessageReaction>),
    /// `MESSAGE_REACTION_REMOVE_ALL`.
    MessageReactionRemoveAll(MessageReactionRemoveAll),
    /// `MESSAGE_REACTION_REMOVE_EMOJI`.
    MessageReactionRemoveEmoji(MessageReactionRemoveEmoji),
    /// `MESSAGE_POLL_VOTE_ADD`.
    MessagePollVoteAdd(MessagePollVote),
    /// `MESSAGE_POLL_VOTE_REMOVE`.
    MessagePollVoteRemove(MessagePollVote),
    /// `PRESENCE_UPDATE` (requires the `GUILD_PRESENCES` intent).
    PresenceUpdate(Box<Presence>),
    /// `STAGE_INSTANCE_CREATE`.
    StageInstanceCreate(Box<StageInstance>),
    /// `STAGE_INSTANCE_UPDATE`.
    StageInstanceUpdate(Box<StageInstance>),
    /// `STAGE_INSTANCE_DELETE`.
    StageInstanceDelete(Box<StageInstance>),
    /// `SUBSCRIPTION_CREATE`.
    SubscriptionCreate(Box<Subscription>),
    /// `SUBSCRIPTION_UPDATE`.
    SubscriptionUpdate(Box<Subscription>),
    /// `SUBSCRIPTION_DELETE`.
    SubscriptionDelete(Box<Subscription>),
    /// `TYPING_START`.
    TypingStart(Box<TypingStart>),
    /// `USER_UPDATE`. The current user's (the bot's) info changed.
    UserUpdate(Box<User>),
    /// `VOICE_CHANNEL_EFFECT_SEND`.
    VoiceChannelEffectSend(Box<VoiceChannelEffectSend>),
    /// `VOICE_CHANNEL_START_TIME_UPDATE` (no `status`).
    VoiceChannelStartTimeUpdate(VoiceChannelInfo),
    /// `VOICE_CHANNEL_STATUS_UPDATE` (no `voice_start_time`).
    VoiceChannelStatusUpdate(VoiceChannelInfo),
    /// `VOICE_STATE_UPDATE`.
    VoiceStateUpdate(Box<VoiceState>),
    /// `VOICE_SERVER_UPDATE`.
    VoiceServerUpdate(VoiceServerUpdate),
    /// `WEBHOOKS_UPDATE`.
    WebhooksUpdate(WebhooksUpdate),
}

impl Known for DispatchEvent {
    fn is_known(&self) -> bool {
        !matches!(self, Self::Unknown { .. })
    }
}

/// The contents as JSON (a value or a string).
enum Data<'a> {
    Value(Value),
    Str(&'a str),
}

impl Data<'_> {
    fn decode<T: DeserializeOwned>(self) -> serde_json::Result<T> {
        match self {
            Data::Value(v) => serde_json::from_value(v),
            Data::Str(s) => serde_json::from_str(s),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn has_a_type_for_every_gateway_event_name() {
        // A known event name makes it try to read the contents (it does not become Unknown).
        // The contents are null, so typed events fail to read and error out instead of becoming Unknown.
        // If an event name is added but not added to DispatchEvent, it becomes Unknown here and is caught
        for &name in DispatchEventName::VALUES {
            let result = DispatchEvent::from_value(name, Value::Null);
            let unknown = matches!(result, Ok(DispatchEvent::Unknown { .. }));
            assert_eq!(
                unknown,
                WEBHOOK_ONLY_EVENTS.contains(&name),
                "{name}: {result:?}"
            );
        }
        for name in WEBHOOK_ONLY_EVENTS {
            assert!(DispatchEventName::from(*name).is_known(), "{name}");
        }
    }

    #[test]
    fn round_trips_event_names() {
        let event =
            DispatchEvent::from_json("GUILD_ROLE_DELETE", r#"{"guild_id":"1","role_id":"2"}"#)
                .unwrap();
        assert_eq!(event.name(), DispatchEventName::GuildRoleDelete);
        assert!(event.is_known());
        let resumed = DispatchEvent::from_json("RESUMED", r#"{"_trace":["x"]}"#).unwrap();
        assert_eq!(resumed, DispatchEvent::Resumed);
        assert_eq!(resumed.name(), DispatchEventName::Resumed);
    }

    #[test]
    fn keeps_unknown_events() {
        let event = DispatchEvent::from_json("SOMETHING_NEW", r#"{"a":1}"#).unwrap();
        assert_eq!(
            event,
            DispatchEvent::Unknown {
                name: "SOMETHING_NEW".into(),
                data: serde_json::json!({"a": 1}),
            }
        );
        assert_eq!(
            event.name(),
            DispatchEventName::Unknown("SOMETHING_NEW".into())
        );
        assert!(!event.is_known());
    }

    #[test]
    fn rejects_known_events_with_wrong_data() {
        assert!(DispatchEvent::from_json("MESSAGE_DELETE", r#"{"id":"1"}"#).is_err());
    }
}
