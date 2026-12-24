//! Domain: gateway (the tables and events of gateway-events.mdx / gateway.mdx /
//! opcodes-and-status-codes.mdx in the official docs)
//!
//! Matches Gateway types that are not in the `OpenAPI` spec against the tables of the official
//! docs.

use oxicord_model::*;
use serde_json::{Value, json};

use crate::docs::{SNOWFLAKE, Sampler, Table};
use crate::docs_registry::{DocsRegistry, SampleFn};
use crate::registry::check_enum_values;

/// The sample of a spec type (used as `|s| schema(s, "UserResponse")`).
#[expect(
    clippy::unnecessary_wraps,
    reason = "matches the shape of registered functions (which return `Result`)"
)]
fn schema(s: &Sampler, name: &str) -> Result<Value, String> {
    Ok(s.schema(name))
}

/// A partial emoji (as in reactions; `id`, `name`, `animated`).
#[expect(
    clippy::unnecessary_wraps,
    reason = "matches the shape of registered functions (which return `Result`)"
)]
fn partial_emoji(_: &Sampler) -> Result<Value, String> {
    Ok(json!({"id": SNOWFLAKE, "name": "1", "animated": true}))
}

pub fn register(r: &mut DocsRegistry) {
    links(r);
    send(r);
    receive(r);
    presence(r);
    codes(r);
}

/// Links to docs not in this repository (developers/resources/*.mdx and so on).
/// Uses the sample of the spec type that represents the same thing.
fn links(r: &mut DocsRegistry) {
    r.link("/developers/resources/user#user-object", |s| {
        schema(s, "UserResponse")
    });
    r.link(
        "/developers/resources/user#avatar-decoration-data-object",
        |s| schema(s, "UserAvatarDecorationResponse"),
    );
    r.link("/developers/resources/user#collectibles", |s| {
        schema(s, "UserCollectiblesResponse")
    });
    r.link("/developers/resources/guild#guild-member-object", |s| {
        schema(s, "GuildMemberResponse")
    });
    // Not in the OpenAPI spec. The Unavailable Guild Object in guild.mdx has only id and
    // unavailable
    r.link(
        "/developers/resources/guild#unavailable-guild-object",
        |_| Ok(json!({"id": SNOWFLAKE, "unavailable": true})),
    );
    r.link("/developers/resources/channel#channel-object", |s| {
        schema(s, "GuildChannelResponse")
    });
    r.link("/developers/resources/channel#thread-member-object", |s| {
        schema(s, "ThreadMemberResponse")
    });
    r.link("/developers/resources/emoji#emoji-object", |s| {
        schema(s, "EmojiResponse")
    });
    r.link("/developers/resources/sticker#sticker-object", |s| {
        schema(s, "GuildStickerResponse")
    });
    r.link(
        "/developers/resources/soundboard#soundboard-sound-object",
        |s| schema(s, "SoundboardSoundResponse"),
    );
    r.link(
        "/developers/resources/stage-instance#stage-instance-object",
        |s| schema(s, "StageInstanceResponse"),
    );
    r.link(
        "/developers/resources/guild-scheduled-event#guild-scheduled-event-object",
        |s| schema(s, "ScheduledEventResponse"),
    );
    r.link("/developers/resources/voice#voice-state-object", |s| {
        schema(s, "VoiceStateResponse")
    });
    r.link("/developers/topics/permissions#role-object", |s| {
        schema(s, "GuildRoleResponse")
    });
    r.link(
        "/developers/resources/auto-moderation#auto-moderation-action-object",
        |s| schema(s, "BlockMessageActionResponse"),
    );
    r.link(
        "/developers/resources/auto-moderation#auto-moderation-rule-object-trigger-types",
        |s| schema(s, "AutomodTriggerType"),
    );
    r.link(
        "/developers/resources/application#application-object",
        |s| schema(s, "ApplicationResponse"),
    );
}

