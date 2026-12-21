//! 分野: core (ユーザー・Gateway・サーバー・チャンネル・メンバー・ロール・絵文字・スタンプ・ボイス)

use discord_rest::endpoints::*;

use crate::registry::Registry;

pub fn register(r: &mut Registry) {
    users(r);
    r.op("get_gateway", |_| GetGateway);
    r.op("get_bot_gateway", |_| GetBotGateway);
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
