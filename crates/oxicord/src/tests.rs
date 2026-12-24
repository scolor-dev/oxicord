//! 手元に立てた偽の REST (HTTP) と偽の Gateway (WebSocket) で、起動の段取りを確かめる。

use std::time::Duration;

use futures_util::StreamExt;
use oxicord_gateway::testing::{FakeGateway, FakeGatewayConn, WAIT};
use serde_json::{Value, json};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;
use tokio::time::timeout;
use tokio_tungstenite::tungstenite::Message as WsMessage;

use crate::*;

const TOKEN: &str = "test-token";

/// 1 件だけ HTTP リクエストに答える。届いたリクエストの先頭行と Authorization を返す。
async fn serve_http_once(listener: TcpListener, status: &str, body: String) -> (String, String) {
    let (mut tcp, _) = timeout(WAIT, listener.accept()).await.unwrap().unwrap();
    let mut buf = Vec::new();
    let mut chunk = [0u8; 1024];
    while !buf.windows(4).any(|w| w == b"\r\n\r\n") {
        let n = tcp.read(&mut chunk).await.unwrap();
        assert!(n > 0, "connection closed before the request ended");
        buf.extend_from_slice(&chunk[..n]);
    }
    let request = String::from_utf8_lossy(&buf).to_string();
    let response = format!(
        "HTTP/1.1 {status}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
        body.len()
    );
    tcp.write_all(response.as_bytes()).await.unwrap();
    let first = request.lines().next().unwrap_or_default().to_owned();
    let auth = request
        .lines()
        .find_map(|l| {
            l.strip_prefix("authorization: ")
                .or_else(|| l.strip_prefix("Authorization: "))
        })
        .unwrap_or_default()
        .to_owned();
    (first, auth)
}

/// `GET /gateway/bot` の答え (推奨のシャードは 1 つ、`max_concurrency` は 1)。
fn gateway_bot(url: &str, remaining: u32) -> String {
    gateway_bot_sharded(url, remaining, 1, 1)
}

/// `GET /gateway/bot` の答え。
fn gateway_bot_sharded(url: &str, remaining: u32, shards: u32, max_concurrency: u32) -> String {
    json!({
        "url": url,
        "shards": shards,
        "session_start_limit": {"total": 1000, "remaining": remaining, "reset_after": 3_600_000, "max_concurrency": max_concurrency}
    })
    .to_string()
}

async fn http_server() -> (TcpListener, String) {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let base = format!("http://{}", listener.local_addr().unwrap());
    (listener, base)
}

fn builder_with(base: String) -> Builder {
    // 前後の空白と "Bot " 付きで渡しても、REST と Gateway の両方で同じトークンになる
    let mut b =
        builder(format!("  Bot {TOKEN}\n")).intents(Intents::GUILDS | Intents::GUILD_VOICE_STATES);
    b.api_base = Some(base);
    b
}

#[tokio::test]
async fn starts_gateway_at_the_url_from_rest() {
    let gw = FakeGateway::new().await;
    let (http, base) = http_server().await;
    let rest_side = tokio::spawn(serve_http_once(http, "200 OK", gateway_bot(&gw.url, 999)));

    let Bot {
        discord,
        mut events,
        task,
    } = builder_with(base).start().await.unwrap();
    let (first_line, auth) = rest_side.await.unwrap();
    assert_eq!(first_line, "GET /gateway/bot HTTP/1.1");
    assert_eq!(auth, format!("Bot {TOKEN}"));

    // 教わった URL の Gateway に繋ぎ、Identify してくる
    let (mut conn, _) = gw.accept().await;
    let identify = conn.login(&gw, 1).await;
    assert_eq!(identify["d"]["token"], TOKEN);
    assert_eq!(identify["d"]["intents"], 1 | (1 << 7));

    let event = timeout(WAIT, events.recv()).await.unwrap().unwrap();
    assert!(matches!(event, Event::Ready(r) if r.user.username == "oxicord"));

    // Dispatch は型にして渡す
    let typing = json!({"channel_id":"7","user_id":"5","timestamp":1_700_000_000});
    for (seq, (name, d)) in (2..).zip([
        ("TYPING_START", typing),
        ("SOMETHING_NEW", json!({"x":1})),
        // 知っているイベント名なのに、中身が型に合わない
        ("TYPING_START", json!({"channel_id":"not a number"})),
    ]) {
        conn.dispatch(name, seq, d).await;
    }
    let event = timeout(WAIT, events.recv()).await.unwrap().unwrap();
    assert!(
        matches!(&event, Event::Dispatch(DispatchEvent::TypingStart(t)) if t.user_id == model::UserId::new(5)),
        "{event:?}"
    );
    let event = timeout(WAIT, events.recv()).await.unwrap().unwrap();
    assert!(
        matches!(&event, Event::Dispatch(DispatchEvent::Unknown { name, data }) if name == "SOMETHING_NEW" && data["x"] == 1),
        "{event:?}"
    );
    let event = timeout(WAIT, events.recv()).await.unwrap().unwrap();
    let Event::Undecodable(u) = event else {
        panic!("{event:?}");
    };
    assert_eq!(u.dispatch.name, "TYPING_START");
    assert_eq!(u.dispatch.seq, 4);
    assert!(u.dispatch.raw().contains("not a number"));
    assert!(!u.error.is_empty());
    assert_eq!(events.pending(), 0);

    // Discord は Clone して配れて、どれからでも止められる
    discord.clone().shutdown();
    timeout(WAIT, task).await.unwrap().unwrap().unwrap();
}

