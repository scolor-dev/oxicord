//! Domain: oauth2 (the tables and examples of oauth2.mdx in the official docs)
//!
//! The token URL (`POST /oauth2/token`) is not in the `OpenAPI` spec, so the response type
//! ([`AccessToken`]) is matched against the docs examples. Table and example names are prefixed
//! with `OAuth2: ` (`PREFIXES` in docs.rs).

use oxicord_model::{AccessToken, CurrentAuthorization, Known, OAuth2Scope};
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
        "a table of URLs. The API URLs are covered by CreateOauth2Token / RevokeOauth2Token in \
         oxicord-rest, the authorization URL by oauth2::AuthorizationUrl in oxicord-rest \
         (docs_only in tests/endpoints of oxicord-rest checks the table's API URLs)",
    );
    r.rows("OAuth2: OAuth2 Scopes", scopes);
    r.exclude_table(
        "OAuth2: Bot Auth Parameters",
        "the authorization URL query; covered by oauth2::AuthorizationUrl in oxicord-rest \
         (src/oauth2/tests.rs in oxicord-rest matches it against the docs URL examples)",
    );
    r.object::<CurrentAuthorization>("OAuth2: Response Structure");
}

/// Checks that every name in the scopes table (in the form `` `identify` ``) is a known
/// [`OAuth2Scope`] value.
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
            // Add fields missing from the example from the spec type's sample (fields in the
            // example are kept)
            fill(&mut v["guild"], "GuildResponse");
            for role in v["guild"]["roles"].as_array_mut().into_iter().flatten() {
                fill(role, "GuildRoleResponse");
                // A field from before API v8 (not sent in v10)
                role.as_object_mut().map(|r| r.remove("permissions_new"));
            }
            // Guild omits these two fields when they are null (it does not distinguish null from
            // omitted)
            let guild = v["guild"].as_object_mut().expect("guild");
            for key in ["max_presences", "widget_channel_id"] {
                if guild.get(key) == Some(&Value::Null) {
                    guild.remove(key);
                }
            }
        },
        "the example is old (before API v8): it lacks fields every guild and role has now (colors, \
         nsfw_level and so on) and has permissions_new, which v10 does not send. Guild omits the \
         two null fields",
    );
    r.example::<AccessToken>("OAuth2: Webhook Token Response Example");
    r.example::<CurrentAuthorization>("OAuth2: Example Authorization Information");
}

/// Adds the fields missing from `value` from the sample of the spec type `schema`.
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
