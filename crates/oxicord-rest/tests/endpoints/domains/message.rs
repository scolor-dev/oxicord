//! Area: message (messages, reactions, pins, threads, polls, search)

use oxicord_rest::endpoints::*;

use crate::registry::Registry;

pub fn register(r: &mut Registry) {
    messages(r);
    pins(r);
    reactions(r);
    threads(r);
    polls(r);
}

fn messages(r: &mut Registry) {
    r.op("list_messages", |s| {
        ListMessages::new(s.path("channel_id"))
            .around(s.query("around"))
            .before(s.query("before"))
            .after(s.query("after"))
            .limit(s.query("limit"))
    });
    r.op("create_message", |s| {
        CreateMessage::new(s.path("channel_id"), s.body()).files(s.files())
    });
    r.op("get_message", |s| {
        GetMessage::new(s.path("channel_id"), s.path("message_id"))
    });
    r.op("update_message", |s| {
        UpdateMessage::new(s.path("channel_id"), s.path("message_id"), s.body()).files(s.files())
    });
    r.op("delete_message", |s| {
        DeleteMessage::new(s.path("channel_id"), s.path("message_id"))
    });
    r.op("bulk_delete_messages", |s| {
        BulkDeleteMessages::new(s.path("channel_id"), s.body()).reason(s.reason())
    });
    r.op("crosspost_message", |s| {
        CrosspostMessage::new(s.path("channel_id"), s.path("message_id"))
    });
    r.op("guild_search", |s| {
        GuildSearch::new(s.path("guild_id"))
            .sort_by(s.query("sort_by"))
            .sort_order(s.query("sort_order"))
            .content(s.query::<String>("content"))
            .slop(s.query("slop"))
            .author_id(s.query("author_id"))
            .author_type(s.query("author_type"))
            .mentions(s.query("mentions"))
            .mentions_role_id(s.query("mentions_role_id"))
            .replied_to_user_id(s.query("replied_to_user_id"))
            .replied_to_message_id(s.query("replied_to_message_id"))
            .mention_everyone(s.query("mention_everyone"))
            .min_id(s.query("min_id"))
            .max_id(s.query("max_id"))
            .limit(s.query("limit"))
            .offset(s.query("offset"))
            .has(s.query("has"))
            .link_hostname(s.query("link_hostname"))
            .embed_provider(s.query("embed_provider"))
            .embed_type(s.query("embed_type"))
            .attachment_extension(s.query("attachment_extension"))
            .attachment_filename(s.query("attachment_filename"))
            .pinned(s.query("pinned"))
            .include_nsfw(s.query("include_nsfw"))
            .channel_id(s.query("channel_id"))
    });
}

fn pins(r: &mut Registry) {
    r.op("list_pins", |s| {
        ListPins::new(s.path("channel_id"))
            .before(s.query("before"))
            .limit(s.query("limit"))
    });
    r.op("create_pin", |s| {
        CreatePin::new(s.path("channel_id"), s.path("message_id")).reason(s.reason())
    });
    r.op("delete_pin", |s| {
        DeletePin::new(s.path("channel_id"), s.path("message_id")).reason(s.reason())
    });
    r.op("deprecated_list_pins", |s| {
        DeprecatedListPins::new(s.path("channel_id"))
    });
    r.op("deprecated_create_pin", |s| {
        DeprecatedCreatePin::new(s.path("channel_id"), s.path("message_id"))
    });
    r.op("deprecated_delete_pin", |s| {
        DeprecatedDeletePin::new(s.path("channel_id"), s.path("message_id"))
    });
}