/// Sent events (Send Events).
fn send(r: &mut DocsRegistry) {
    r.object::<Identify>("Identify Structure");
    r.object::<ConnectionProperties>("Identify Connection Properties");
    r.object::<Resume>("Resume Structure");
    r.object::<RequestGuildMembers>("Request Guild Members Structure");
    r.object::<RequestSoundboardSounds>("Request Soundboard Sounds Structure");
    r.object::<RequestChannelInfo>("Request Channel Info Structure");
    r.object::<GatewayVoiceStateUpdate>("Gateway Voice State Update Structure");
    r.object::<UpdatePresence>("Gateway Presence Update Structure");
    r.values::<Status>("Status Types");

    r.send::<Identify>("Identify", &[|s| s.table("Identify Structure")]);
    r.send::<Resume>("Resume", &[|s| s.table("Resume Structure")]);
    r.send::<Heartbeat>("Heartbeat", &[|_| Ok(json!(251)), |_| Ok(Value::Null)]);
    r.send::<RequestGuildMembers>(
        "Request Guild Members",
        &[|s| s.table("Request Guild Members Structure")],
    );
    r.send::<RequestSoundboardSounds>(
        "Request Soundboard Sounds",
        &[|s| s.table("Request Soundboard Sounds Structure")],
    );
    r.send::<RequestChannelInfo>(
        "Request Channel Info",
        &[|s| s.table("Request Channel Info Structure")],
    );
    r.send::<GatewayVoiceStateUpdate>(
        "Update Voice State",
        &[|s| s.table("Gateway Voice State Update Structure")],
    );
    r.send::<UpdatePresence>(
        "Update Presence",
        &[|s| s.table("Gateway Presence Update Structure")],
    );
}