#[tokio::test]
async fn passes_compression_to_gateway() {
    let gw = FakeGateway::new().await;
    let (http, base) = http_server().await;
    let rest_side = tokio::spawn(serve_http_once(http, "200 OK", gateway_bot(&gw.url, 999)));

    let Bot {
        discord,
        events: _events,
        task,
    } = builder_with(base)
        .compression(Compression::ZstdStream)
        .start()
        .await
        .unwrap();
    rest_side.await.unwrap();

    let (_conn, path) = gw.accept().await;
    assert_eq!(path, "/?v=10&encoding=json&compress=zstd-stream");

    discord.shutdown();
    timeout(WAIT, task).await.unwrap().unwrap().unwrap();
}

/// ETF を選ぶと `encoding=etf` で繋ぎ、ETF で届いた Dispatch も型にして渡す。
#[tokio::test]
async fn passes_etf_encoding_and_types_etf_dispatches() {
    const SNOWFLAKE: u64 = 1_100_000_000_000_000_001;
    let gw = FakeGateway::new().await;
    let (http, base) = http_server().await;
    let rest_side = tokio::spawn(serve_http_once(http, "200 OK", gateway_bot(&gw.url, 999)));

    let Bot {
        discord,
        mut events,
        task,
    } = builder_with(base)
        .encoding(Encoding::Etf)
        .compression(Compression::None)
        .start()
        .await
        .unwrap();
    rest_side.await.unwrap();

    let (mut conn, path) = gw.accept().await;
    assert_eq!(path, "/?v=10&encoding=etf");
    conn.etf = true;

    conn.hello(45_000).await;
    // Identify は ETF (binary) で届く。キーとトークンは binary の文字列
    let identify = loop {
        match timeout(WAIT, conn.ws.next())
            .await
            .unwrap()
            .unwrap()
            .unwrap()
        {
            WsMessage::Binary(data) => break data,
            WsMessage::Text(t) => panic!("identify was sent as text: {t}"),
            _ => {}
        }
    };
    assert_eq!(identify[..2], [131, 116]);
    let has = |needle: &[u8]| identify.windows(needle.len()).any(|w| w == needle);
    assert!(has(b"\x6d\x00\x00\x00\x05token"));
    assert!(has(TOKEN.as_bytes()));

    conn.dispatch(
        "READY",
        1,
        json!({
            "v":10,"user":{"id":SNOWFLAKE.to_string(),"username":"oxicord","bot":true},"guilds":[],
            "session_id":"s","resume_gateway_url":gw.url,"application":{"id":"3"}
        }),
    )
    .await;
    let event = timeout(WAIT, events.recv()).await.unwrap().unwrap();
    assert!(
        matches!(&event, Event::Ready(r) if r.user.id == model::UserId::new(SNOWFLAKE)),
        "{event:?}"
    );

    conn.dispatch(
        "TYPING_START",
        2,
        json!({"channel_id":"7","user_id":SNOWFLAKE.to_string(),"timestamp":1_700_000_000}),
    )
    .await;
    let event = timeout(WAIT, events.recv()).await.unwrap().unwrap();
    assert!(
        matches!(&event, Event::Dispatch(DispatchEvent::TypingStart(t)) if t.user_id == model::UserId::new(SNOWFLAKE)),
        "{event:?}"
    );

    discord.shutdown();
    timeout(WAIT, task).await.unwrap().unwrap().unwrap();
}

