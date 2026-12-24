//! Messages and their components can be read and written in the shape for sending.

use serde_json::json;

use super::*;
use crate::{EmojiId, PartialEmoji};

#[test]
fn decodes_full_message() {
    // The Message example from the official docs, plus the Gateway MESSAGE_CREATE fields,
    // attachments, embeds, components, and a reply
    let message: Message = serde_json::from_str(
        r#"{
      "reactions": [{
        "count": 1,
        "count_details": {"burst": 0, "normal": 1},
        "me": false,
        "me_burst": false,
        "emoji": {"id": null, "name": "🔥"},
        "burst_colors": []
      }],
      "attachments": [{
        "id": "1101",
        "filename": "cat.png",
        "size": 12345,
        "url": "https://cdn.discordapp.com/attachments/1/1101/cat.png",
        "proxy_url": "https://media.discordapp.net/attachments/1/1101/cat.png",
        "width": 640,
        "height": 480,
        "content_type": "image/png",
        "placeholder": "abc",
        "placeholder_version": 1,
        "flags": 8
      }],
      "tts": false,
      "embeds": [{
        "type": "rich",
        "title": "Hello, Embed!",
        "description": "This is an embedded message.",
        "color": 5793266,
        "fields": [{"name": "a", "value": "b", "inline": true}],
        "footer": {"text": "foot", "icon_url": "https://example.com/i.png", "proxy_icon_url": "https://media.discordapp.net/x"},
        "thumbnail": {"url": "https://example.com/t.png", "width": 80, "height": 80, "flags": 32}
      }],
      "timestamp": "2017-07-11T17:27:07.299000+00:00",
      "mention_everyone": false,
      "id": "334385199974967042",
      "pinned": false,
      "edited_timestamp": null,
      "author": {
        "username": "Mason",
        "discriminator": "9999",
        "id": "53908099506183680",
        "avatar": "a_bab14f271d565501444b2ca3be944b25",
        "global_name": null
      },
      "member": {
        "roles": ["41771983423143936"],
        "nick": null,
        "avatar": null,
        "banner": null,
        "joined_at": "2015-04-26T06:26:56.936000+00:00",
        "premium_since": null,
        "deaf": false,
        "mute": false,
        "flags": 0,
        "communication_disabled_until": null
      },
      "guild_id": "290926798626357250",
      "channel_type": 0,
      "mentions": [{
        "username": "nelly",
        "discriminator": "0",
        "id": "80351110224678912",
        "avatar": null,
        "global_name": "Nelly",
        "member": {
          "roles": [],
          "nick": "nel",
          "avatar": null,
          "banner": null,
          "joined_at": "2016-01-01T00:00:00+00:00",
          "premium_since": null,
          "deaf": false,
          "mute": false
        }
      }],
      "mention_roles": [],
      "content": "Supa Hot",
      "channel_id": "290926798999357250",
      "type": 19,
      "flags": 0,
      "components": [{
        "type": 1,
        "id": 1,
        "components": [
          {"type": 2, "id": 2, "style": 1, "label": "Click me", "custom_id": "click_one",
           "emoji": {"id": "41771983429993937", "name": "LUL", "animated": false}},
          {"type": 2, "id": 3, "style": 5, "label": "Docs", "url": "https://discord.com/developers/docs"}
        ]
      }, {
        "type": 1,
        "id": 4,
        "components": [{
          "type": 3,
          "id": 5,
          "custom_id": "class_select_1",
          "placeholder": "Choose a class",
          "min_values": 1,
          "max_values": 3,
          "options": [
            {"label": "Rogue", "value": "rogue", "description": "Sneak n stab",
             "emoji": {"name": "rogue", "id": "625891304148303894"}},
            {"label": "Mage", "value": "mage", "default": true}
          ]
        }]
      }],
      "message_reference": {
        "type": 0,
        "channel_id": "290926798999357250",
        "guild_id": "290926798626357250",
        "message_id": "306588351130107906"
      },
      "referenced_message": null,
      "nonce": "1234"
    }"#,
    )
    .unwrap();

    assert_eq!(message.kind, MessageType::Reply);
    assert_eq!(message.author.username, "Mason");
    assert_eq!(
        message.guild_id,
        Some(GuildId::new(290_926_798_626_357_250))
    );
    assert_eq!(message.channel_type, Some(ChannelType::GuildText));
    assert!(message.member.is_some());
    assert_eq!(message.mentions[0].user.username, "nelly");
    assert_eq!(
        message.mentions[0]
            .member
            .as_ref()
            .and_then(|m| m.nick.as_deref()),
        Some("nel")
    );
    assert_eq!(message.nonce, Some(Nonce::String("1234".into())));

    let attachment = &message.attachments[0];
    assert_eq!(attachment.size, 12345);
    assert!(attachment.flags.contains(AttachmentFlags::IS_SPOILER));

    let embed = &message.embeds[0];
    assert_eq!(embed.kind, Some(EmbedType::Rich));
    assert!(embed.fields[0].inline);
    let thumbnail = embed.thumbnail.as_ref().unwrap();
    assert_eq!(thumbnail.flags, Some(EmbedMediaFlags::IS_ANIMATED));

    let reaction = &message.reactions[0];
    assert_eq!(reaction.emoji.name.as_deref(), Some("🔥"));
    assert_eq!(reaction.count_details.normal, 1);

    let Component::ActionRow(row) = &message.components[0] else {
        panic!("not an action row: {:?}", message.components[0]);
    };
    let Component::Button(button) = &row.components[0] else {
        panic!("not a button");
    };
    assert_eq!(button.style, ButtonStyle::Primary);
    assert_eq!(button.custom_id.as_deref(), Some("click_one"));
    assert_eq!(
        button.emoji.as_ref().and_then(|e| e.id),
        Some(EmojiId::new(41_771_983_429_993_937))
    );
    assert_eq!(row.components[1].kind(), Some(ComponentType::Button));
    let Component::StringSelect(select) = &message.components[1].children()[0] else {
        panic!("not a string select");
    };
    assert_eq!(select.max_values, Some(3));
    assert!(select.options[1].default);
    assert_eq!(message.components[1].children()[0].id(), Some(5));

    let reference = message.message_reference.as_ref().unwrap();
    assert_eq!(reference.kind, MessageReferenceType::Default);
    assert_eq!(
        reference.message_id,
        Some(MessageId::new(306_588_351_130_107_906))
    );
    // null means "the source message was deleted"; a missing field means "unknown"
    assert_eq!(message.referenced_message, Nullable::Null);

    // Writing out what was read and reading it again gives the same result
    let again: Message = serde_json::from_value(serde_json::to_value(&message).unwrap()).unwrap();
    assert_eq!(again, message);
}

