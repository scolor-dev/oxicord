//! Area: core (users, Gateway, guilds, channels, members, roles, emojis, stickers, voice)

use oxicord_rest::endpoints::*;

use crate::registry::{DocsAuth, Registry};

pub fn register(r: &mut Registry) {
    users(r);
    r.op("get_gateway", |_| GetGateway);
    r.op("get_bot_gateway", |_| GetBotGateway);
    guilds(r);
    channels(r);
    members(r);
    roles(r);
    emojis(r);
    stickers(r);
    voice(r);
}

fn users(r: &mut Registry) {
    r.op("get_my_user", |_| GetMyUser);
    r.op("update_my_user", |s| UpdateMyUser::new(s.body()));
    r.op("get_user", |s| GetUser::new(s.path("user_id")));
    r.op("create_dm", |s| CreateDm::new(s.body()));
    r.op("list_my_connections", |_| ListMyConnections);
    r.op("list_my_guilds", |s| {
        ListMyGuilds::new()
            .before(s.query("before"))
            .after(s.query("after"))
            .limit(s.query("limit"))
            .shard(s.query("shard"))
            .with_counts(s.query("with_counts"))
    });
    r.op("leave_guild", |s| LeaveGuild::new(s.path("guild_id")));
    r.op("get_my_guild_member", |s| {
        GetMyGuildMember::new(s.path("guild_id"), s.token())
    });
}

fn guilds(r: &mut Registry) {
    r.op("get_guild", |s| {
        GetGuild::new(s.path("guild_id")).with_counts(s.query("with_counts"))
    });
    r.op("update_guild", |s| {
        UpdateGuild::new(s.path("guild_id"), s.body()).reason(s.reason())
    });
    r.op("get_guild_preview", |s| {
        GetGuildPreview::new(s.path("guild_id"))
    });
    r.op("get_guild_member_permissions", |s| {
        GetGuildMemberPermissions::new(s.path("guild_id"), s.path("user_id"))
    });
    r.op("get_guild_role_permissions", |s| {
        GetGuildRolePermissions::new(s.path("guild_id"), s.path("role_id"))
    });
}

fn channels(r: &mut Registry) {
    r.op("get_channel", |s| GetChannel::new(s.path("channel_id")));
    r.op("update_channel", |s| {
        UpdateChannel::new(s.path("channel_id"), s.body()).reason(s.reason())
    });
    r.op("delete_channel", |s| {
        DeleteChannel::new(s.path("channel_id")).reason(s.reason())
    });
    r.op("list_guild_channels", |s| {
        ListGuildChannels::new(s.path("guild_id"))
    });
    r.op("create_guild_channel", |s| {
        CreateGuildChannel::new(s.path("guild_id"), s.body()).reason(s.reason())
    });
    r.op("bulk_update_guild_channels", |s| {
        BulkUpdateGuildChannels::new(s.path("guild_id"), s.body()).reason(s.reason())
    });
    r.op("get_channel_member_permissions", |s| {
        GetChannelMemberPermissions::new(s.path("channel_id"), s.path("user_id"))
            .implicit(s.query("implicit"))
    });
    r.op("get_channel_role_permissions", |s| {
        GetChannelRolePermissions::new(s.path("channel_id"), s.path("role_id"))
            .implicit(s.query("implicit"))
    });
    r.op("set_channel_permission_overwrite", |s| {
        SetChannelPermissionOverwrite::new(s.path("channel_id"), s.path("overwrite_id"), s.body())
            .reason(s.reason())
    });
    r.op("delete_channel_permission_overwrite", |s| {
        DeleteChannelPermissionOverwrite::new(s.path("channel_id"), s.path("overwrite_id"))
            .reason(s.reason())
    });
    r.op("follow_channel", |s| {
        FollowChannel::new(s.path("channel_id"), s.body()).reason(s.reason())
    });
    r.op("trigger_typing_indicator", |s| {
        TriggerTypingIndicator::new(s.path("channel_id"))
    });
    r.op("add_group_dm_user", |s| {
        AddGroupDmUser::new(s.path("channel_id"), s.path("user_id"), s.body())
    });
    r.op("delete_group_dm_user", |s| {
        DeleteGroupDmUser::new(s.path("channel_id"), s.path("user_id"))
    });
    r.op("update_voice_channel_status", |s| {
        UpdateVoiceChannelStatus::new(s.path("channel_id"), s.body()).reason(s.reason())
    });
}