#[tokio::test]
async fn rejects_invalid_token_before_connecting() {
    let (http, base) = http_server().await;
    let server = tokio::spawn(serve_http_once(
        http,
        "401 Unauthorized",
        json!({"message":"401: Unauthorized","code":0}).to_string(),
    ));
    let err = builder_with(base).start().await.err().unwrap();
    assert!(matches!(err, StartError::InvalidToken), "{err:?}");
    assert!(!err.to_string().contains(TOKEN));
    server.await.unwrap();
}

#[tokio::test]
async fn rejects_token_that_cannot_be_a_header_before_requesting() {
    // 前後の空白は取り除かれるので、間に制御文字を入れる。
    // REST のクライアントを作る段階で止まり、HTTP リクエストは送らない。
    let mut b = builder("test\ntoken");
    b.api_base = Some("http://127.0.0.1:1".to_owned());
    let err = b.start().await.err().unwrap();
    assert!(matches!(err, StartError::InvalidToken), "{err:?}");
}

#[tokio::test]
async fn refuses_to_identify_when_session_limit_is_exhausted() {
    let (http, base) = http_server().await;
    let server = tokio::spawn(serve_http_once(
        http,
        "200 OK",
        gateway_bot("ws://127.0.0.1:1", 0),
    ));
    let err = builder_with(base).start().await.err().unwrap();
    assert!(
        matches!(err, StartError::SessionLimit { resets_in } if resets_in == Duration::from_secs(3600)),
        "{err:?}"
    );
    server.await.unwrap();
}

#[test]
fn hides_token_in_debug() {
    assert!(!format!("{:?}", builder(TOKEN)).contains(TOKEN));
}

/// 偽の REST と Gateway で起動し、Ready まで進める。
async fn ready_bot() -> (Bot, FakeGatewayConn) {
    let gw = FakeGateway::new().await;
    let (http, base) = http_server().await;
    let rest_side = tokio::spawn(serve_http_once(http, "200 OK", gateway_bot(&gw.url, 999)));
    let mut bot = builder_with(base).start().await.unwrap();
    rest_side.await.unwrap();
    let (mut conn, _) = gw.accept().await;
    conn.login(&gw, 1).await;
    let event = timeout(WAIT, bot.events.recv()).await.unwrap().unwrap();
    assert!(matches!(event, Event::Ready(_)));
    (bot, conn)
}

/// 偽の Gateway で、次に届いた op コードのメッセージの `d` を返す (ハートビートには ACK を返す)。
async fn next_op(conn: &mut FakeGatewayConn, op: u8) -> Value {
    conn.recv_op(op).await["d"].take()
}