#[test]
fn decodes_components_v2_message() {
    // A components-only message (the Container example from the official docs, in the received shape)
    let message: Message = serde_json::from_str(
        r##"{
      "id": "1",
      "channel_id": "2",
      "author": {"id": "3", "username": "bot", "discriminator": "0", "avatar": null,
                 "global_name": null, "bot": true},
      "content": "",
      "timestamp": "2026-01-01T00:00:00+00:00",
      "edited_timestamp": null,
      "tts": false,
      "mention_everyone": false,
      "mentions": [],
      "mention_roles": [],
      "attachments": [],
      "embeds": [],
      "pinned": false,
      "type": 0,
      "flags": 32768,
      "components": [{
        "type": 17,
        "id": 1,
        "accent_color": 703487,
        "spoiler": false,
        "components": [
          {"type": 10, "id": 2, "content": "# You have encountered a wild coyote!"},
          {"type": 12, "id": 3, "items": [{
            "media": {
              "id": "1385714366398578822",
              "url": "https://websitewithopensourceimages/coyote.webp",
              "proxy_url": "https://images-ext-1.discordapp.net/external/x/coyote.webp",
              "width": 1024,
              "height": 768,
              "placeholder": "abc",
              "placeholder_version": 1,
              "content_type": "image/webp",
              "flags": 0,
              "content_scan_metadata": {"flags": 0}
            },
            "description": null,
            "spoiler": false
          }]},
          {"type": 14, "id": 4, "spacing": 2, "divider": false},
          {"type": 9, "id": 5,
           "components": [{"type": 10, "id": 6, "content": "What would you like to do?"}],
           "accessory": {"type": 11, "id": 7, "media": {"url": "attachment://coyote.png"},
                         "description": null, "spoiler": true}},
          {"type": 13, "id": 8, "file": {"url": "attachment://notes.txt", "attachment_id": "99"},
           "name": "notes.txt", "size": 42, "spoiler": false},
          {"type": 1, "id": 9, "components": [
            {"type": 2, "id": 10, "custom_id": "pet_coyote", "label": "Pet it!", "style": 1},
            {"type": 2, "id": 11, "custom_id": "run_away", "label": "Run away!", "style": 4}
          ]},
          {"type": 99, "id": 12, "something_new": true}
        ]
      }]
    }"##,
    )
    .unwrap();

    assert!(message.flags.contains(MessageFlags::IS_COMPONENTS_V2));
    let Component::Container(container) = &message.components[0] else {
        panic!("not a container");
    };
    assert_eq!(container.accent_color, Some(703_487));
    let kinds: Vec<_> = container
        .components
        .iter()
        .filter_map(Component::kind)
        .collect();
    assert_eq!(
        kinds,
        [
            ComponentType::TextDisplay,
            ComponentType::MediaGallery,
            ComponentType::Separator,
            ComponentType::Section,
            ComponentType::File,
            ComponentType::ActionRow,
            ComponentType::Unknown(99),
        ]
    );
    let Component::MediaGallery(gallery) = &container.components[1] else {
        panic!("not a media gallery");
    };
    assert_eq!(gallery.items[0].media.width, Some(1024));
    let Component::Separator(separator) = &container.components[2] else {
        panic!("not a separator");
    };
    assert!(!separator.divider);
    assert_eq!(separator.spacing, Some(SeparatorSpacing::Large));
    let Component::Section(section) = &container.components[3] else {
        panic!("not a section");
    };
    let Component::Thumbnail(thumbnail) = section.accessory.as_ref() else {
        panic!("not a thumbnail");
    };
    assert!(thumbnail.spoiler);
    let Component::File(file) = &container.components[4] else {
        panic!("not a file");
    };
    assert_eq!(file.file.attachment_id, Some(crate::AttachmentId::new(99)));
    // Unknown types are kept, not discarded, and written out as-is
    assert_eq!(container.components[6].id(), Some(12));
    let written = serde_json::to_value(&message).unwrap();
    assert_eq!(
        written["components"][0]["components"][6],
        json!({"type": 99, "id": 12, "something_new": true})
    );
    assert_eq!(written["components"][0]["type"], json!(17));
}

