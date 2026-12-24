//! Dispatch (op 0) のイベント名と、イベント名で中身を振り分ける [`DispatchEvent`]。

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
    /// Gateway の Dispatch (op 0) のイベント名 (`t`)。
    ///
    /// 値は公式の仕様 (`ActionTypes`) と公式ドキュメント
    /// (developers/events/gateway-events.mdx の Receive Events) を合わせたもの。
    /// 仕様の `ActionTypes` はどこからも参照されていない (イベントの中身の型は仕様にない)。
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
        /// 公式ドキュメントにだけある。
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
        /// 公式ドキュメントにだけある。
        GuildSoundboardSoundsUpdate = "GUILD_SOUNDBOARD_SOUNDS_UPDATE",
        /// 公式ドキュメントにだけある。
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
        /// 公式ドキュメントにだけある。
        MessagePollVoteAdd = "MESSAGE_POLL_VOTE_ADD",
        /// 公式ドキュメントにだけある。
        MessagePollVoteRemove = "MESSAGE_POLL_VOTE_REMOVE",
        PresenceUpdate = "PRESENCE_UPDATE",
        StageInstanceCreate = "STAGE_INSTANCE_CREATE",
        StageInstanceUpdate = "STAGE_INSTANCE_UPDATE",
        StageInstanceDelete = "STAGE_INSTANCE_DELETE",
        /// 公式ドキュメントにだけある。
        SubscriptionCreate = "SUBSCRIPTION_CREATE",
        /// 公式ドキュメントにだけある。
        SubscriptionUpdate = "SUBSCRIPTION_UPDATE",
        /// 公式ドキュメントにだけある。
        SubscriptionDelete = "SUBSCRIPTION_DELETE",
        TypingStart = "TYPING_START",
        UserUpdate = "USER_UPDATE",
        /// 公式ドキュメントにだけある。
        VoiceChannelEffectSend = "VOICE_CHANNEL_EFFECT_SEND",
        /// 公式ドキュメントにだけある。
        VoiceChannelStartTimeUpdate = "VOICE_CHANNEL_START_TIME_UPDATE",
        VoiceChannelStatusUpdate = "VOICE_CHANNEL_STATUS_UPDATE",
        VoiceStateUpdate = "VOICE_STATE_UPDATE",
        VoiceServerUpdate = "VOICE_SERVER_UPDATE",
        WebhooksUpdate = "WEBHOOKS_UPDATE",
        /// 仕様にだけある (Webhook Events の名前。Gateway では届かない)。
        LobbyMessageCreate = "LOBBY_MESSAGE_CREATE",
        /// 仕様にだけある (Webhook Events の名前。Gateway では届かない)。
        LobbyMessageUpdate = "LOBBY_MESSAGE_UPDATE",
        /// 仕様にだけある (Webhook Events の名前。Gateway では届かない)。
        LobbyMessageDelete = "LOBBY_MESSAGE_DELETE",
        /// 仕様にだけある (Webhook Events の名前。Gateway では届かない)。
        GameDirectMessageCreate = "GAME_DIRECT_MESSAGE_CREATE",
        /// 仕様にだけある (Webhook Events の名前。Gateway では届かない)。
        GameDirectMessageUpdate = "GAME_DIRECT_MESSAGE_UPDATE",
        /// 仕様にだけある (Webhook Events の名前。Gateway では届かない)。
        GameDirectMessageDelete = "GAME_DIRECT_MESSAGE_DELETE",
        /// 仕様にだけある (Webhook Events の名前。Gateway では届かない)。
        ApplicationAuthorized = "APPLICATION_AUTHORIZED",
        /// 仕様にだけある (Webhook Events の名前。Gateway では届かない)。
        ApplicationDeauthorized = "APPLICATION_DEAUTHORIZED",
        /// 仕様にだけある (Webhook Events の名前。Gateway では届かない)。
        QuestUserEnrollment = "QUEST_USER_ENROLLMENT",
    }
}