#[tokio::test]
async fn joins_moves_and_leaves_a_voice_channel() {
    use oxicord_voice::testing::FakeVoiceServer;

    let (mut bot, mut gw) = ready_bot().await;
    let voice_server = FakeVoiceServer::new().await;
    let guild = model::GuildId::new(5);
    let channel = model::ChannelId::new(6);

    // join はイベントを読んでいなくても進む (別のタスクで待つ)
    let discord = bot.discord.clone();
    let joining = tokio::spawn(async move { discord.join(guild, channel).await });

    // Gateway に Voice State Update (op 4) が届く
    let d = next_op(&mut gw, 4).await;
    assert_eq!(
        d,
        json!({"guild_id":"5","channel_id":"6","self_mute":false,"self_deaf":false})
    );
    // ほかの人の VOICE_STATE_UPDATE は関係ない
    let state = |user: &str, session: &str| {
        json!({"guild_id":"5","channel_id":"6","user_id":user,"session_id":session,
               "deaf":false,"mute":false,"self_deaf":false,"self_mute":false,
               "self_video":false,"suppress":false,"request_to_speak_timestamp":null})
    };
    gw.dispatch("VOICE_STATE_UPDATE", 2, state("99", "other"))
        .await;
    gw.dispatch("VOICE_STATE_UPDATE", 3, state("1", "voice-session"))
        .await;
    gw.dispatch(
        "VOICE_SERVER_UPDATE",
        4,
        json!({"token":"voice-token","guild_id":"5","endpoint":voice_server.endpoint}),
    )
    .await;

    let mut voice = timeout(WAIT, joining).await.unwrap().unwrap().unwrap();
    let mut conn = voice_server.accept().await;
    let identify = conn.handshake(&voice_server, 42, 0).await;
    assert_eq!(identify["server_id"], "5");
    assert_eq!(identify["user_id"], "1");
    assert_eq!(identify["session_id"], "voice-session");
    assert_eq!(identify["token"], "voice-token");
    let ready = timeout(WAIT, voice.events.recv()).await.unwrap().unwrap();
    assert!(matches!(
        ready,
        VoiceEvent::Ready(VoiceSessionReady { ssrc: 42, .. })
    ));

    // app にも同じイベントが全部届いている
    let mut names = Vec::new();
    for _ in 0..3 {
        let Event::Dispatch(e) = timeout(WAIT, bot.events.recv()).await.unwrap().unwrap() else {
            panic!("not a dispatch");
        };
        names.push(e.name().as_str().to_owned());
    }
    assert_eq!(
        names,
        [
            "VOICE_STATE_UPDATE",
            "VOICE_STATE_UPDATE",
            "VOICE_SERVER_UPDATE"
        ]
    );

    // 音声サーバーが変わった → 新しいサーバーに繋ぎ直す
    let moved = FakeVoiceServer::new().await;
    gw.dispatch(
        "VOICE_SERVER_UPDATE",
        5,
        json!({"token":"token-2","guild_id":"5","endpoint":moved.endpoint}),
    )
    .await;
    assert_eq!(conn.wait_closed().await, Some(1000));
    let mut conn = moved.accept().await;
    let identify = conn.handshake(&moved, 43, 0).await;
    assert_eq!(identify["token"], "token-2");
    assert_eq!(identify["session_id"], "voice-session");

    // 抜ける: 接続を閉じ、Gateway に channel_id null の op 4
    bot.discord.leave(guild).await.unwrap();
    assert_eq!(
        next_op(&mut gw, 4).await,
        json!({"guild_id":"5","channel_id":null,"self_mute":false,"self_deaf":false})
    );
    assert_eq!(conn.wait_closed().await, Some(1000));
    timeout(WAIT, voice.task).await.unwrap().unwrap().unwrap();

    bot.discord.shutdown();
    timeout(WAIT, bot.task).await.unwrap().unwrap().unwrap();
}

#[tokio::test]
async fn times_out_joining_without_a_voice_server() {
    let (bot, mut gw) = ready_bot().await;
    let guild = model::GuildId::new(5);
    let result = bot
        .discord
        .voice
        .join(
            bot.discord.gateway(),
            guild,
            model::ChannelId::new(6),
            Duration::from_millis(200),
        )
        .await;
    assert!(matches!(result, Err(JoinError::Timeout)), "{result:?}");
    next_op(&mut gw, 4).await;
    assert_eq!(bot.discord.voice.guild_count(), 0);
    bot.discord.shutdown();
}

/// 割り当てが届いたあと、自分の ID (Ready) を待つあいだに時間切れになっても、
/// 途中までの状態を残さない。
#[tokio::test]
async fn leaves_no_state_when_join_times_out_after_the_assignment() {
    let (bot, mut gw) = ready_bot().await;
    // Ready をまだ見ていない (自分の ID を知らない) 段取り
    let router = Arc::new(voice::VoiceRouter::new());
    let guild = model::GuildId::new(5);
    let joining = tokio::spawn({
        let router = router.clone();
        let gateway = bot.discord.gateway().clone();
        async move {
            router
                .join(
                    &gateway,
                    guild,
                    model::ChannelId::new(6),
                    Duration::from_millis(300),
                )
                .await
        }
    });
    next_op(&mut gw, 4).await;
    // 割り当てがそろったことにする (待っている `join` に渡す)
    assert!(router.assign(guild, "voice-session", "voice.example", "t"));
    let result = timeout(WAIT, joining).await.unwrap().unwrap();
    assert!(matches!(result, Err(JoinError::Timeout)), "{result:?}");
    assert_eq!(router.guild_count(), 0);
    bot.discord.shutdown();
}

/// Ready をまだ見ていない段取りで `join` を始め、割り当てまでそろえる
/// (`join` は自分の ID を待つところで止まる)。
async fn join_waiting_for_me(
    router: &Arc<voice::VoiceRouter>,
    bot: &Bot,
    gw: &mut FakeGatewayConn,
    guild: model::GuildId,
) -> tokio::task::JoinHandle<Result<oxicord_voice::Voice, JoinError>> {
    let joining = tokio::spawn({
        let router = router.clone();
        let gateway = bot.discord.gateway().clone();
        async move {
            router
                .join(&gateway, guild, model::ChannelId::new(6), WAIT)
                .await
        }
    });
    next_op(gw, 4).await;
    assert!(router.assign(guild, "voice-session", "voice.example", "t"));
    joining
}

