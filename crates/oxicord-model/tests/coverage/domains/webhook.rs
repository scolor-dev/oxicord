//! 分野: webhook (公式ドキュメントの webhook-events.mdx の表と例)
//!
//! Webhook Events (Discord から HTTP で届くイベント) の型を、公式ドキュメントの表と例と
//! 突き合わせる。表と例の名前には `Webhook Events: ` を前に付ける (docs.rs の `PREFIXES`)。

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

/// このリポジトリにないドキュメントへのリンク。同じものを表す仕様の型のサンプルを使う。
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
    // 封筒
    r.object::<WebhookEventPayload>("Webhook Events: Payload Structure");
    // 型の欄が値の表 (Webhook Types) へのリンク
    r.sample("Webhook Events: Payload Structure", "type", |_| {
        Ok(json!(1))
    });
    r.values::<WebhookPayloadType>("Webhook Events: Webhook Types");
    r.object::<WebhookEventBody>("Webhook Events: Event Body Object");
    // 説明のリンクが値の表 (Event Types) を指す。形は種類で変わる (JSON の値で持つ)
    r.sample("Webhook Events: Event Body Object", "data", |_| {
        Ok(json!({}))
    });
    r.values::<WebhookEventType>("Webhook Events: Event Types");

    // イベントの中身
    r.object::<ApplicationAuthorized>("Webhook Events: Application Authorized Structure");
    r.object::<ApplicationDeauthorized>("Webhook Events: Application Deauthorized Structure");
    r.object::<LobbyMessageDelete>("Webhook Events: Lobby Message Delete Structure");
    r.object::<LobbyMessage>("Webhook Events: Lobby Message Structure");
    // 型の欄が `object` だけで、説明にリンクがない (文字列の組)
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

/// 例は `"user": { // user data }` のようにユーザーを省いている。
fn user() -> Value {
    json!({
        "id": "111178765189277770",
        "username": "oxicord",
        "discriminator": "0",
        "global_name": null,
        "avatar": null
    })
}

/// 例の `promotion_id` は null。[`Entitlement`] は `None` を書き出さない (省いたのと同じ) ので、
/// 書き出したものと突き合わせられるように除く。
fn remove_null_promotion_id(v: &mut Value) {
    if let Some(data) = v["event"]["data"].as_object_mut() {
        data.remove("promotion_id");
    }
}

const PROMOTION_ID_NULL: &str =
    "例の promotion_id は null で、Entitlement は None を書き出さない (省いたのと同じ)";

const USER_OMITTED: &str = "例のユーザーは `// user data` と省略されている";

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

/// `GAME_DIRECT_MESSAGE_*` の中身の表を [`GameDirectMessage`] で確かめる。
///
/// [`GameDirectMessage`] は型を付けていない項目を `other` に残す (`#[serde(flatten)]`) ので、
/// 読み落としは見つからない。そこで、表の項目が `other` に落ちず、型の付いた項目で
/// 読まれていることを確かめる。`base` は「この型 + 表の項目」のときの元の仕様の型。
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