/// 公式の仕様の `ActionTypes` にだけあり、Gateway では届かないイベント名。
///
/// Webhook Events (HTTP で届くイベント) の名前で、中身の型は公式ドキュメント
/// (developers/events/webhook-events.mdx) にある。[`DispatchEvent`] では [`DispatchEvent::Unknown`] になる
/// (HTTP で届いたものは [`WebhookEvent`](crate::WebhookEvent) で読む)。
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

/// イベント名ごとの中身の型から [`DispatchEvent`] を作る。
///
/// 変種の名前は [`DispatchEventName`] の変種と同じにする (名前から変種を選ぶため)。
macro_rules! dispatch_events {
    ($( $(#[$meta:meta])* $variant:ident($ty:ty), )*) => {
        /// 型の付いた Dispatch (op 0) イベント。
        ///
        /// [`DispatchEvent::from_value`] / [`DispatchEvent::from_json`] で、イベント名 (`t`) と
        /// 中身 (`d`) から作る。知らないイベント名 (と [`WEBHOOK_ONLY_EVENTS`]) は
        /// [`DispatchEvent::Unknown`] になる。
        #[derive(Debug, Clone, PartialEq)]
        #[non_exhaustive]
        pub enum DispatchEvent {
            $( $(#[$meta])* $variant($ty), )*
            /// `RESUMED`。Resume が終わった (取りこぼしたイベントはこの前に届いている)。
            Resumed,
            /// まだ型を付けていないイベント。名前と中身をそのまま持つ。
            Unknown {
                name: String,
                data: Value,
            },
        }

        impl DispatchEvent {
            /// イベント名と、中身の JSON の値から作る。
            ///
            /// 知らないイベント名なら [`DispatchEvent::Unknown`]。知っているイベント名で
            /// 中身が型に合わなければエラー。
            pub fn from_value(name: &str, data: Value) -> serde_json::Result<Self> {
                Self::decode(name, Data::Value(data))
            }

            /// イベント名と、中身の JSON の文字列から作る。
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

            /// イベント名。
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
    /// `READY`。Identify が通った。
    Ready(Box<Ready>),
    /// `RATE_LIMITED`。送ったものが送信制限にかかった。
    RateLimited(RateLimited),
    /// `APPLICATION_COMMAND_PERMISSIONS_UPDATE`。コマンドの権限が変わった。
    ApplicationCommandPermissionsUpdate(Box<GuildCommandPermissions>),
    /// `AUTO_MODERATION_RULE_CREATE` (`MANAGE_GUILD` の権限が要る)。
    AutoModerationRuleCreate(Box<AutoModerationRule>),
    /// `AUTO_MODERATION_RULE_UPDATE`。
    AutoModerationRuleUpdate(Box<AutoModerationRule>),
    /// `AUTO_MODERATION_RULE_DELETE`。
    AutoModerationRuleDelete(Box<AutoModerationRule>),
    /// `AUTO_MODERATION_ACTION_EXECUTION`。ルールが働いて処置をした。
    AutoModerationActionExecution(Box<AutoModerationActionExecution>),
    /// `CHANNEL_CREATE`。
    ChannelCreate(Box<Channel>),
    /// `CHANNEL_UPDATE` (`last_message_id` が変わっただけでは届かない)。
    ChannelUpdate(Box<Channel>),
    /// `CHANNEL_DELETE`。
    ChannelDelete(Box<Channel>),
    /// `CHANNEL_INFO` (op 43 Request Channel Info の返事)。
    ChannelInfo(ChannelInfo),
    /// `CHANNEL_PINS_UPDATE`。
    ChannelPinsUpdate(ChannelPinsUpdate),
    /// `THREAD_CREATE`。作られたときは `newly_created`、非公開のスレッドに入れられたときは
    /// `member` が入る。
    ThreadCreate(Box<Channel>),
    /// `THREAD_UPDATE`。
    ThreadUpdate(Box<Channel>),
    /// `THREAD_DELETE` (`id`, `guild_id`, `parent_id`, `type` だけ)。
    ThreadDelete(Box<Channel>),
    /// `THREAD_LIST_SYNC`。
    ThreadListSync(ThreadListSync),
    /// `THREAD_MEMBER_UPDATE`。自分のスレッドのメンバー情報が変わった (`guild_id` が入る)。
    ThreadMemberUpdate(Box<ThreadMember>),
    /// `THREAD_MEMBERS_UPDATE`。
    ThreadMembersUpdate(ThreadMembersUpdate),
    /// `ENTITLEMENT_CREATE`。
    EntitlementCreate(Box<Entitlement>),
    /// `ENTITLEMENT_UPDATE`。
    EntitlementUpdate(Box<Entitlement>),
    /// `ENTITLEMENT_DELETE`。
    EntitlementDelete(Box<Entitlement>),
    /// `GUILD_CREATE`。
    GuildCreate(GuildCreate),
    /// `GUILD_UPDATE`。
    GuildUpdate(Box<Guild>),
    /// `GUILD_DELETE`。`unavailable` が `false` なら、抜けた・追い出された。
    GuildDelete(UnavailableGuild),
    /// `GUILD_AUDIT_LOG_ENTRY_CREATE` (`guild_id` が入る)。
    GuildAuditLogEntryCreate(Box<AuditLogEntry>),
    /// `GUILD_BAN_ADD`。
    GuildBanAdd(Box<GuildUser>),
    /// `GUILD_BAN_REMOVE`。
    GuildBanRemove(Box<GuildUser>),
    /// `GUILD_EMOJIS_UPDATE`。
    GuildEmojisUpdate(GuildEmojisUpdate),
    /// `GUILD_STICKERS_UPDATE`。
    GuildStickersUpdate(GuildStickersUpdate),
    /// `GUILD_INTEGRATIONS_UPDATE`。
    GuildIntegrationsUpdate(GuildIntegrationsUpdate),
    /// `GUILD_MEMBER_ADD` (`guild_id` が入る)。
    GuildMemberAdd(Box<Member>),
    /// `GUILD_MEMBER_REMOVE`。
    GuildMemberRemove(Box<GuildUser>),
    /// `GUILD_MEMBER_UPDATE` (`guild_id` と `user` が入る)。
    GuildMemberUpdate(Box<Member>),
    /// `GUILD_MEMBERS_CHUNK` (op 8 Request Guild Members の返事)。
    GuildMembersChunk(Box<GuildMembersChunk>),
    /// `GUILD_ROLE_CREATE`。
    GuildRoleCreate(Box<GuildRole>),
    /// `GUILD_ROLE_UPDATE`。
    GuildRoleUpdate(Box<GuildRole>),
    /// `GUILD_ROLE_DELETE`。
    GuildRoleDelete(GuildRoleDelete),
    /// `GUILD_SCHEDULED_EVENT_CREATE`。
    GuildScheduledEventCreate(Box<ScheduledEvent>),
    /// `GUILD_SCHEDULED_EVENT_UPDATE`。
    GuildScheduledEventUpdate(Box<ScheduledEvent>),
    /// `GUILD_SCHEDULED_EVENT_DELETE`。
    GuildScheduledEventDelete(Box<ScheduledEvent>),
    /// `GUILD_SCHEDULED_EVENT_USER_ADD`。
    GuildScheduledEventUserAdd(GuildScheduledEventUser),
    /// `GUILD_SCHEDULED_EVENT_USER_REMOVE`。
    GuildScheduledEventUserRemove(GuildScheduledEventUser),
    /// `GUILD_SOUNDBOARD_SOUND_CREATE`。
    GuildSoundboardSoundCreate(Box<SoundboardSound>),
    /// `GUILD_SOUNDBOARD_SOUND_UPDATE`。
    GuildSoundboardSoundUpdate(Box<SoundboardSound>),
    /// `GUILD_SOUNDBOARD_SOUND_DELETE`。
    GuildSoundboardSoundDelete(GuildSoundboardSoundDelete),
    /// `GUILD_SOUNDBOARD_SOUNDS_UPDATE`。
    GuildSoundboardSoundsUpdate(GuildSoundboardSounds),
    /// `SOUNDBOARD_SOUNDS` (op 31 Request Soundboard Sounds の返事)。
    SoundboardSounds(GuildSoundboardSounds),
    /// `INTEGRATION_CREATE` (`guild_id` が入り、`user` はない)。
    IntegrationCreate(Box<Integration>),
    /// `INTEGRATION_UPDATE` (`guild_id` が入り、`user` はない)。
    IntegrationUpdate(Box<Integration>),
    /// `INTEGRATION_DELETE`。
    IntegrationDelete(IntegrationDelete),
    /// `INTERACTION_CREATE`。
    InteractionCreate(Box<Interaction>),
    /// `INVITE_CREATE`。
    InviteCreate(Box<InviteCreate>),
    /// `INVITE_DELETE`。
    InviteDelete(InviteDelete),
    /// `MESSAGE_CREATE` (`guild_id`, `member` などが入る)。
    MessageCreate(Box<Message>),
    /// `MESSAGE_UPDATE` (`MESSAGE_CREATE` と同じ項目が入る。`tts` はいつも `false`)。
    MessageUpdate(Box<Message>),
    /// `MESSAGE_DELETE`。
    MessageDelete(MessageDelete),
    /// `MESSAGE_DELETE_BULK`。
    MessageDeleteBulk(MessageDeleteBulk),
    /// `MESSAGE_REACTION_ADD`。
    MessageReactionAdd(Box<MessageReaction>),
    /// `MESSAGE_REACTION_REMOVE`。
    MessageReactionRemove(Box<MessageReaction>),
    /// `MESSAGE_REACTION_REMOVE_ALL`。
    MessageReactionRemoveAll(MessageReactionRemoveAll),
    /// `MESSAGE_REACTION_REMOVE_EMOJI`。
    MessageReactionRemoveEmoji(MessageReactionRemoveEmoji),
    /// `MESSAGE_POLL_VOTE_ADD`。
    MessagePollVoteAdd(MessagePollVote),
    /// `MESSAGE_POLL_VOTE_REMOVE`。
    MessagePollVoteRemove(MessagePollVote),
    /// `PRESENCE_UPDATE` (`GUILD_PRESENCES` Intent が要る)。
    PresenceUpdate(Box<Presence>),
    /// `STAGE_INSTANCE_CREATE`。
    StageInstanceCreate(Box<StageInstance>),
    /// `STAGE_INSTANCE_UPDATE`。
    StageInstanceUpdate(Box<StageInstance>),
    /// `STAGE_INSTANCE_DELETE`。
    StageInstanceDelete(Box<StageInstance>),
    /// `SUBSCRIPTION_CREATE`。
    SubscriptionCreate(Box<Subscription>),
    /// `SUBSCRIPTION_UPDATE`。
    SubscriptionUpdate(Box<Subscription>),
    /// `SUBSCRIPTION_DELETE`。
    SubscriptionDelete(Box<Subscription>),
    /// `TYPING_START`。
    TypingStart(Box<TypingStart>),
    /// `USER_UPDATE`。自分 (bot) の情報が変わった。
    UserUpdate(Box<User>),
    /// `VOICE_CHANNEL_EFFECT_SEND`。
    VoiceChannelEffectSend(Box<VoiceChannelEffectSend>),
    /// `VOICE_CHANNEL_START_TIME_UPDATE` (`status` はない)。
    VoiceChannelStartTimeUpdate(VoiceChannelInfo),
    /// `VOICE_CHANNEL_STATUS_UPDATE` (`voice_start_time` はない)。
    VoiceChannelStatusUpdate(VoiceChannelInfo),
    /// `VOICE_STATE_UPDATE`。
    VoiceStateUpdate(Box<VoiceState>),
    /// `VOICE_SERVER_UPDATE`。
    VoiceServerUpdate(VoiceServerUpdate),
    /// `WEBHOOKS_UPDATE`。
    WebhooksUpdate(WebhooksUpdate),
}

impl Known for DispatchEvent {
    fn is_known(&self) -> bool {
        !matches!(self, Self::Unknown { .. })
    }
}

/// 中身の JSON (値か文字列)。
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
        // 知っているイベント名は、中身を読もうとする (Unknown にならない)。
        // 中身が null なので、型のあるイベントは読めずにエラーになり、Unknown にはならない。
        // イベント名を足して DispatchEvent に足し忘れると、ここで Unknown になって分かる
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