/// 割り当てのあと、自分の ID を待つあいだに退出したら、その `join` は接続を残さない。
#[tokio::test]
async fn cancels_join_when_left_before_it_finishes() {
    let (bot, mut gw) = ready_bot().await;
    let router = Arc::new(voice::VoiceRouter::new());
    let guild = model::GuildId::new(5);
    let joining = join_waiting_for_me(&router, &bot, &mut gw, guild).await;
    router.leave(bot.discord.gateway(), guild).await.unwrap();
    next_op(&mut gw, 4).await;
    router.set_me(model::UserId::new(1));
    let result = timeout(WAIT, joining).await.unwrap().unwrap();
    assert!(matches!(result, Err(JoinError::Cancelled)), "{result:?}");
    assert_eq!(router.guild_count(), 0);
    bot.discord.shutdown();
}

/// 割り当てのあと、自分の ID を待つあいだにあとの `join` が割り当てまで進んだら、
/// 古い `join` は負けて、あとの `join` の接続だけが残る。
#[tokio::test]
async fn cancels_stale_join_superseded_after_its_assignment() {
    let (bot, mut gw) = ready_bot().await;
    let router = Arc::new(voice::VoiceRouter::new());
    let guild = model::GuildId::new(5);
    let first = join_waiting_for_me(&router, &bot, &mut gw, guild).await;
    let second = join_waiting_for_me(&router, &bot, &mut gw, guild).await;
    router.set_me(model::UserId::new(1));
    let first = timeout(WAIT, first).await.unwrap().unwrap();
    let second = timeout(WAIT, second).await.unwrap().unwrap();
    assert!(matches!(first, Err(JoinError::Cancelled)), "{first:?}");
    let second = second.unwrap();
    assert_eq!(router.guild_count(), 1);
    second.handle.shutdown();
    bot.discord.shutdown();
}

// ---- シャード ----

/// サーバーの ID のうち、シャードを決める部分 (`>> 22`) が `n` になるもの。
fn guild(n: u64) -> model::GuildId {
    model::GuildId::new(n << 22)
}

/// 偽の REST と Gateway でシャードを起動し、すべてのシャードを Ready まで進める。
/// Gateway の接続をシャードの番号の順に返す。
async fn ready_sharded_bot(
    builder: impl FnOnce(Builder) -> Builder,
    rest_body: impl FnOnce(&str) -> String,
    count: usize,
) -> (Bot, Vec<FakeGatewayConn>) {
    let gw = FakeGateway::new().await;
    let (http, base) = http_server().await;
    let rest_side = tokio::spawn(serve_http_once(http, "200 OK", rest_body(&gw.url)));
    let mut bot = builder(builder_with(base)).start().await.unwrap();
    rest_side.await.unwrap();

    let mut conns = Vec::new();
    for _ in 0..count {
        conns.push(gw.accept().await.0);
    }
    let mut shards = Vec::new();
    for mut conn in conns {
        let identify = conn.expect_identify().await;
        shards.push((identify["d"]["shard"].clone(), conn));
    }
    shards.sort_by_key(|(shard, _)| shard[0].as_u64());
    let mut conns = Vec::new();
    for (i, (shard, mut conn)) in shards.into_iter().enumerate() {
        assert_eq!(shard, json!([i, count]));
        conn.dispatch(
            "READY",
            1,
            json!({
                "v":10,"user":{"id":"1","username":"oxicord","bot":true},"guilds":[],
                "session_id":format!("s{i}"),"resume_gateway_url":gw.url,"application":{"id":"3"}
            }),
        )
        .await;
        let e = timeout(WAIT, bot.events.recv_with_shard())
            .await
            .unwrap()
            .unwrap();
        assert_eq!(e.shard as usize, i);
        assert!(matches!(e.event, Event::Ready(_)));
        conns.push(conn);
    }
    (bot, conns)
}

