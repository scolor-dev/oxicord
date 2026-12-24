//! Domain: webhook (the tables and examples of webhook-events.mdx in the official docs)
//!
//! Matches the Webhook Events types (events Discord delivers over HTTP) against the tables and
//! examples of the official docs. Table and example names are prefixed with `Webhook Events: `
//! (`PREFIXES` in docs.rs).

use oxicord_model::{
    ApplicationAuthorized, ApplicationDeauthorized, Entitlement, GameDirectMessage, LobbyMessage,
    LobbyMessageDelete, WebhookEventBody, WebhookEventPayload, WebhookEventType,
    WebhookPayloadType,
};
use serde_json::{Map, Value, json};

use crate::docs::{Mode, Sampler, Table, parse_field};
use crate::docs_registry::DocsRegistry;
use crate::registry::check_object;

pub fn register(r: &mut DocsRegistry) {
    links(r);
    tables(r);
    examples(r);
}

/// Links to docs not in this repository. Uses the sample of the spec type that represents the
/// same thing.
fn links(r: &mut DocsRegistry) {
    r.link(
        "/developers/resources/user#user-object-user-structure",
        |s| Ok(s.schema("UserResponse")),
    );
    r.link(
        "/developers/resources/guild#guild-object-guild-structure",
        |s| Ok(s.schema("GuildResponse")),
    );
    r.link(
        "/developers/resources/message#message-object-message-activity-structure",
        |s| Ok(s.schema("MessageActivityResponse")),
    );
}

fn tables(r: &mut DocsRegistry) {
    // The envelope
    r.object::<WebhookEventPayload>("Webhook Events: Payload Structure");
    // The type cell links to a value table (Webhook Types)
    r.sample("Webhook Events: Payload Structure", "type", |_| {
        Ok(json!(1))
    });
    r.values::<WebhookPayloadType>("Webhook Events: Webhook Types");
    r.object::<WebhookEventBody>("Webhook Events: Event Body Object");
    // The link in the description points at a value table (Event Types). The shape depends on
    // the kind (held as a JSON value)
    r.sample("Webhook Events: Event Body Object", "data", |_| {
        Ok(json!({}))
    });
    r.values::<WebhookEventType>("Webhook Events: Event Types");

    // Event payloads
    r.object::<ApplicationAuthorized>("Webhook Events: Application Authorized Structure");
    r.object::<ApplicationDeauthorized>("Webhook Events: Application Deauthorized Structure");
    r.object::<LobbyMessageDelete>("Webhook Events: Lobby Message Delete Structure");
    r.object::<LobbyMessage>("Webhook Events: Lobby Message Structure");
    // The type cell is just `object` and the description has no link (string pairs)
    r.sample(
        "Webhook Events: Lobby Message Structure",
        "metadata",
        |_| Ok(json!({"1": "1"})),
    );
    r.rows("Webhook Events: Additional Fields", |s, t| {
        game_direct_message(s, t, Some("MessageResponse"))
    });
    r.rows("Webhook Events: SDK DM Message Structure", |s, t| {
        game_direct_message(s, t, None)
    });
}

/// The examples elide the user, as in `"user": { // user data }`.
fn user() -> Value {
    json!({
        "id": "111178765189277770",
        "username": "oxicord",
        "discriminator": "0",
        "global_name": null,
        "avatar": null
    })
}

/// `promotion_id` in the example is null. [`Entitlement`] does not write `None` (same as
/// omitted), so it is removed to allow matching against what is written.
fn remove_null_promotion_id(v: &mut Value) {
    if let Some(data) = v["event"]["data"].as_object_mut() {
        data.remove("promotion_id");
    }
}

const PROMOTION_ID_NULL: &str =
    "promotion_id in the example is null, and Entitlement does not write None (same as omitted)";

const USER_OMITTED: &str = "the example elides the user as `// user data`";