fn members(r: &mut Registry) {
    r.op("list_guild_members", |s| {
        ListGuildMembers::new(s.path("guild_id"))
            .limit(s.query("limit"))
            .after(s.query("after"))
    });
    r.op("search_guild_members", |s| {
        SearchGuildMembers::new(s.path("guild_id"), s.query::<String>("query"))
            .limit(s.query("limit"))
    });
    r.op("get_guild_member", |s| {
        GetGuildMember::new(s.path("guild_id"), s.path("user_id"))
    });
    r.op("add_guild_member", |s| {
        AddGuildMember::new(s.path("guild_id"), s.path("user_id"), s.body())
    });
    r.op("update_guild_member", |s| {
        UpdateGuildMember::new(s.path("guild_id"), s.path("user_id"), s.body()).reason(s.reason())
    });
    r.op("delete_guild_member", |s| {
        DeleteGuildMember::new(s.path("guild_id"), s.path("user_id")).reason(s.reason())
    });
    r.op("update_my_guild_member", |s| {
        UpdateMyGuildMember::new(s.path("guild_id"), s.body()).reason(s.reason())
    });
    // Not in the spec; only in guild.mdx (deprecated)
    #[expect(deprecated, reason = "the deprecated endpoint is still registered")]
    r.docs_only("PATCH /guilds/{}/members/@me/nick", DocsAuth::Bot, || {
        UpdateMyGuildMemberNick::new(oxicord_model::GuildId::new(1), Default::default())
            .reason("reason")
    });
    r.op("add_guild_member_role", |s| {
        AddGuildMemberRole::new(s.path("guild_id"), s.path("user_id"), s.path("role_id"))
            .reason(s.reason())
    });
    r.op("delete_guild_member_role", |s| {
        DeleteGuildMemberRole::new(s.path("guild_id"), s.path("user_id"), s.path("role_id"))
            .reason(s.reason())
    });
}

fn roles(r: &mut Registry) {
    r.op("list_guild_roles", |s| {
        ListGuildRoles::new(s.path("guild_id"))
    });
    r.op("create_guild_role", |s| {
        CreateGuildRole::new(s.path("guild_id"), s.body()).reason(s.reason())
    });
    r.op("bulk_update_guild_roles", |s| {
        BulkUpdateGuildRoles::new(s.path("guild_id"), s.body()).reason(s.reason())
    });
    r.op("guild_role_member_counts", |s| {
        GuildRoleMemberCounts::new(s.path("guild_id"))
    });
    r.op("get_guild_role", |s| {
        GetGuildRole::new(s.path("guild_id"), s.path("role_id"))
    });
    r.op("update_guild_role", |s| {
        UpdateGuildRole::new(s.path("guild_id"), s.path("role_id"), s.body()).reason(s.reason())
    });
    r.op("delete_guild_role", |s| {
        DeleteGuildRole::new(s.path("guild_id"), s.path("role_id")).reason(s.reason())
    });
}

fn emojis(r: &mut Registry) {
    r.op("list_guild_emojis", |s| {
        ListGuildEmojis::new(s.path("guild_id"))
    });
    r.op("create_guild_emoji", |s| {
        CreateGuildEmoji::new(s.path("guild_id"), s.body()).reason(s.reason())
    });
    r.op("get_guild_emoji", |s| {
        GetGuildEmoji::new(s.path("guild_id"), s.path("emoji_id"))
    });
    r.op("update_guild_emoji", |s| {
        UpdateGuildEmoji::new(s.path("guild_id"), s.path("emoji_id"), s.body()).reason(s.reason())
    });
    r.op("delete_guild_emoji", |s| {
        DeleteGuildEmoji::new(s.path("guild_id"), s.path("emoji_id")).reason(s.reason())
    });
}

fn stickers(r: &mut Registry) {
    r.op("list_guild_stickers", |s| {
        ListGuildStickers::new(s.path("guild_id"))
    });
    r.op("create_guild_sticker", |s| {
        CreateGuildSticker::new(s.path("guild_id"), s.body(), s.file()).reason(s.reason())
    });
    r.op("get_guild_sticker", |s| {
        GetGuildSticker::new(s.path("guild_id"), s.path("sticker_id"))
    });
    r.op("update_guild_sticker", |s| {
        UpdateGuildSticker::new(s.path("guild_id"), s.path("sticker_id"), s.body())
            .reason(s.reason())
    });
    r.op("delete_guild_sticker", |s| {
        DeleteGuildSticker::new(s.path("guild_id"), s.path("sticker_id")).reason(s.reason())
    });
    r.op("get_sticker", |s| GetSticker::new(s.path("sticker_id")));
    r.op("list_sticker_packs", |_| ListStickerPacks);
    r.op("get_sticker_pack", |s| {
        GetStickerPack::new(s.path("pack_id"))
    });
}

fn voice(r: &mut Registry) {
    r.op("list_voice_regions", |_| ListVoiceRegions);
    r.op("list_guild_voice_regions", |s| {
        ListGuildVoiceRegions::new(s.path("guild_id"))
    });
    r.op("get_self_voice_state", |s| {
        GetSelfVoiceState::new(s.path("guild_id"))
    });
    r.op("update_self_voice_state", |s| {
        UpdateSelfVoiceState::new(s.path("guild_id"), s.body())
    });
    r.op("get_voice_state", |s| {
        GetVoiceState::new(s.path("guild_id"), s.path("user_id"))
    });
    r.op("update_voice_state", |s| {
        UpdateVoiceState::new(s.path("guild_id"), s.path("user_id"), s.body())
    });
}
