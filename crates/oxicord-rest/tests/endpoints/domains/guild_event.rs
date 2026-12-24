//! Area: `guild_event` (events, soundboard, stages, invites)

use oxicord_rest::endpoints::*;

use crate::registry::Registry;

pub fn register(r: &mut Registry) {
    invites(r);
    scheduled_events(r);
    soundboard(r);
    stage_instances(r);
}

fn invites(r: &mut Registry) {
    r.op("list_channel_invites", |s| {
        ListChannelInvites::new(s.path("channel_id"))
    });
    r.op("create_channel_invite", |s| {
        CreateChannelInvite::new(s.path("channel_id"), s.body())
            .target_users_file(s.file())
            .reason(s.reason())
    });
    r.op("list_guild_invites", |s| {
        ListGuildInvites::new(s.path("guild_id"))
    });
    r.op("invite_resolve", |s| {
        InviteResolve::new(s.path::<String>("code"))
            .with_counts(s.query("with_counts"))
            .guild_scheduled_event_id(s.query("guild_scheduled_event_id"))
            .target_channel_id(s.query("target_channel_id"))
            .target_message_id(s.query("target_message_id"))
    });
    r.op("invite_revoke", |s| {
        InviteRevoke::new(s.path::<String>("code")).reason(s.reason())
    });
    r.raw("get_invite_target_users", |s| {
        GetInviteTargetUsers::new(s.path::<String>("code"))
    });
    r.op("update_invite_target_users", |s| {
        // A file-only multipart (the body without files is `{}`)
        s.body::<serde_json::Map<String, serde_json::Value>>();
        UpdateInviteTargetUsers::new(s.path::<String>("code"), s.file())
    });
    r.op("bulk_add_invite_target_users", |s| {
        BulkAddInviteTargetUsers::new(s.path::<String>("code"), s.body())
    });
    r.op("bulk_remove_invite_target_users", |s| {
        BulkRemoveInviteTargetUsers::new(s.path::<String>("code"), s.body())
    });
    r.op("get_invite_target_users_job_status", |s| {
        GetInviteTargetUsersJobStatus::new(s.path::<String>("code"))
    });
    r.op("add_invite_target_user", |s| {
        AddInviteTargetUser::new(s.path::<String>("code"), s.path("user_id"))
    });
    r.op("remove_invite_target_user", |s| {
        RemoveInviteTargetUser::new(s.path::<String>("code"), s.path("user_id"))
    });
    r.op("create_linked_lobby_guild_invite_for_self", |s| {
        CreateLinkedLobbyGuildInviteForSelf::new(s.path("lobby_id"))
    });
    r.op("create_linked_lobby_guild_invite_for_user", |s| {
        CreateLinkedLobbyGuildInviteForUser::new(s.path("lobby_id"), s.path("user_id"))
    });
}

fn scheduled_events(r: &mut Registry) {
    r.op("list_guild_scheduled_events", |s| {
        ListGuildScheduledEvents::new(s.path("guild_id"))
            .with_user_count(s.query("with_user_count"))
    });
    r.op("create_guild_scheduled_event", |s| {
        CreateGuildScheduledEvent::new(s.path("guild_id"), s.body()).reason(s.reason())
    });
    r.op("get_guild_scheduled_event", |s| {
        GetGuildScheduledEvent::new(s.path("guild_id"), s.path("guild_scheduled_event_id"))
            .with_user_count(s.query("with_user_count"))
    });
    r.op("update_guild_scheduled_event", |s| {
        UpdateGuildScheduledEvent::new(
            s.path("guild_id"),
            s.path("guild_scheduled_event_id"),
            s.body(),
        )
        .reason(s.reason())
    });
    r.op("delete_guild_scheduled_event", |s| {
        DeleteGuildScheduledEvent::new(s.path("guild_id"), s.path("guild_scheduled_event_id"))
    });
    r.op("create_guild_scheduled_event_exception", |s| {
        CreateGuildScheduledEventException::new(
            s.path("guild_id"),
            s.path("guild_scheduled_event_id"),
            s.body(),
        )
    });
    r.op("update_guild_scheduled_event_exception", |s| {
        UpdateGuildScheduledEventException::new(
            s.path("guild_id"),
            s.path("guild_scheduled_event_id"),
            s.path("exception_id"),
            s.body(),
        )
    });
    r.op("delete_guild_scheduled_event_exception", |s| {
        DeleteGuildScheduledEventException::new(
            s.path("guild_id"),
            s.path("guild_scheduled_event_id"),
            s.path("exception_id"),
        )
    });
    r.op("list_guild_scheduled_event_users", |s| {
        ListGuildScheduledEventUsers::new(s.path("guild_id"), s.path("guild_scheduled_event_id"))
            .with_member(s.query("with_member"))
            .limit(s.query("limit"))
            .before(s.query("before"))
            .after(s.query("after"))
    });
    r.op("count_guild_scheduled_event_users", |s| {
        CountGuildScheduledEventUsers::new(s.path("guild_id"), s.path("guild_scheduled_event_id"))
            .guild_scheduled_event_exception_ids(s.query("guild_scheduled_event_exception_ids"))
    });
    r.op("list_guild_scheduled_event_exception_users", |s| {
        ListGuildScheduledEventExceptionUsers::new(
            s.path("guild_id"),
            s.path("guild_scheduled_event_id"),
            s.path("guild_scheduled_event_exception_id"),
        )
        .with_member(s.query("with_member"))
        .limit(s.query("limit"))
        .before(s.query("before"))
        .after(s.query("after"))
    });
}

fn soundboard(r: &mut Registry) {
    r.op("send_soundboard_sound", |s| {
        SendSoundboardSound::new(s.path("channel_id"), s.body())
    });
    r.op("get_soundboard_default_sounds", |_| {
        GetSoundboardDefaultSounds
    });
    r.op("list_guild_soundboard_sounds", |s| {
        ListGuildSoundboardSounds::new(s.path("guild_id"))
    });
    r.op("create_guild_soundboard_sound", |s| {
        CreateGuildSoundboardSound::new(s.path("guild_id"), s.body()).reason(s.reason())
    });
    r.op("get_guild_soundboard_sound", |s| {
        GetGuildSoundboardSound::new(s.path("guild_id"), s.path("sound_id"))
    });
    r.op("update_guild_soundboard_sound", |s| {
        UpdateGuildSoundboardSound::new(s.path("guild_id"), s.path("sound_id"), s.body())
            .reason(s.reason())
    });
    r.op("delete_guild_soundboard_sound", |s| {
        DeleteGuildSoundboardSound::new(s.path("guild_id"), s.path("sound_id")).reason(s.reason())
    });
}

fn stage_instances(r: &mut Registry) {
    r.op("create_stage_instance", |s| {
        CreateStageInstance::new(s.body()).reason(s.reason())
    });
    r.op("get_stage_instance", |s| {
        GetStageInstance::new(s.path("channel_id"))
    });
    r.op("update_stage_instance", |s| {
        UpdateStageInstance::new(s.path("channel_id"), s.body()).reason(s.reason())
    });
    r.op("delete_stage_instance", |s| {
        DeleteStageInstance::new(s.path("channel_id")).reason(s.reason())
    });
}