#[tokio::test]
async fn joins_through_the_shard_of_the_guild() {
    use oxicord_voice::testing::FakeVoiceServer;

    // max_concurrency 2 なので、2 つのシャードは待たずに Identify する
    let (mut bot, mut gws) = ready_sharded_bot(
        |b| b.shards(Shards::Fixed(2)),
        |url| gateway_bot_sharded(url, 999, 1, 2),
        2,
    )
    .await;
    assert_eq!(bot.discord.shards().total(), 2);
    let [gw0, gw1] = &mut gws[..] else {
        unreachable!()
    };

    // guild(3) は (3 % 2 =) シャード 1
    let voice_server = FakeVoiceServer::new().await;
    let channel = model::ChannelId::new(6);
    let discord = bot.discord.clone();
    let joining = tokio::spawn(async move { discord.join(guild(3), channel).await });
    let d = next_op(gw1, 4).await;
    assert_eq!(d["guild_id"], guild(3).to_string());
    assert_eq!(d["channel_id"], "6");

    // 参加の結果も、そのシャードから届く
    gw1.dispatch(
        "VOICE_STATE_UPDATE",
        2,
        json!({"guild_id":guild(3).to_string(),"channel_id":"6","user_id":"1","session_id":"vs",
               "deaf":false,"mute":false,"self_deaf":false,"self_mute":false,
               "self_video":false,"suppress":false,"request_to_speak_timestamp":null}),
    )
    .await;
    gw1.dispatch(
        "VOICE_SERVER_UPDATE",
        3,
        json!({"token":"vt","guild_id":guild(3).to_string(),"endpoint":voice_server.endpoint}),
    )
    .await;
    let voice = timeout(WAIT, joining).await.unwrap().unwrap().unwrap();
    let mut conn = voice_server.accept().await;
    let identify = conn.handshake(&voice_server, 42, 0).await;
    assert_eq!(identify["server_id"], guild(3).to_string());
    assert_eq!(identify["session_id"], "vs");

    // app にはシャードの番号付きで届く
    for _ in 0..2 {
        let e = timeout(WAIT, bot.events.recv_with_shard())
            .await
            .unwrap()
            .unwrap();
        assert_eq!(e.shard, 1);
        assert!(matches!(e.event, Event::Dispatch(_)));
    }

    // 抜けるのも同じシャードから
    bot.discord.leave(guild(3)).await.unwrap();
    assert_eq!(next_op(gw1, 4).await["channel_id"], Value::Null);
    assert_eq!(conn.wait_closed().await, Some(1000));
    drop(voice);

    // guild(4) はシャード 0。どちらのシャードにも、ほかのものは届いていない
    bot.discord.leave(guild(4)).await.unwrap();
    assert_eq!(next_op(gw0, 4).await["guild_id"], guild(4).to_string());
    assert!(std::ptr::eq(
        bot.discord.gateway(),
        bot.discord.gateway_for(None)
    ));
    assert!(std::ptr::eq(
        bot.discord.gateway_for(guild(5)),
        bot.discord.shards().shard(1).unwrap()
    ));

    // シャード 0 のイベントはシャード 0 として届く。recv はシャードを省く
    gw0.dispatch(
        "TYPING_START",
        2,
        json!({"channel_id":"7","user_id":"5","timestamp":1_700_000_000}),
    )
    .await;
    let e = timeout(WAIT, bot.events.recv()).await.unwrap().unwrap();
    assert!(matches!(e, Event::Dispatch(DispatchEvent::TypingStart(_))));

    bot.discord.shutdown();
    timeout(WAIT, bot.task).await.unwrap().unwrap().unwrap();
}

#[tokio::test]
async fn starts_the_recommended_number_of_shards() {
    let (bot, _gws) = ready_sharded_bot(
        |b| b.shards(Shards::Recommended),
        |url| gateway_bot_sharded(url, 999, 3, 16),
        3,
    )
    .await;
    assert_eq!(bot.discord.shards().total(), 3);
    bot.discord.shutdown();
    timeout(WAIT, bot.task).await.unwrap().unwrap().unwrap();
}

#[tokio::test]
async fn refuses_to_start_when_identifies_are_fewer_than_shards() {
    let (http, base) = http_server().await;
    let server = tokio::spawn(serve_http_once(
        http,
        "200 OK",
        gateway_bot_sharded("ws://127.0.0.1:1", 1, 1, 1),
    ));
    let err = builder_with(base)
        .shards(Shards::Fixed(2))
        .start()
        .await
        .err()
        .unwrap();
    assert!(matches!(err, StartError::SessionLimit { .. }), "{err:?}");
    server.await.unwrap();
}

#[tokio::test]
async fn rejects_zero_shards_before_requesting() {
    // REST は呼ばない (繋がらない先にしておく)
    let mut b = builder(TOKEN).shards(Shards::Fixed(0));
    b.api_base = Some("http://127.0.0.1:1".to_owned());
    let err = b.start().await.err().unwrap();
    assert!(
        matches!(err, StartError::Shards(ShardError::NoShards)),
        "{err:?}"
    );
}
