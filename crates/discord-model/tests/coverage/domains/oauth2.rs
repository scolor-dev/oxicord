//! 分野: oauth2 (公式ドキュメントの oauth2.mdx の表と例)
//!
//! トークンの URL (`POST /oauth2/token`) は仕様 (`OpenAPI`) にないので、応答の型
//! ([`AccessToken`]) をドキュメントの例と突き合わせる。表と例の名前には `OAuth2: ` を
//! 前に付ける (docs.rs の `PREFIXES`)。

use discord_model::{AccessToken, CurrentAuthorization, Known, OAuth2Scope};

use serde_json::Value;

use crate::docs::{Sampler, Table};
use crate::docs_registry::DocsRegistry;
use crate::spec;

pub fn register(r: &mut DocsRegistry) {
    tables(r);
    examples(r);
}

fn tables(r: &mut DocsRegistry) {
    r.exclude_table(
        "OAuth2: OAuth2 URLs",
        "URL の表。API の URL は discord-rest の CreateOauth2Token / RevokeOauth2Token が、\
         認可の URL は discord-rest の oauth2::AuthorizationUrl が受け持つ \
         (discord-rest の tests/endpoints の docs_only が、表の API の URL を確かめる)",
    );
    r.rows("OAuth2: OAuth2 Scopes", scopes);
    r.exclude_table(
        "OAuth2: Bot Auth Parameters",
        "認可の URL のクエリ。discord-rest の oauth2::AuthorizationUrl が受け持つ \
         (discord-rest の src/oauth2/tests.rs が、ドキュメントの URL の例と突き合わせる)",
    );
    r.object::<CurrentAuthorization>("OAuth2: Response Structure");
}

/// スコープの表の名前 (`` `identify` `` の形) が、すべて [`OAuth2Scope`] の知っている値か。
fn scopes(_: &Sampler, table: &Table) -> Vec<String> {
    let mut problems = Vec::new();
    if table.rows.is_empty() {
        problems.push("no rows".to_owned());
    }
    for row in &table.rows {
        let name = row[0].trim().trim_matches('`');
        if !OAuth2Scope::from(name).is_known() {
            problems.push(format!("unknown scope: {name}"));
        }
    }
    problems
}

fn examples(r: &mut DocsRegistry) {
    r.example::<AccessToken>("OAuth2: Access Token Response");
    r.example::<AccessToken>("OAuth2: Client Credentials Access Token Response");
    r.example::<AccessToken>("OAuth2: Extended Bot Authorization Access Token Example");
    r.fixup(
        |v| {
            // 例にない項目を、仕様の型のサンプルから足す (例にある項目はそのまま)
            fill(&mut v["guild"], "GuildResponse");
            for role in v["guild"]["roles"].as_array_mut().into_iter().flatten() {
                fill(role, "GuildRoleResponse");
                // API v8 より前の項目 (v10 では届かない)
                role.as_object_mut().map(|r| r.remove("permissions_new"));
            }
            // Guild はこの 2 つが null のとき項目ごと省いて書く (null と省略を区別しない)
            let guild = v["guild"].as_object_mut().expect("guild");
            for key in ["max_presences", "widget_channel_id"] {
                if guild.get(key) == Some(&Value::Null) {
                    guild.remove(key);
                }
            }
        },
        "例が古く (API v8 より前)、今のサーバーとロールに必ずある項目 (colors, nsfw_level など) が\
         なく、v10 では届かない permissions_new がある。null の 2 項目は Guild が省いて書く",
    );
    r.example::<AccessToken>("OAuth2: Webhook Token Response Example");
    r.example::<CurrentAuthorization>("OAuth2: Example Authorization Information");
}

/// `value` にない項目を、仕様の型 `schema` のサンプルから足す。
fn fill(value: &mut Value, schema: &str) {
    let Value::Object(sample) = spec::sample(spec::schema(schema), 0) else {
        return;
    };
    let Some(object) = value.as_object_mut() else {
        return;
    };
    for (key, v) in sample {
        object.entry(key).or_insert(v);
    }
}