fn reactions(r: &mut Registry) {
    r.op("list_message_reactions_by_emoji", |s| {
        ListMessageReactionsByEmoji::new(
            s.path("channel_id"),
            s.path("message_id"),
            s.path("emoji_name"),
        )
        .after(s.query("after"))
        .limit(s.query("limit"))
        .kind(s.query("type"))
    });
    r.op("add_my_message_reaction", |s| {
        AddMyMessageReaction::new(
            s.path("channel_id"),
            s.path("message_id"),
            s.path("emoji_name"),
        )
    });
    r.op("delete_my_message_reaction", |s| {
        DeleteMyMessageReaction::new(
            s.path("channel_id"),
            s.path("message_id"),
            s.path("emoji_name"),
        )
    });
    r.op("delete_user_message_reaction", |s| {
        DeleteUserMessageReaction::new(
            s.path("channel_id"),
            s.path("message_id"),
            s.path("emoji_name"),
            s.path("user_id"),
        )
    });
    r.op("delete_all_message_reactions_by_emoji", |s| {
        DeleteAllMessageReactionsByEmoji::new(
            s.path("channel_id"),
            s.path("message_id"),
            s.path("emoji_name"),
        )
    });
    r.op("delete_all_message_reactions", |s| {
        DeleteAllMessageReactions::new(s.path("channel_id"), s.path("message_id"))
    });
}

fn threads(r: &mut Registry) {
    r.op("create_thread_from_message", |s| {
        CreateThreadFromMessage::new(s.path("channel_id"), s.path("message_id"), s.body())
            .reason(s.reason())
    });
    // The spec's multipart has no files[n], but files can be attached to the first message of a forum post
    r.op("create_thread", |s| {
        CreateThread::new(s.path("channel_id"), s.body())
            .files(s.files())
            .reason(s.reason())
    });
    r.op("join_thread", |s| JoinThread::new(s.path("channel_id")));
    r.op("leave_thread", |s| LeaveThread::new(s.path("channel_id")));
    r.op("add_thread_member", |s| {
        AddThreadMember::new(s.path("channel_id"), s.path("user_id"))
    });
    r.op("delete_thread_member", |s| {
        DeleteThreadMember::new(s.path("channel_id"), s.path("user_id"))
    });
    r.op("get_thread_member", |s| {
        GetThreadMember::new(s.path("channel_id"), s.path("user_id"))
            .with_member(s.query("with_member"))
    });
    r.op("list_thread_members", |s| {
        ListThreadMembers::new(s.path("channel_id"))
            .with_member(s.query("with_member"))
            .limit(s.query("limit"))
            .after(s.query("after"))
    });
    r.op("list_public_archived_threads", |s| {
        ListPublicArchivedThreads::new(s.path("channel_id"))
            .before(s.query("before"))
            .limit(s.query("limit"))
    });
    r.op("list_private_archived_threads", |s| {
        ListPrivateArchivedThreads::new(s.path("channel_id"))
            .before(s.query("before"))
            .limit(s.query("limit"))
    });
    r.op("list_my_private_archived_threads", |s| {
        ListMyPrivateArchivedThreads::new(s.path("channel_id"))
            .before(s.query("before"))
            .limit(s.query("limit"))
    });
    r.op("thread_search", |s| {
        ThreadSearch::new(s.path("channel_id"))
            .name(s.query::<String>("name"))
            .slop(s.query("slop"))
            .min_id(s.query("min_id"))
            .max_id(s.query("max_id"))
            .tag(s.query("tag"))
            .tag_setting(s.query("tag_setting"))
            .archived(s.query("archived"))
            .sort_by(s.query("sort_by"))
            .sort_order(s.query("sort_order"))
            .limit(s.query("limit"))
            .offset(s.query("offset"))
    });
    r.op("get_active_guild_threads", |s| {
        GetActiveGuildThreads::new(s.path("guild_id"))
    });
}

fn polls(r: &mut Registry) {
    r.op("get_answer_voters", |s| {
        GetAnswerVoters::new(
            s.path("channel_id"),
            s.path("message_id"),
            s.path("answer_id"),
        )
        .after(s.query("after"))
        .limit(s.query("limit"))
    });
    r.op("poll_expire", |s| {
        PollExpire::new(s.path("channel_id"), s.path("message_id"))
    });
}