#[test]
fn encodes_components_v2_request() {
    // The Container example from the official docs (the shape for sending)
    let request = CreateMessage {
        flags: Some(MessageFlags::IS_COMPONENTS_V2),
        components: Some(vec![Component::Container(Container {
            accent_color: Some(703_487),
            components: vec![
                Component::TextDisplay(TextDisplay {
                    content: "# You have encountered a wild coyote!".into(),
                    ..TextDisplay::default()
                }),
                Component::MediaGallery(MediaGallery {
                    items: vec![MediaGalleryItem {
                        media: UnfurledMedia {
                            url: "https://websitewithopensourceimages/coyote.webp".into(),
                            ..UnfurledMedia::default()
                        },
                        ..MediaGalleryItem::default()
                    }],
                    ..MediaGallery::default()
                }),
                Component::ActionRow(ActionRow {
                    components: vec![Component::Button(Button {
                        id: None,
                        style: ButtonStyle::Primary,
                        label: Some("Pet it!".into()),
                        emoji: None,
                        custom_id: Some("pet_coyote".into()),
                        sku_id: None,
                        url: None,
                        disabled: false,
                    })],
                    ..ActionRow::default()
                }),
            ],
            ..Container::default()
        })]),
        ..CreateMessage::default()
    };
    assert_eq!(
        serde_json::to_value(&request).unwrap(),
        json!({
          "flags": 32768,
          "components": [{
            "type": 17,
            "accent_color": 703_487,
            "components": [
              {"type": 10, "content": "# You have encountered a wild coyote!"},
              {"type": 12, "items": [{"media": {"url": "https://websitewithopensourceimages/coyote.webp"}}]},
              {"type": 1, "components": [
                {"type": 2, "style": 1, "label": "Pet it!", "custom_id": "pet_coyote"}
              ]}
            ]
          }]
        })
    );
}

