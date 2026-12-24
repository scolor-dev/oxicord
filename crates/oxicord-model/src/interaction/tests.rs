//! The examples from the official docs (developers/interactions/*.mdx, developers/components/reference.mdx)
//! can be read and written in the shape for sending.

use serde_json::json;

use super::*;
use crate::test_util::decode;
use crate::{
    ApplicationIntegrationType, AttachmentId, ChannelId, ChannelType, CommandId, Component,
    ComponentType, GuildId, Locale, MessageFlags, Nullable, Permissions, RoleId, TextDisplay,
    UserId,
};

#[test]
fn decodes_authorizing_integration_owners() {
    let owners: AuthorizingIntegrationOwners =
        serde_json::from_str(r#"{"0":"0","1":"53908099506183680"}"#).unwrap();
    assert_eq!(owners.guild_install, Some(GuildId::new(0)));
    assert_eq!(
        owners.user_install,
        Some(UserId::new(53_908_099_506_183_680))
    );
    assert_eq!(
        serde_json::to_string(&owners).unwrap(),
        r#"{"0":"0","1":"53908099506183680"}"#
    );
}

/// A slash command with a subcommand and a user option
/// (the Slash Command Interaction example in developers/interactions/application-commands.mdx, plus the current fields).
#[test]
fn decodes_slash_command_interaction() {
    let data = json!({
        "id": "771825006014889984",
        "name": "permissions",
        "type": 1,
        "guild_id": "290926798626357999",
        "options": [{
            "name": "user",
            "type": 2,
            "options": [{
                "name": "get",
                "type": 1,
                "options": [
                    { "name": "user", "type": 6, "value": "809850198683418695" },
                    { "name": "verbose", "type": 5, "value": true },
                    { "name": "limit", "type": 4, "value": 3 },
                    { "name": "ratio", "type": 10, "value": 0.5 }
                ]
            }]
        }],
        "resolved": {
            "users": {
                "809850198683418695": {
                    "avatar": "afc428077119df8aabbbd84b0dc90c74",
                    "bot": true,
                    "discriminator": "7302",
                    "id": "809850198683418695",
                    "public_flags": 0,
                    "username": "VoltyDemo"
                }
            }
        }
    });
    let interaction: Interaction = decode(json!({
        "type": 2,
        "token": "A_UNIQUE_TOKEN",
        "member": {
            "user": {
                "id": "53908232506183680",
                "username": "Mason",
                "avatar": "a_d5efa99b3eeaa7dd43acca82f5692432",
                "discriminator": "1337",
                "public_flags": 131141
            },
            "roles": ["539082325061836999"],
            "premium_since": null,
            "permissions": "2147483647",
            "pending": false,
            "nick": null,
            "mute": false,
            "joined_at": "2017-03-13T19:19:14.040000+00:00",
            "is_pending": false,
            "deaf": false
        },
        "id": "786008729715212338",
        "application_id": "775799577604522054",
        "guild_id": "290926798626357999",
        "guild": { "id": "290926798626357999", "locale": "en-US", "features": ["COMMUNITY"] },
        "channel_id": "645027906669510667",
        "channel": { "id": "645027906669510667", "type": 0, "name": "general", "guild_id": "290926798626357999" },
        "app_permissions": "442368",
        "guild_locale": "en-US",
        "locale": "ja",
        "version": 1,
        "entitlements": [],
        "authorizing_integration_owners": { "0": "290926798626357999" },
        "context": 0,
        "attachment_size_limit": 10_485_760,
        "data": data
    }));

    assert_eq!(interaction.kind, InteractionType::ApplicationCommand);
    assert_eq!(interaction.token.expose(), "A_UNIQUE_TOKEN");
    assert_eq!(interaction.author().unwrap().username, "Mason");
    assert_eq!(interaction.locale, Some(Locale::Japanese));
    assert_eq!(interaction.context, Some(InteractionContextType::Guild));
    assert!(
        interaction
            .app_permissions
            .contains(Permissions::ATTACH_FILES)
    );
    assert_eq!(
        interaction.authorizing_integration_owners.guild_install,
        Some(GuildId::new(290_926_798_626_357_999))
    );
    assert_eq!(
        interaction.member.as_ref().unwrap().permissions,
        Some(Permissions::from_bits(2_147_483_647))
    );

    let Some(InteractionData::Command(data)) = &interaction.data else {
        panic!("not a command: {:?}", interaction.data);
    };
    assert_eq!(data.id, CommandId::new(771_825_006_014_889_984));
    assert_eq!(data.kind, CommandType::ChatInput);
    let group = &data.options[0];
    assert_eq!(group.kind, CommandOptionType::SubCommandGroup);
    let args = &group.options[0].options;
    let user: UserId = args[0].value.as_ref().unwrap().as_id().unwrap();
    assert_eq!(user, UserId::new(809_850_198_683_418_695));
    assert_eq!(args[1].value, Some(CommandOptionValue::Boolean(true)));
    assert_eq!(args[2].value, Some(CommandOptionValue::Integer(3)));
    assert_eq!(args[3].value, Some(CommandOptionValue::Number(0.5)));
    let resolved = data.resolved.as_ref().unwrap();
    assert!(resolved.users[&user].bot);

    // Writing it out and reading it again gives the same result
    let again: Interaction = decode(serde_json::to_value(&interaction).unwrap());
    assert_eq!(again, interaction);
}

/// A button was clicked (the Button example in developers/components/reference.mdx, plus the message and so on).
#[test]
fn decodes_button_interaction_with_message() {
    let message = json!({
        "id": "1099999999999999999",
        "channel_id": "772908445358620702",
        "type": 0,
        "content": "",
        "author": { "id": "775799577604522054", "username": "MyBot", "discriminator": "0", "avatar": null, "bot": true },
        "attachments": [],
        "embeds": [],
        "mentions": [],
        "mention_roles": [],
        "pinned": false,
        "mention_everyone": false,
        "tts": false,
        "timestamp": "2025-05-16T22:51:16.692000+00:00",
        "edited_timestamp": null,
        "flags": 32768,
        "components": [{
            "type": 1,
            "id": 1,
            "components": [{ "type": 2, "id": 2, "style": 1, "label": "Click Me", "custom_id": "click_me" }]
        }]
    });
    let interaction: Interaction = decode(json!({
        "type": 3,
        "id": "1100000000000000000",
        "application_id": "775799577604522054",
        "token": "UNIQUE_TOKEN",
        "version": 1,
        "channel_id": "772908445358620702",
        "user": { "id": "167348773423415296", "username": "ian", "discriminator": "0", "avatar": null },
        "app_permissions": "442368",
        "locale": "en-US",
        "entitlements": [],
        "authorizing_integration_owners": { "1": "167348773423415296" },
        "context": 1,
        "attachment_size_limit": 10_485_760,
        "message": message,
        "data": { "component_type": 2, "id": 2, "custom_id": "click_me" }
    }));

    assert_eq!(interaction.author().unwrap().username, "ian");
    assert_eq!(interaction.context, Some(InteractionContextType::BotDm));
    let Some(InteractionData::Component(data)) = &interaction.data else {
        panic!("not a component: {:?}", interaction.data);
    };
    assert_eq!(data.component_type, ComponentType::Button);
    assert_eq!(data.custom_id, "click_me");
    assert_eq!(data.id, Some(2));
    assert!(data.values.is_empty());
    let message = interaction.message.as_ref().unwrap();
    assert_eq!(message.components[0].kind(), Some(ComponentType::ActionRow));
}

/// A select menu (the User Select example in developers/components/reference.mdx).
#[test]
fn decodes_user_select_data() {
    let data: InteractionData = decode(json!({
        "component_type": 5,
        "id": 2,
        "custom_id": "user_select",
        "values": ["1111111111111111111"],
        "resolved": {
            "members": {
                "1111111111111111111": {
                    "avatar": null, "banner": null, "collectibles": null,
                    "communication_disabled_until": null, "flags": 0,
                    "joined_at": "2025-05-16T22:51:16.692000+00:00", "nick": null,
                    "pending": false, "permissions": "2248473465835073", "premium_since": null,
                    "roles": ["2222222222222222222"]
                }
            },
            "users": {
                "1111111111111111111": {
                    "avatar": "d54e87d20539fe9aad2f2cebe56809a2", "bot": true,
                    "discriminator": "9062", "global_name": null,
                    "id": "1111111111111111111", "public_flags": 524_289, "username": "ExampleBot"
                }
            }
        }
    }));
    let InteractionData::Component(data) = data else {
        panic!("not a component: {data:?}");
    };
    assert_eq!(data.values, ["1111111111111111111"]);
    let resolved = data.resolved.unwrap();
    assert_eq!(
        resolved.members[&UserId::new(1_111_111_111_111_111_111)].roles,
        [RoleId::new(2_222_222_222_222_222_222)]
    );
}

/// A modal was submitted (the examples of each component in developers/components/reference.mdx, combined).
#[test]
fn decodes_modal_submit_interaction() {
    let data = json!({
        "custom_id": "game_feedback_modal",
        "components": [
            { "type": 18, "id": 1, "component": {
                "type": 4, "id": 2, "custom_id": "game_feedback",
                "value": "The recent changes to acceleration feel much better, but shadows still need help"
            } },
            { "type": 10, "id": 3 },
            { "type": 18, "id": 4, "component": { "type": 21, "id": 5, "custom_id": "class", "value": null } },
            { "type": 18, "id": 6, "component": { "type": 22, "id": 7, "custom_id": "days", "values": ["mon", "wed"] } },
            { "type": 18, "id": 8, "component": { "type": 23, "id": 9, "custom_id": "secret", "value": true } },
            { "type": 18, "id": 10, "component": { "type": 28, "id": 11, "custom_id": "color", "value": 16_711_680 } },
            { "type": 18, "id": 12, "component": { "type": 19, "id": 13, "custom_id": "file", "values": ["1300000000000000000"] } },
            { "type": 1, "id": 14, "components": [{ "type": 4, "id": 15, "custom_id": "legacy", "value": "old" }] }
        ],
        "resolved": {
            "attachments": {
                "1300000000000000000": {
                    "id": "1300000000000000000", "filename": "a.png", "size": 1024,
                    "url": "https://cdn.discordapp.com/ephemeral-attachments/1/2/a.png",
                    "proxy_url": "https://media.discordapp.net/ephemeral-attachments/1/2/a.png",
                    "content_type": "image/png", "ephemeral": true
                }
            }
        }
    });
    let interaction: Interaction = decode(json!({
        "type": 5,
        "id": "1100000000000000001",
        "application_id": "775799577604522054",
        "token": "UNIQUE_TOKEN",
        "version": 1,
        "guild_id": "772904309264089089",
        "channel_id": "772908445358620702",
        "member": {
            "user": { "id": "167348773423415296", "username": "ian", "discriminator": "0", "avatar": null },
            "roles": [], "joined_at": "2020-11-02T20:46:57.364000+00:00", "premium_since": null,
            "deaf": false, "mute": false, "pending": false, "nick": null, "avatar": null,
            "permissions": "274877906943"
        },
        "app_permissions": "442368",
        "locale": "en-US",
        "guild_locale": "en-US",
        "entitlements": [],
        "authorizing_integration_owners": { "0": "772904309264089089" },
        "context": 0,
        "attachment_size_limit": 10_485_760,
        "data": data
    }));

    let Some(InteractionData::ModalSubmit(data)) = &interaction.data else {
        panic!("not a modal: {:?}", interaction.data);
    };
    assert_eq!(data.custom_id, "game_feedback_modal");
    assert_eq!(
        data.component("game_feedback").unwrap().text(),
        Some("The recent changes to acceleration feel much better, but shadows still need help")
    );
    assert_eq!(data.components[1].kind, ComponentType::TextDisplay);
    assert_eq!(data.component("class").unwrap().value, None);
    assert_eq!(data.component("days").unwrap().values, ["mon", "wed"]);
    assert_eq!(data.component("secret").unwrap().checked(), Some(true));
    assert_eq!(data.component("color").unwrap().integer(), Some(0xFF_0000));
    let file = data.component("file").unwrap();
    let ids = file.attachment_ids();
    assert_eq!(ids, [AttachmentId::new(1_300_000_000_000_000_000)]);
    assert!(
        data.resolved
            .as_ref()
            .unwrap()
            .attachments
            .contains_key(&ids[0])
    );
    assert_eq!(data.component("legacy").unwrap().text(), Some("old"));
}

/// Autocomplete (the Autocomplete example in developers/interactions/application-commands.mdx, plus the current fields).
#[test]
fn decodes_autocomplete_interaction() {
    let interaction: Interaction = decode(json!({
        "type": 4,
        "id": "1100000000000000002",
        "application_id": "775799577604522054",
        "token": "UNIQUE_TOKEN",
        "version": 1,
        "channel_id": "772908445358620702",
        "user": { "id": "167348773423415296", "username": "ian", "discriminator": "0", "avatar": null },
        "app_permissions": "442368",
        "locale": "en-US",
        "entitlements": [],
        "authorizing_integration_owners": { "1": "167348773423415296" },
        "context": 2,
        "data": {
            "id": "816437322781949972",
            "name": "airhorn",
            "type": 1,
            "version": "847194950382780532",
            "options": [
                { "type": 4, "name": "volume", "value": 3 },
                { "type": 3, "name": "variant", "value": "data a user is typ", "focused": true }
            ]
        }
    }));
    assert_eq!(
        interaction.kind,
        InteractionType::ApplicationCommandAutocomplete
    );
    assert_eq!(
        interaction.context,
        Some(InteractionContextType::PrivateChannel)
    );
    let Some(InteractionData::Command(data)) = &interaction.data else {
        panic!("not a command: {:?}", interaction.data);
    };
    let focused = data.focused().unwrap();
    assert_eq!(focused.name, "variant");
    assert_eq!(
        focused.value.as_ref().and_then(CommandOptionValue::as_str),
        Some("data a user is typ")
    );
    assert!(!data.options[0].focused);
}

#[test]
fn decodes_ping_without_data() {
    let interaction: Interaction = decode(json!({
        "type": 1,
        "id": "1100000000000000003",
        "application_id": "775799577604522054",
        "token": "UNIQUE_TOKEN",
        "version": 1,
        "authorizing_integration_owners": {},
        "entitlements": []
    }));
    assert_eq!(interaction.kind, InteractionType::Ping);
    assert_eq!(interaction.data, None);
}

#[test]
fn hides_interaction_token_in_debug() {
    let token = InteractionToken::new("secret-token");
    assert_eq!(format!("{token:?}"), "InteractionToken(<redacted>)");
    assert_eq!(serde_json::to_value(&token).unwrap(), json!("secret-token"));
}

/// Creates a command with subcommands, allowed values, and localized names
/// (the Localization and Subcommands examples in developers/interactions/application-commands.mdx).
#[test]
fn encodes_command_definition() {
    let mut age = CommandOption::new(CommandOptionType::Integer, "age", "Your friend's age");
    age.name_localizations = Some(Localizations::from([(
        Locale::ChineseCn,
        "岁数".to_owned(),
    )]));
    age.description_localizations = Some(Localizations::from([(
        Locale::ChineseCn,
        "你朋友的岁数".to_owned(),
    )]));
    age.min_value = Some(1.into());
    age.max_value = Some(150.into());

    let mut style = CommandOption::new(CommandOptionType::String, "style", "Message style");
    style.required = true;
    style.choices = vec![
        CommandOptionChoice::new("Plain", "plain"),
        CommandOptionChoice {
            name_localizations: Some(Localizations::from([(Locale::Japanese, "派手".to_owned())])),
            ..CommandOptionChoice::new("Fancy", "fancy")
        },
    ];

    let mut wish = CommandOption::new(CommandOptionType::SubCommand, "wish", "Wish a friend");
    wish.options = vec![style, age];
    let mut channel = CommandOption::new(CommandOptionType::Channel, "channel", "Where to post");
    channel.channel_types = vec![ChannelType::GuildText];
    let mut post = CommandOption::new(CommandOptionType::SubCommand, "post", "Post the card");
    post.options = vec![channel];

    let command = EditCommand {
        name: Some("birthday".to_owned()),
        kind: Some(CommandType::ChatInput),
        description: Some("Wish a friend a happy birthday".to_owned()),
        name_localizations: Nullable::Value(Localizations::from([(
            Locale::ChineseCn,
            "生日".to_owned(),
        )])),
        options: Some(vec![wish, post]),
        default_member_permissions: Nullable::Value(Permissions::SEND_MESSAGES),
        integration_types: Some(vec![
            ApplicationIntegrationType::GuildInstall,
            ApplicationIntegrationType::UserInstall,
        ]),
        contexts: Some(vec![
            InteractionContextType::Guild,
            InteractionContextType::BotDm,
            InteractionContextType::PrivateChannel,
        ]),
        ..EditCommand::default()
    };

    let options = json!([
        {
            "type": 1,
            "name": "wish",
            "description": "Wish a friend",
            "options": [
                {
                    "type": 3,
                    "name": "style",
                    "description": "Message style",
                    "required": true,
                    "choices": [
                        { "name": "Plain", "value": "plain" },
                        { "name": "Fancy", "name_localizations": { "ja": "派手" }, "value": "fancy" }
                    ]
                },
                {
                    "type": 4,
                    "name": "age",
                    "name_localizations": { "zh-CN": "岁数" },
                    "description": "Your friend's age",
                    "description_localizations": { "zh-CN": "你朋友的岁数" },
                    "min_value": 1,
                    "max_value": 150
                }
            ]
        },
        {
            "type": 1,
            "name": "post",
            "description": "Post the card",
            "options": [
                { "type": 7, "name": "channel", "description": "Where to post", "channel_types": [0] }
            ]
        }
    ]);
    assert_eq!(
        serde_json::to_value(&command).unwrap(),
        json!({
            "type": 1,
            "name": "birthday",
            "name_localizations": { "zh-CN": "生日" },
            "description": "Wish a friend a happy birthday",
            "default_member_permissions": "2048",
            "integration_types": [0, 1],
            "contexts": [0, 1, 2],
            "options": options
        })
    );
}

#[test]
fn tells_absent_and_null_apart_in_edit_command() {
    let patch = EditCommand {
        default_member_permissions: Nullable::Null,
        ..EditCommand::default()
    };
    assert_eq!(
        serde_json::to_value(&patch).unwrap(),
        json!({ "default_member_permissions": null })
    );
    assert_eq!(
        serde_json::to_value(EditCommand::default()).unwrap(),
        json!({})
    );
}

/// An entry point command (the example in developers/interactions/application-commands.mdx).
#[test]
fn encodes_entry_point_command() {
    let command = EditCommand {
        name: Some("launch".to_owned()),
        description: Some("Launch Racing with Friends".to_owned()),
        kind: Some(CommandType::PrimaryEntryPoint),
        handler: Some(CommandHandler::DiscordLaunchActivity),
        ..EditCommand::default()
    };
    assert_eq!(
        serde_json::to_value(&command).unwrap(),
        json!({ "name": "launch", "description": "Launch Racing with Friends", "type": 4, "handler": 2 })
    );
}

/// A command list (the Retrieving localized commands example in developers/interactions/application-commands.mdx,
/// plus the fields always present when receiving).
#[test]
fn decodes_localized_command() {
    let command: ApplicationCommand = decode(json!({
        "id": "1000000000000000000",
        "application_id": "775799577604522054",
        "version": "1000000000000000001",
        "default_member_permissions": null,
        "name": "birthday",
        "type": 1,
        "description": "Wish a friend a happy birthday",
        "name_localized": "生日",
        "description_localized": "祝你朋友生日快乐",
        "contexts": null,
        "options": [{
            "name": "age",
            "type": 4,
            "description": "Your friend's age",
            "name_localized": "岁数",
            "description_localized": "你朋友的岁数"
        }]
    }));
    assert_eq!(command.name_localized.as_deref(), Some("生日"));
    assert_eq!(command.default_member_permissions, None);
    assert_eq!(command.contexts, None);
    assert!(!command.nsfw);
    assert_eq!(command.options[0].name_localized.as_deref(), Some("岁数"));
    assert!(!command.options[0].required);
}

#[test]
fn encodes_and_decodes_command_permissions() {
    let guild = GuildId::new(290_926_798_626_357_999);
    let body = EditCommandPermissions {
        permissions: vec![
            CommandPermission {
                id: CommandPermission::everyone(guild),
                kind: CommandPermissionType::Role,
                permission: false,
            },
            CommandPermission {
                id: CommandPermission::all_channels(guild),
                kind: CommandPermissionType::Channel,
                permission: true,
            },
        ],
    };
    assert_eq!(
        serde_json::to_value(&body).unwrap(),
        json!({ "permissions": [
            { "id": "290926798626357999", "type": 1, "permission": false },
            { "id": "290926798626357998", "type": 3, "permission": true }
        ] })
    );

    let permissions: GuildCommandPermissions = decode(json!({
        "id": "775799577604522054",
        "application_id": "775799577604522054",
        "guild_id": "290926798626357999",
        "permissions": [{ "id": "53908232506183680", "type": 2, "permission": true }]
    }));
    assert_eq!(permissions.permissions[0].kind, CommandPermissionType::User);
}

/// Responses (the examples in developers/interactions/receiving-and-responding.mdx and developers/components/reference.mdx).
#[test]
fn encodes_callback_responses() {
    let message = InteractionResponse::ChannelMessageWithSource(InteractionMessage {
        tts: Some(false),
        content: Some("Congrats on sending your command!".to_owned()),
        embeds: Some(Vec::new()),
        allowed_mentions: Some(crate::AllowedMentions::none()),
        ..InteractionMessage::default()
    });
    assert_eq!(
        serde_json::to_value(&message).unwrap(),
        json!({
            "type": 4,
            "data": {
                "tts": false,
                "content": "Congrats on sending your command!",
                "embeds": [],
                "allowed_mentions": { "parse": [] }
            }
        })
    );

    let deferred =
        InteractionResponse::DeferredChannelMessageWithSource(Some(InteractionMessage {
            flags: Some(MessageFlags::EPHEMERAL),
            ..InteractionMessage::default()
        }));
    assert_eq!(
        serde_json::to_value(&deferred).unwrap(),
        json!({ "type": 5, "data": { "flags": 64 } })
    );
    assert_eq!(
        serde_json::to_value(InteractionResponse::DeferredUpdateMessage).unwrap(),
        json!({ "type": 6 })
    );
    assert_eq!(
        serde_json::to_value(InteractionResponse::Pong).unwrap(),
        json!({ "type": 1 })
    );

    let update = InteractionResponse::UpdateMessage(InteractionMessage {
        flags: Some(MessageFlags::IS_COMPONENTS_V2),
        components: Some(vec![Component::TextDisplay(TextDisplay {
            id: None,
            content: "Done!".to_owned(),
        })]),
        ..InteractionMessage::default()
    });
    assert_eq!(
        serde_json::to_value(&update).unwrap(),
        json!({ "type": 7, "data": { "flags": 32768, "components": [{ "type": 10, "content": "Done!" }] } })
    );

    let autocomplete = InteractionResponse::AutocompleteResult(AutocompleteResult {
        choices: vec![
            CommandOptionChoice::new("Default", "default"),
            CommandOptionChoice::new("Reverb", "reverb"),
        ],
    });
    assert_eq!(
        serde_json::to_value(&autocomplete).unwrap(),
        json!({ "type": 8, "data": { "choices": [
            { "name": "Default", "value": "default" },
            { "name": "Reverb", "value": "reverb" }
        ] } })
    );

    assert_eq!(
        serde_json::to_value(InteractionResponse::LaunchActivity).unwrap(),
        json!({ "type": 12 })
    );
}

#[test]
fn round_trips_modal_response() {
    let raw = json!({
        "type": 9,
        "data": {
            "custom_id": "game_feedback_modal",
            "title": "Game Feedback",
            "components": [{
                "type": 18,
                "label": "What did you find interesting about the game?",
                "description": "Please give us as much detail as possible so we can improve the game!",
                "component": {
                    "type": 4,
                    "custom_id": "game_feedback",
                    "style": 2,
                    "min_length": 100,
                    "max_length": 4000,
                    "placeholder": "Write your feedback here...",
                    "required": true
                }
            }]
        }
    });
    let response: InteractionResponse = decode(raw.clone());
    let InteractionResponse::Modal(modal) = &response else {
        panic!("not a modal: {response:?}");
    };
    assert_eq!(modal.title, "Game Feedback");
    assert_eq!(modal.components[0].kind(), Some(ComponentType::Label));
    assert_eq!(serde_json::to_value(&response).unwrap(), raw);
}

#[test]
fn keeps_unknown_callback_type() {
    let raw = json!({ "type": 99, "data": { "x": 1 } });
    let response: InteractionResponse = decode(raw.clone());
    assert_eq!(response.kind(), Some(InteractionCallbackType::Unknown(99)));
    assert_eq!(serde_json::to_value(&response).unwrap(), raw);
}

#[test]
fn has_no_kind_when_callback_type_does_not_fit_in_u8() {
    // A `type` that does not fit in a u8 used to become `Unknown(255)`
    let raw = json!({ "type": 300 });
    let response: InteractionResponse = decode(raw.clone());
    assert_eq!(response.kind(), None);
    assert_eq!(serde_json::to_value(&response).unwrap(), raw);
}

/// The result of `with_response=true` (the Interaction Callback Response Object in developers/interactions/receiving-and-responding.mdx).
#[test]
fn decodes_callback_response() {
    let response: InteractionCallbackResponse = decode(json!({
        "interaction": {
            "id": "1100000000000000000",
            "type": 2,
            "response_message_id": "1100000000000000010",
            "response_message_loading": false,
            "response_message_ephemeral": true
        },
        "resource": {
            "type": 4,
            "message": {
                "id": "1100000000000000010",
                "channel_id": "772908445358620702",
                "type": 20,
                "content": "Hi",
                "author": { "id": "775799577604522054", "username": "MyBot", "discriminator": "0", "avatar": null, "bot": true },
                "attachments": [], "embeds": [], "mentions": [], "mention_roles": [],
                "pinned": false, "mention_everyone": false, "tts": false,
                "timestamp": "2025-05-16T22:51:16.692000+00:00", "edited_timestamp": null,
                "flags": 64, "components": []
            }
        }
    }));
    assert_eq!(response.interaction.response_message_ephemeral, Some(true));
    let resource = response.resource.unwrap();
    assert_eq!(
        resource.kind,
        InteractionCallbackType::ChannelMessageWithSource
    );
    assert_eq!(
        resource.message.unwrap().channel_id,
        ChannelId::new(772_908_445_358_620_702)
    );

    let launched: InteractionCallbackResponse = decode(json!({
        "interaction": { "id": "1100000000000000000", "type": 2, "activity_instance_id": "i-123" },
        "resource": { "type": 12, "activity_instance": { "id": "i-123" } }
    }));
    assert_eq!(
        launched.resource.unwrap().activity_instance.unwrap().id,
        "i-123"
    );
}
