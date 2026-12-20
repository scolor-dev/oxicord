use serde::{Deserialize, Serialize};

/// `GET /gateway` の結果。認証なしで取れる接続先。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Gateway {
    /// 接続先 (`wss://...`)。
    pub url: String,
}

/// `GET /gateway/bot` の結果。Gateway への接続に使う。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GatewayBot {
    /// 接続先 (`wss://...`)。クエリ (v, encoding) は含まない。
    pub url: String,
    /// 推奨のシャード数。
    pub shards: u32,
    pub session_start_limit: SessionStartLimit,
}

/// Identify (新しいセッションの開始) の回数制限。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SessionStartLimit {
    /// 期間中に許される回数。
    pub total: u32,
    /// 残り回数。
    pub remaining: u32,
    /// 回数が戻るまでのミリ秒。
    pub reset_after: u64,
    /// 5 秒あたりに同時に Identify できる数。
    pub max_concurrency: u32,
}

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
        /// 仕様にだけある。
        LobbyMessageCreate = "LOBBY_MESSAGE_CREATE",
        /// 仕様にだけある。
        LobbyMessageUpdate = "LOBBY_MESSAGE_UPDATE",
        /// 仕様にだけある。
        LobbyMessageDelete = "LOBBY_MESSAGE_DELETE",
        /// 仕様にだけある。
        GameDirectMessageCreate = "GAME_DIRECT_MESSAGE_CREATE",
        /// 仕様にだけある。
        GameDirectMessageUpdate = "GAME_DIRECT_MESSAGE_UPDATE",
        /// 仕様にだけある。
        GameDirectMessageDelete = "GAME_DIRECT_MESSAGE_DELETE",
        /// 仕様にだけある。
        ApplicationAuthorized = "APPLICATION_AUTHORIZED",
        /// 仕様にだけある。
        ApplicationDeauthorized = "APPLICATION_DEAUTHORIZED",
        /// 仕様にだけある。
        QuestUserEnrollment = "QUEST_USER_ENROLLMENT",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decodes_gateway_bot() {
        let bot: GatewayBot = serde_json::from_str(
            r#"{"url":"wss://gateway.discord.gg","shards":1,
                "session_start_limit":{"total":1000,"remaining":999,
                                       "reset_after":14400000,"max_concurrency":1}}"#,
        )
        .unwrap();
        assert_eq!(bot.url, "wss://gateway.discord.gg");
        assert_eq!(bot.shards, 1);
        let limit = bot.session_start_limit;
        assert_eq!(limit.total, 1000);
        assert_eq!(limit.remaining, 999);
        assert_eq!(limit.reset_after, 14_400_000);
        assert_eq!(limit.max_concurrency, 1);
    }

    #[test]
    fn rejects_gateway_bot_without_session_start_limit() {
        let result = serde_json::from_str::<GatewayBot>(r#"{"url":"wss://x","shards":1}"#);
        assert!(result.is_err());
    }
}