#[test]
fn encodes_create_message() {
    // The Create Message example from the official docs, plus reply and mention settings
    let request = CreateMessage {
        content: Some("Hello, World!".into()),
        tts: Some(false),
        embeds: Some(vec![Embed {
            title: Some("Hello, Embed!".into()),
            description: Some("This is an embedded message.".into()),
            ..Embed::default()
        }]),
        allowed_mentions: Some(AllowedMentions::none()),
        message_reference: Some(MessageReference {
            message_id: Some(MessageId::new(306_588_351_130_107_906)),
            fail_if_not_exists: Some(false),
            ..MessageReference::default()
        }),
        nonce: Some(Nonce::Integer(42)),
        enforce_nonce: Some(true),
        ..CreateMessage::default()
    };
    assert_eq!(
        serde_json::to_value(&request).unwrap(),
        json!({
          "content": "Hello, World!",
          "tts": false,
          "embeds": [{"title": "Hello, Embed!", "description": "This is an embedded message."}],
          "allowed_mentions": {"parse": []},
          "message_reference": {"type": 0, "message_id": "306588351130107906", "fail_if_not_exists": false},
          "nonce": 42,
          "enforce_nonce": true
        })
    );
}

#[test]
fn encodes_edit_message_clearing_content() {
    // When switching to a components-only message, set content and poll to null and make embeds empty
    let edit = EditMessage {
        content: Nullable::Null,
        embeds: Some(Vec::new()),
        flags: Some(MessageFlags::IS_COMPONENTS_V2),
        poll: Nullable::Null,
        ..EditMessage::default()
    };
    assert_eq!(
        serde_json::to_value(&edit).unwrap(),
        json!({"content": null, "embeds": [], "flags": 32768, "poll": null})
    );
    assert_eq!(
        serde_json::to_value(EditMessage::default()).unwrap(),
        json!({})
    );
}

#[test]
fn decodes_poll() {
    // The Poll shape from the official docs (with answer emojis and results)
    let poll: Poll = serde_json::from_value(json!({
      "question": {"text": "What is your favorite color?"},
      "answers": [
        {"answer_id": 1, "poll_media": {"text": "Red", "emoji": {"id": null, "name": "🟥"}}},
        {"answer_id": 2, "poll_media": {"text": "Blurple", "emoji": {"id": "41771983429993937", "name": "blurple", "animated": false}}}
      ],
      "expiry": "2026-01-02T00:00:00.000000+00:00",
      "allow_multiselect": false,
      "layout_type": 1,
      "results": {
        "is_finalized": false,
        "answer_counts": [{"id": 1, "count": 3, "me_voted": true}]
      }
    }))
    .unwrap();
    assert_eq!(poll.layout_type, PollLayoutType::Default);
    assert_eq!(poll.answers[1].answer_id, Some(2));
    assert_eq!(
        poll.answers[0]
            .poll_media
            .emoji
            .as_ref()
            .and_then(|e| e.name.as_deref()),
        Some("🟥")
    );
    let results = poll.results.unwrap();
    assert!(!results.is_finalized);
    assert_eq!(results.answer_counts[0].count, 3);
    assert!(poll.expiry.is_some());
}