fn examples(r: &mut DocsRegistry) {
    r.webhook_example::<ApplicationAuthorized>(
        "Webhook Events: Application Authorized Example",
        "APPLICATION_AUTHORIZED",
    );
    r.fixup(|v| v["event"]["data"]["user"] = user(), USER_OMITTED);
    r.webhook_example::<ApplicationDeauthorized>(
        "Webhook Events: Application Deauthorized Example",
        "APPLICATION_DEAUTHORIZED",
    );
    r.fixup(|v| v["event"]["data"]["user"] = user(), USER_OMITTED);
    r.webhook_example::<Entitlement>(
        "Webhook Events: Entitlement Create Example",
        "ENTITLEMENT_CREATE",
    );
    r.fixup(remove_null_promotion_id, PROMOTION_ID_NULL);
    r.webhook_example::<Entitlement>(
        "Webhook Events: Entitlement Update Example",
        "ENTITLEMENT_UPDATE",
    );
    r.fixup(remove_null_promotion_id, PROMOTION_ID_NULL);
    r.webhook_example::<Entitlement>(
        "Webhook Events: Entitlement Delete Example",
        "ENTITLEMENT_DELETE",
    );
    r.fixup(remove_null_promotion_id, PROMOTION_ID_NULL);
    r.webhook_example::<LobbyMessage>(
        "Webhook Events: Lobby Message Create Example",
        "LOBBY_MESSAGE_CREATE",
    );
    r.fixup(|v| v["event"]["data"]["author"] = user(), USER_OMITTED);
    r.webhook_example::<LobbyMessage>(
        "Webhook Events: Lobby Message Update Example",
        "LOBBY_MESSAGE_UPDATE",
    );
    r.fixup(|v| v["event"]["data"]["author"] = user(), USER_OMITTED);
    r.webhook_example::<LobbyMessageDelete>(
        "Webhook Events: Lobby Message Delete Example",
        "LOBBY_MESSAGE_DELETE",
    );
    r.webhook_example::<GameDirectMessage>(
        "Webhook Events: Game Direct Message Create Example",
        "GAME_DIRECT_MESSAGE_CREATE",
    );
    r.fixup(|v| v["event"]["data"]["author"] = user(), USER_OMITTED);
    r.webhook_example::<GameDirectMessage>(
        "Webhook Events: Game Direct Message Update Example",
        "GAME_DIRECT_MESSAGE_UPDATE",
    );
    r.fixup(|v| v["event"]["data"]["author"] = user(), USER_OMITTED);
    r.webhook_example::<GameDirectMessage>(
        "Webhook Events: Game Direct Message Delete Example",
        "GAME_DIRECT_MESSAGE_DELETE",
    );
    r.fixup(|v| v["event"]["data"]["author"] = user(), USER_OMITTED);
}

/// Checks the payload tables of `GAME_DIRECT_MESSAGE_*` with [`GameDirectMessage`].
///
/// [`GameDirectMessage`] keeps untyped fields in `other` (`#[serde(flatten)]`), so unread fields
/// cannot be found. Instead, this checks that the table's fields do not fall into `other` and are
/// read by typed fields. `base` is the base spec type for "this type + the table's fields".
fn game_direct_message(s: &Sampler, table: &Table, base: Option<&str>) -> Vec<String> {
    let mut problems = Vec::new();
    for mode in [Mode::Full, Mode::Nulls, Mode::Required] {
        let sampler = Sampler {
            docs: s.docs,
            registry: s.registry,
            mode,
        };
        let mut sample = match base.map(|b| sampler.schema(b)) {
            Some(Value::Object(map)) => map,
            Some(other) => return vec![format!("base is not an object: {other}")],
            None => Map::new(),
        };
        match sampler.table(&table.name) {
            Ok(Value::Object(fields)) => sample.extend(fields),
            Ok(other) => return vec![format!("the sample is not an object: {other}")],
            Err(e) => return vec![format!("cannot make a sample: {e}")],
        }
        if mode == Mode::Required {
            for row in &table.rows {
                let (field, optional) = parse_field(&row[0]);
                if optional {
                    sample.remove(&field);
                }
            }
        }
        let sample = Value::Object(sample);
        if mode == Mode::Full {
            problems.extend(check_object::<GameDirectMessage>(&sample));
        }
        let message: GameDirectMessage = match serde_json::from_value(sample) {
            Ok(m) => m,
            Err(e) => {
                problems.push(format!("fails to decode ({mode:?}): {e}"));
                continue;
            }
        };
        for row in &table.rows {
            let (field, _) = parse_field(&row[0]);
            if message.other.contains_key(&field) {
                problems.push(format!("not typed (left in other): {field}"));
            }
        }
    }
    problems
}