/// Received events (Receive Events).
#[expect(
    clippy::too_many_lines,
    reason = "registers the tables of the official docs in order"
)]
fn receive(r: &mut DocsRegistry) {
    // Connection
    r.object::<Hello>("Hello Structure");
    r.receive::<Hello>("Hello", Opcode::Hello, &[|s| s.table("Hello Structure")]);
    r.receive::<()>("Reconnect", Opcode::Reconnect, &[|_| Ok(Value::Null)]);
    // d is a bool telling whether the session can be resumed
    r.receive::<bool>(
        "Invalid Session",
        Opcode::InvalidSession,
        &[|_| Ok(json!(true)), |_| Ok(json!(false))],
    );
    r.object::<Ready>("Ready Event Fields");
    // The description says it "contains id, flags, flags_new"
    r.sample("Ready Event Fields", "application", |_| {
        Ok(json!({"id": SNOWFLAKE, "flags": 1, "flags_new": "1"}))
    });
    r.dispatch::<Ready>("Ready", &[|s| s.table("Ready Event Fields")]);
    // The payload is not in the docs (DispatchEvent::Resumed does not read the payload)
    r.dispatch::<Value>("Resumed", &[|_| Ok(json!({}))]);
    r.object::<RateLimited>("Rate Limited Fields");
    r.sample("Rate Limited Fields", "opcode", |_| Ok(json!(8)));
    r.sample("Rate Limited Fields", "meta", |s| {
        s.table("Request Guild Member Rate Limit Metadata Structure")
    });
    r.rows(
        "Rate Limit Metadata for Opcode Structure",
        rate_limit_metadata,
    );
    r.object::<RequestGuildMembersRateLimit>("Request Guild Member Rate Limit Metadata Structure");
    r.dispatch::<RateLimited>("Rate Limited", &[|s| s.table("Rate Limited Fields")]);

    // Commands
    r.dispatch::<GuildCommandPermissions>(
        "Application Command Permissions Update",
        &[|s| schema(s, "CommandPermissionsResponse")],
    );

    // AutoMod
    const RULES: &[SampleFn] = &[
        |s| schema(s, "KeywordRuleResponse"),
        |s| schema(s, "DefaultKeywordRuleResponse"),
        |s| schema(s, "MLSpamRuleResponse"),
        |s| schema(s, "MentionSpamRuleResponse"),
        |s| schema(s, "UserProfileRuleResponse"),
    ];
    r.dispatch::<AutoModerationRule>("Auto Moderation Rule Create", RULES);
    r.dispatch::<AutoModerationRule>("Auto Moderation Rule Update", RULES);
    r.dispatch::<AutoModerationRule>("Auto Moderation Rule Delete", RULES);
    r.object::<AutoModerationActionExecution>("Auto Moderation Action Execution Event Fields");
    r.dispatch::<AutoModerationActionExecution>(
        "Auto Moderation Action Execution",
        &[|s| s.table("Auto Moderation Action Execution Event Fields")],
    );

    // Channels
    const CHANNELS: &[SampleFn] = &[
        |s| schema(s, "GuildChannelResponse"),
        |s| schema(s, "PrivateChannelResponse"),
        |s| schema(s, "PrivateGroupChannelResponse"),
    ];
    r.dispatch::<Channel>("Channel Create", CHANNELS);
    r.dispatch::<Channel>("Channel Update", CHANNELS);
    r.dispatch::<Channel>("Channel Delete", CHANNELS);
    r.object::<ChannelInfo>("Channel Info Structure");
    r.object::<VoiceChannelInfo>("Channel Info Channel Structure");
    r.dispatch::<ChannelInfo>("Channel Info", &[|s| s.table("Channel Info Structure")]);
    r.object::<VoiceChannelInfo>("Voice Channel Status Update");
    r.dispatch::<VoiceChannelInfo>(
        "Voice Channel Status Update",
        &[|s| s.table("Voice Channel Status Update")],
    );
    r.object::<VoiceChannelInfo>("Voice Channel Start Time Update");
    r.dispatch::<VoiceChannelInfo>(
        "Voice Channel Start Time Update",
        &[|s| s.table("Voice Channel Start Time Update")],
    );
    r.object::<ChannelPinsUpdate>("Channel Pins Update Event Fields");
    r.dispatch::<ChannelPinsUpdate>(
        "Channel Pins Update",
        &[|s| s.table("Channel Pins Update Event Fields")],
    );

    // Threads
    // newly_created is set when the thread was just created, and member when added to a
    // private thread
    r.dispatch::<Channel>(
        "Thread Create",
        &[|s| {
            let mut thread = s.schema("ThreadResponse");
            thread["newly_created"] = json!(true);
            thread["member"] = s.schema("ThreadMemberResponse");
            Ok(thread)
        }],
    );
    r.dispatch::<Channel>("Thread Update", &[|s| schema(s, "ThreadResponse")]);
    // Only id, guild_id, parent_id and type
    r.dispatch::<Channel>(
        "Thread Delete",
        &[|_| {
            Ok(json!({"id": SNOWFLAKE, "guild_id": SNOWFLAKE, "parent_id": SNOWFLAKE, "type": 11}))
        }],
    );
    r.object::<ThreadListSync>("Thread List Sync Event Fields");
    r.sample("Thread List Sync Event Fields", "threads", |s| {
        Ok(json!([s.schema("ThreadResponse")]))
    });
    r.dispatch::<ThreadListSync>(
        "Thread List Sync",
        &[|s| s.table("Thread List Sync Event Fields")],
    );
    r.extends::<ThreadMember>(
        "Thread Member Update Event Extra Fields",
        "ThreadMemberResponse",
    );
    r.dispatch::<ThreadMember>(
        "Thread Member Update",
        &[|s| s.table("Thread Member Update Event Extra Fields")],
    );
    r.object::<ThreadMembersUpdate>("Thread Members Update Event Fields");
    // Added members also carry the member and a (possibly null) presence
    r.sample("Thread Members Update Event Fields", "added_members", |s| {
        let mut member = s.schema("ThreadMemberResponse");
        member["member"] = s.schema("GuildMemberResponse");
        member["presence"] = s.table("Presence Update Event Fields")?;
        Ok(json!([member]))
    });
    r.dispatch::<ThreadMembersUpdate>(
        "Thread Members Update",
        &[|s| s.table("Thread Members Update Event Fields")],
    );

    // Entitlements
    r.dispatch::<Entitlement>(
        "Entitlement Create",
        &[|s| schema(s, "EntitlementResponse")],
    );
    r.dispatch::<Entitlement>(
        "Entitlement Update",
        &[|s| schema(s, "EntitlementResponse")],
    );
    r.dispatch::<Entitlement>(
        "Entitlement Delete",
        &[|s| schema(s, "EntitlementResponse")],
    );

    // Guilds
    r.extends::<Guild>("Guild Create Extra Fields", "GuildResponse");
    r.sample("Guild Create Extra Fields", "threads", |s| {
        Ok(json!([s.schema("ThreadResponse")]))
    });
    r.dispatch::<GuildCreate>(
        "Guild Create",
        &[
            |s| s.table("Guild Create Extra Fields"),
            |_| Ok(json!({"id": SNOWFLAKE, "unavailable": true})),
        ],
    );
    r.dispatch::<Guild>("Guild Update", &[|s| schema(s, "GuildResponse")]);
    r.dispatch::<UnavailableGuild>(
        "Guild Delete",
        &[
            |_| Ok(json!({"id": SNOWFLAKE, "unavailable": true})),
            |_| Ok(json!({"id": SNOWFLAKE})),
        ],
    );
    r.extends::<AuditLogEntry>(
        "Guild Audit Log Entry Create Event Extra Fields",
        "AuditLogEntryResponse",
    );
    r.dispatch::<AuditLogEntry>(
        "Guild Audit Log Entry Create",
        &[|s| s.table("Guild Audit Log Entry Create Event Extra Fields")],
    );
    r.object::<GuildUser>("Guild Ban Add Event Fields");
    r.dispatch::<GuildUser>(
        "Guild Ban Add",
        &[|s| s.table("Guild Ban Add Event Fields")],
    );
    r.object::<GuildUser>("Guild Ban Remove Event Fields");
    r.dispatch::<GuildUser>(
        "Guild Ban Remove",
        &[|s| s.table("Guild Ban Remove Event Fields")],
    );
    r.object::<GuildEmojisUpdate>("Guild Emojis Update Event Fields");
    r.dispatch::<GuildEmojisUpdate>(
        "Guild Emojis Update",
        &[|s| s.table("Guild Emojis Update Event Fields")],
    );
    r.object::<GuildStickersUpdate>("Guild Stickers Update Event Fields");
    r.dispatch::<GuildStickersUpdate>(
        "Guild Stickers Update",
        &[|s| s.table("Guild Stickers Update Event Fields")],
    );
    r.object::<GuildIntegrationsUpdate>("Guild Integrations Update Event Fields");
    r.dispatch::<GuildIntegrationsUpdate>(
        "Guild Integrations Update",
        &[|s| s.table("Guild Integrations Update Event Fields")],
    );
    r.extends::<Member>("Guild Member Add Extra Fields", "GuildMemberResponse");
    r.dispatch::<Member>(
        "Guild Member Add",
        &[|s| s.table("Guild Member Add Extra Fields")],
    );
    r.object::<GuildUser>("Guild Member Remove Event Fields");
    r.dispatch::<GuildUser>(
        "Guild Member Remove",
        &[|s| s.table("Guild Member Remove Event Fields")],
    );
    r.object::<Member>("Guild Member Update Event Fields");
    r.dispatch::<Member>(
        "Guild Member Update",
        &[|s| s.table("Guild Member Update Event Fields")],
    );
    r.object::<GuildMembersChunk>("Guild Members Chunk Event Fields");
    // The type is just array. It holds the IDs that were not found
    r.sample("Guild Members Chunk Event Fields", "not_found", |_| {
        Ok(json!([SNOWFLAKE]))
    });
    r.dispatch::<GuildMembersChunk>(
        "Guild Members Chunk",
        &[|s| s.table("Guild Members Chunk Event Fields")],
    );
    r.object::<GuildRole>("Guild Role Create Event Fields");
    r.dispatch::<GuildRole>(
        "Guild Role Create",
        &[|s| s.table("Guild Role Create Event Fields")],
    );
    r.object::<GuildRole>("Guild Role Update Event Fields");
    r.dispatch::<GuildRole>(
        "Guild Role Update",
        &[|s| s.table("Guild Role Update Event Fields")],
    );
    r.object::<GuildRoleDelete>("Guild Role Delete Event Fields");
    r.dispatch::<GuildRoleDelete>(
        "Guild Role Delete",
        &[|s| s.table("Guild Role Delete Event Fields")],
    );

    // Scheduled events
    const EVENTS: &[SampleFn] = &[
        |s| schema(s, "ScheduledEventResponse"),
        |s| schema(s, "ExternalScheduledEventResponse"),
        |s| schema(s, "StageScheduledEventResponse"),
        |s| schema(s, "VoiceScheduledEventResponse"),
    ];
    r.dispatch::<ScheduledEvent>("Guild Scheduled Event Create", EVENTS);
    r.dispatch::<ScheduledEvent>("Guild Scheduled Event Update", EVENTS);
    r.dispatch::<ScheduledEvent>("Guild Scheduled Event Delete", EVENTS);
    r.object::<GuildScheduledEventUser>("Guild Scheduled Event User Add Event Fields");
    r.dispatch::<GuildScheduledEventUser>(
        "Guild Scheduled Event User Add",
        &[|s| s.table("Guild Scheduled Event User Add Event Fields")],
    );
    r.object::<GuildScheduledEventUser>("Guild Scheduled Event User Remove Event Fields");
    r.dispatch::<GuildScheduledEventUser>(
        "Guild Scheduled Event User Remove",
        &[|s| s.table("Guild Scheduled Event User Remove Event Fields")],
    );

    // Soundboard
    r.dispatch::<SoundboardSound>(
        "Guild Soundboard Sound Create",
        &[|s| schema(s, "SoundboardSoundResponse")],
    );
    r.dispatch::<SoundboardSound>(
        "Guild Soundboard Sound Update",
        &[|s| schema(s, "SoundboardSoundResponse")],
    );
    r.object::<GuildSoundboardSoundDelete>("Guild Soundboard Sound Delete Event Fields");
    r.dispatch::<GuildSoundboardSoundDelete>(
        "Guild Soundboard Sound Delete",
        &[|s| s.table("Guild Soundboard Sound Delete Event Fields")],
    );
    r.object::<GuildSoundboardSounds>("Guild Soundboard Sounds Update Event Fields");
    r.dispatch::<GuildSoundboardSounds>(
        "Guild Soundboard Sounds Update",
        &[|s| s.table("Guild Soundboard Sounds Update Event Fields")],
    );
    r.object::<GuildSoundboardSounds>("Soundboard Sounds Event Fields");
    r.dispatch::<GuildSoundboardSounds>(
        "Soundboard Sounds",
        &[|s| s.table("Soundboard Sounds Event Fields")],
    );

    // Integrations (user is omitted; user in Integration is an Option)
    r.extends::<Integration>(
        "Integration Create Event Additional Fields",
        "DiscordIntegrationResponse",
    );
    r.dispatch::<Integration>(
        "Integration Create",
        &[|s| s.table("Integration Create Event Additional Fields")],
    );
    r.extends::<Integration>(
        "Integration Update Event Additional Fields",
        "DiscordIntegrationResponse",
    );
    r.dispatch::<Integration>(
        "Integration Update",
        &[|s| s.table("Integration Update Event Additional Fields")],
    );
    r.object::<IntegrationDelete>("Integration Delete Event Fields");
    r.dispatch::<IntegrationDelete>(
        "Integration Delete",
        &[|s| s.table("Integration Delete Event Fields")],
    );

    // Interactions (the fields of Interaction are matched against the examples in
    // developers/interactions/*.mdx by the unit tests in src/interaction)
    r.dispatch::<Interaction>(
        "Interaction Create",
        &[|_| {
            Ok(json!({
                "id": SNOWFLAKE,
                "application_id": SNOWFLAKE,
                "type": 2,
                "data": {"id": SNOWFLAKE, "name": "ping", "type": 1},
                "guild_id": SNOWFLAKE,
                "channel_id": SNOWFLAKE,
                "token": "1",
                "version": 1,
                "app_permissions": "8",
                "locale": "ja",
                "guild_locale": "ja",
                "entitlements": [],
                "authorizing_integration_owners": {"0": SNOWFLAKE},
                "context": 0
            }))
        }],
    );

    // Invites
    r.object::<InviteCreate>("Invite Create Event Fields");
    // The partial application of an invite (the same shape as in REST invites)
    r.sample("Invite Create Event Fields", "target_application", |s| {
        schema(s, "InviteApplicationResponse")
    });
    r.dispatch::<InviteCreate>(
        "Invite Create",
        &[|s| s.table("Invite Create Event Fields")],
    );
    r.object::<InviteDelete>("Invite Delete Event Fields");
    r.dispatch::<InviteDelete>(
        "Invite Delete",
        &[|s| s.table("Invite Delete Event Fields")],
    );

    // Messages
    r.extends::<Message>("Message Create Extra Fields", "MessageResponse");
    // Users with a partial member added
    r.sample("Message Create Extra Fields", "mentions", |s| {
        let mut user = s.schema("UserResponse");
        user["member"] = s.schema("GuildMemberResponse");
        Ok(json!([user]))
    });
    r.dispatch::<Message>(
        "Message Create",
        &[|s| s.table("Message Create Extra Fields")],
    );
    r.dispatch::<Message>(
        "Message Update",
        &[|s| s.table("Message Create Extra Fields")],
    );
    r.object::<MessageDelete>("Message Delete Event Fields");
    r.dispatch::<MessageDelete>(
        "Message Delete",
        &[|s| s.table("Message Delete Event Fields")],
    );
    r.object::<MessageDeleteBulk>("Message Delete Bulk Event Fields");
    r.dispatch::<MessageDeleteBulk>(
        "Message Delete Bulk",
        &[|s| s.table("Message Delete Bulk Event Fields")],
    );
    r.object::<MessageReaction>("Message Reaction Add Event Fields");
    r.sample("Message Reaction Add Event Fields", "emoji", partial_emoji);
    r.dispatch::<MessageReaction>(
        "Message Reaction Add",
        &[|s| s.table("Message Reaction Add Event Fields")],
    );
    r.object::<MessageReaction>("Message Reaction Remove Event Fields");
    r.sample(
        "Message Reaction Remove Event Fields",
        "emoji",
        partial_emoji,
    );
    r.dispatch::<MessageReaction>(
        "Message Reaction Remove",
        &[|s| s.table("Message Reaction Remove Event Fields")],
    );
    r.object::<MessageReactionRemoveAll>("Message Reaction Remove All Event Fields");
    r.dispatch::<MessageReactionRemoveAll>(
        "Message Reaction Remove All",
        &[|s| s.table("Message Reaction Remove All Event Fields")],
    );
    r.object::<MessageReactionRemoveEmoji>("Message Reaction Remove Emoji Event Fields");
    r.sample(
        "Message Reaction Remove Emoji Event Fields",
        "emoji",
        partial_emoji,
    );
    r.dispatch::<MessageReactionRemoveEmoji>(
        "Message Reaction Remove Emoji",
        &[|s| s.table("Message Reaction Remove Emoji Event Fields")],
    );
    r.object::<MessagePollVote>("Message Poll Vote Add Fields");
    r.dispatch::<MessagePollVote>(
        "Message Poll Vote Add",
        &[|s| s.table("Message Poll Vote Add Fields")],
    );
    r.object::<MessagePollVote>("Message Poll Vote Remove Fields");
    r.dispatch::<MessagePollVote>(
        "Message Poll Vote Remove",
        &[|s| s.table("Message Poll Vote Remove Fields")],
    );

    // Presences (the types are in presence())
    r.dispatch::<Presence>(
        "Presence Update",
        &[|s| s.table("Presence Update Event Fields")],
    );

    // Stages
    r.dispatch::<StageInstance>(
        "Stage Instance Create",
        &[|s| schema(s, "StageInstanceResponse")],
    );
    r.dispatch::<StageInstance>(
        "Stage Instance Update",
        &[|s| schema(s, "StageInstanceResponse")],
    );
    r.dispatch::<StageInstance>(
        "Stage Instance Delete",
        &[|s| schema(s, "StageInstanceResponse")],
    );

    // Subscriptions
    r.dispatch::<Subscription>(
        "Subscription Create",
        &[|s| schema(s, "SubscriptionResponse")],
    );
    r.dispatch::<Subscription>(
        "Subscription Update",
        &[|s| schema(s, "SubscriptionResponse")],
    );
    r.dispatch::<Subscription>(
        "Subscription Delete",
        &[|s| schema(s, "SubscriptionResponse")],
    );

    // Typing and users
    r.object::<TypingStart>("Typing Start Event Fields");
    r.dispatch::<TypingStart>("Typing Start", &[|s| s.table("Typing Start Event Fields")]);
    r.dispatch::<User>(
        "User Update",
        &[
            |s| schema(s, "UserResponse"),
            |s| schema(s, "UserPIIResponse"),
        ],
    );

    // Voice
    r.object::<VoiceChannelEffectSend>("Voice Channel Effect Send Event Fields");
    // A partial emoji (Unicode emojis have a null id; Emoji requires an id)
    r.sample(
        "Voice Channel Effect Send Event Fields",
        "emoji",
        partial_emoji,
    );
    r.values::<VoiceChannelEffectAnimationType>("Animation Types");
    r.dispatch::<VoiceChannelEffectSend>(
        "Voice Channel Effect Send",
        &[|s| s.table("Voice Channel Effect Send Event Fields")],
    );
    r.dispatch::<VoiceState>("Voice State Update", &[|s| schema(s, "VoiceStateResponse")]);
    r.object::<VoiceServerUpdate>("Voice Server Update Event Fields");
    r.dispatch::<VoiceServerUpdate>(
        "Voice Server Update",
        &[|s| s.table("Voice Server Update Event Fields")],
    );

    // Webhook
    r.object::<WebhooksUpdate>("Webhooks Update Event Fields");
    r.dispatch::<WebhooksUpdate>(
        "Webhooks Update",
        &[|s| s.table("Webhooks Update Event Fields")],
    );
}