#[test]
fn encodes_create_poll() {
    let poll = CreatePoll {
        question: PollMedia {
            text: Some("What is your favorite color?".into()),
            emoji: None,
        },
        answers: vec![PollAnswer {
            answer_id: None,
            poll_media: PollMedia {
                text: Some("Red".into()),
                emoji: Some(PartialEmoji {
                    id: None,
                    name: Some("🟥".into()),
                    animated: false,
                }),
            },
        }],
        duration: Some(24),
        ..CreatePoll::default()
    };
    assert_eq!(
        serde_json::to_value(&poll).unwrap(),
        json!({
          "question": {"text": "What is your favorite color?"},
          "answers": [{"poll_media": {"text": "Red", "emoji": {"id": null, "name": "🟥", "animated": false}}}],
          "duration": 24
        })
    );
}

#[test]
fn decodes_forwarded_message_and_interaction_metadata() {
    let message: Message = serde_json::from_value(json!({
      "id": "10", "channel_id": "20",
      "author": {"id": "30", "username": "u", "discriminator": "0", "avatar": null, "global_name": null},
      "content": "", "timestamp": "2026-01-01T00:00:00+00:00", "edited_timestamp": null,
      "tts": false, "mention_everyone": false, "mentions": [], "mention_roles": [],
      "attachments": [], "embeds": [], "pinned": false, "type": 0, "flags": 16384,
      "components": [],
      "message_reference": {"type": 1, "channel_id": "21", "message_id": "11", "guild_id": "40"},
      "message_snapshots": [{"message": {
        "type": 0, "content": "original", "mentions": [], "mention_roles": [],
        "attachments": [], "embeds": [], "timestamp": "2025-12-31T00:00:00+00:00",
        "edited_timestamp": null, "flags": 0, "components": []
      }}],
      "interaction_metadata": {
        "id": "50", "type": 5,
        "user": {"id": "30", "username": "u", "discriminator": "0", "avatar": null, "global_name": null},
        "authorizing_integration_owners": {"0": "40", "1": "30"},
        "triggering_interaction_metadata": {
          "id": "49", "type": 3, "authorizing_integration_owners": {"0": "40"},
          "interacted_message_id": "9"
        }
      }
    }))
    .unwrap();
    assert!(message.flags.contains(MessageFlags::HAS_SNAPSHOT));
    assert_eq!(
        message.message_reference.as_ref().unwrap().kind,
        MessageReferenceType::Forward
    );
    assert_eq!(message.message_snapshots[0].message.content, "original");
    assert_eq!(message.referenced_message, Nullable::Absent);
    let metadata = message.interaction_metadata.unwrap();
    assert_eq!(metadata.kind, InteractionType::ModalSubmit);
    assert_eq!(
        metadata.authorizing_integration_owners.user_install,
        Some(UserId::new(30))
    );
    let trigger = metadata.triggering_interaction_metadata.unwrap();
    assert_eq!(trigger.kind, InteractionType::MessageComponent);
    assert_eq!(trigger.interacted_message_id, Some(MessageId::new(9)));
}

#[test]
fn decodes_null_resolved_maps() {
    let resolved: Resolved = serde_json::from_value(json!({"users": null, "roles": {}})).unwrap();
    assert!(resolved.users.is_empty());
    assert!(resolved.roles.is_empty());
}

#[test]
fn rejects_component_without_type() {
    assert!(serde_json::from_value::<Component>(json!({"id": 1})).is_err());
}

#[test]
fn has_no_kind_when_component_type_does_not_fit_in_u8() {
    // A `type` that does not fit in a u8 used to become `Unknown(255)`
    let component: Component = serde_json::from_value(json!({"type": 300})).unwrap();
    assert!(matches!(component, Component::Unknown(_)));
    assert_eq!(component.kind(), None);
}