/// Presences and activities.
fn presence(r: &mut DocsRegistry) {
    r.object::<Presence>("Presence Update Event Fields");
    r.object::<ClientStatus>("Client Status Object");
    r.object::<Activity>("Activity Structure");
    r.values::<ActivityKind>("Activity Types");
    r.values::<StatusDisplayType>("Status Display Types");
    r.object::<ActivityTimestamps>("Activity Timestamps");
    // The custom status emoji is the same type as the other partial emojis
    r.object::<PartialEmoji>("Activity Emoji");
    r.object::<ActivityParty>("Activity Party");
    r.object::<ActivityAssets>("Activity Assets");
    r.exclude_table(
        "Activity Asset Image",
        "the format of image strings (an asset ID or mp:...); \
         each field of ActivityAssets is a String",
    );
    r.object::<ActivitySecrets>("Activity Secrets");
    r.values::<ActivityFlags>("Activity Flags");
    // The sent shape (received ones are strings; ActivityButton reads both)
    r.object::<ActivityButton>("Activity Buttons");
}

/// Opcodes, close codes, intents, and the tables of gateway.mdx.
fn codes(r: &mut DocsRegistry) {
    r.exclude_table(
        "Payload Structure",
        "the envelope ({op, d, s, t}); owned by payload.rs in oxicord-gateway \
         (d is not read until needed)",
    );
    r.exclude_table(
        "Send Events",
        "the list of sent events; each event is checked with send",
    );
    r.exclude_table(
        "Receive Events",
        "the list of received events; each event is checked with dispatch / receive",
    );
    r.exclude_table(
        "Gateway URL Query String Params",
        "the query of the connection URL (not JSON); oxicord-gateway builds the URL",
    );
    r.object::<GatewayBot>("JSON Response");
    r.object::<SessionStartLimit>("Session Start Limit Structure");
    r.rows(crate::docs::INTENTS_TABLE, intents);

    r.values::<Opcode>("Gateway Opcodes");
    r.rows("Gateway Close Event Codes", close_codes);
    // Voice Opcodes / Voice Close Event Codes are in domains/voice.rs
    r.exclude_table(
        "HTTP Response Codes",
        "REST HTTP status codes; oxicord-rest handles them as StatusCode",
    );
    r.exclude_table(
        "JSON Error Codes",
        "the code of REST error bodies; Error in oxicord-rest keeps it as a number",
    );
    for table in ["RPC Error Codes", "RPC Close Event Codes"] {
        r.exclude_table(
            table,
            "for RPC (communication with the client); bots do not use it",
        );
    }
}

/// Checks that the intent values and each of their event names are known.
fn intents(_: &Sampler, table: &Table) -> Vec<String> {
    let mut problems = check_enum_values::<Intents>(&table.values());
    for row in &table.rows {
        for event in row[2].split_whitespace() {
            if !DispatchEventName::from(event).is_known() {
                problems.push(format!("{}: unknown event {event}", row[0]));
            }
        }
    }
    problems
}

/// Checks that the close codes are known and whether reconnecting is allowed matches the docs.
fn close_codes(_: &Sampler, table: &Table) -> Vec<String> {
    let mut problems = check_enum_values::<CloseCode>(&table.values());
    let Some(col) = table.column("Reconnect") else {
        return vec!["no Reconnect column".into()];
    };
    for (row, value) in table.rows.iter().zip(table.values()) {
        let Some(code) = value.as_u64().and_then(|v| u16::try_from(v).ok()) else {
            continue;
        };
        let expected = row[col] == "true";
        if CloseCode::from(code).can_reconnect() != expected {
            problems.push(format!("{code}: reconnect should be {expected}"));
        }
    }
    problems
}

/// Checks that [`RateLimitMetadata`] knows the `meta` type for each opcode.
fn rate_limit_metadata(s: &Sampler, table: &Table) -> Vec<String> {
    let mut problems = Vec::new();
    for row in &table.rows {
        let opcode = crate::docs::parse_value(&row[0]);
        let Some((_, url)) = crate::docs::links(&row[1]).into_iter().next() else {
            problems.push(format!("{opcode}: no link to the metadata"));
            continue;
        };
        let meta = match s.link(&url) {
            Ok(meta) => meta,
            Err(e) => {
                problems.push(format!("{opcode}: {e}"));
                continue;
            }
        };
        let sample = json!({"opcode": opcode, "retry_after": 1.5, "meta": meta});
        match serde_json::from_value::<RateLimited>(sample) {
            Ok(limited) if !matches!(limited.meta, RateLimitMetadata::Unknown(_)) => {}
            Ok(_) => problems.push(format!("{opcode}: meta is not typed")),
            Err(e) => problems.push(format!("{opcode}: {e}")),
        }
    }
    problems
}
