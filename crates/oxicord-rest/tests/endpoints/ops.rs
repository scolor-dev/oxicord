//! The list of spec operations (endpoints) and their samples.

use std::collections::BTreeMap;
use std::sync::LazyLock;

use serde_json::{Map, Value, json};

use crate::spec::{self, SPEC};

/// One spec operation.
pub struct Op {
    pub id: &'static str,
    /// Uppercase (`GET`, etc.).
    pub method: String,
    /// The spec's path (`/guilds/{guild_id}`, etc.).
    pub path: &'static str,
    pub op: &'static Value,
    /// The parameters of the path and the operation (`in` is `path` / `query`).
    pub params: Vec<&'static Value>,
}

impl Op {
    pub fn param(&self, location: &str, name: &str) -> Option<&'static Value> {
        self.params
            .iter()
            .find(|p| p["in"] == location && p["name"] == name)
            .copied()
    }

    pub fn names(&self, location: &str) -> Vec<&'static str> {
        self.params
            .iter()
            .filter(|p| p["in"] == location)
            .filter_map(|p| p["name"].as_str())
            .collect()
    }

    /// The body type for each `Content-Type`.
    pub fn body(&self, content_type: &str) -> Option<&'static Value> {
        self.op
            .get("requestBody")?
            .get("content")?
            .get(content_type)?
            .get("schema")
    }

    pub fn has_body(&self) -> bool {
        self.op.get("requestBody").is_some()
    }

    /// Success (2xx) responses: `(status code, Content-Type and type)`. None if there is no body.
    pub fn successes(&self) -> Vec<(&'static str, Option<(&'static str, &'static Value)>)> {
        let Some(responses) = self.op["responses"].as_object() else {
            return Vec::new();
        };
        responses
            .iter()
            .filter(|(code, _)| code.starts_with('2'))
            .map(|(code, r)| {
                let content = r
                    .get("content")
                    .and_then(Value::as_object)
                    .and_then(|c| c.iter().next().map(|(t, v)| (t.as_str(), &v["schema"])));
                (code.as_str(), content)
            })
            .collect()
    }

    /// Each choice of `security` (`BotToken` / `OAuth2` / empty = no authentication).
    pub fn security(&self) -> Vec<Vec<&'static str>> {
        self.op["security"]
            .as_array()
            .map(|choices| {
                choices
                    .iter()
                    .map(|c| {
                        c.as_object()
                            .map(|o| o.keys().map(String::as_str).collect())
                            .unwrap_or_default()
                    })
                    .collect()
            })
            .unwrap_or_default()
    }
}

/// Every spec operation (in `operationId` order).
pub static OPS: LazyLock<BTreeMap<&'static str, Op>> = LazyLock::new(|| {
    let mut out = BTreeMap::new();
    let paths = SPEC["paths"].as_object().expect("paths");
    for (path, item) in paths {
        let shared: Vec<&Value> = item
            .get("parameters")
            .and_then(Value::as_array)
            .map(|p| p.iter().collect())
            .unwrap_or_default();
        for (method, op) in item.as_object().expect("path item") {
            if method == "parameters" {
                continue;
            }
            let id = op["operationId"].as_str().expect("operationId");
            let mut params = shared.clone();
            if let Some(own) = op.get("parameters").and_then(Value::as_array) {
                params.extend(own);
            }
            out.insert(
                id,
                Op {
                    id,
                    method: method.to_uppercase(),
                    path: path.as_str(),
                    op,
                    params,
                },
            );
        }
    }
    out
});

/// Examples of a type. Types with choices (`oneOf` / `anyOf`) get one per choice, and arrays of choices one per choice too.
///
/// `$ref` is followed first (to fill in every field, to the same depth as the oxicord-model type checks).
pub fn samples(schema: &'static Value) -> Vec<Value> {
    let schema = resolve(schema);
    if let Some(choices) = choices(schema) {
        return choices
            .into_iter()
            .map(|c| spec::sample(resolve(c), 0))
            .collect();
    }
    let is_array = match &schema["type"] {
        Value::String(t) => t == "array",
        Value::Array(ts) => ts.iter().any(|t| t == "array"),
        _ => false,
    };
    if is_array && let Some(choices) = choices(&schema["items"]) {
        return choices
            .into_iter()
            .map(|c| json!([spec::sample(resolve(c), 0)]))
            .collect();
    }
    vec![spec::sample(schema, 0)]
}

/// The type X for `{"$ref": "#/components/schemas/X"}`.
fn resolve(schema: &'static Value) -> &'static Value {
    match schema
        .get("$ref")
        .and_then(Value::as_str)
        .and_then(|r| r.strip_prefix("#/components/schemas/"))
    {
        Some(name) => resolve(spec::schema(name)),
        None => schema,
    }
}

/// The non-null choices. None for a type without choices.
fn choices(schema: &'static Value) -> Option<Vec<&'static Value>> {
    let list = schema
        .get("oneOf")
        .or_else(|| schema.get("anyOf"))?
        .as_array()?;
    Some(
        list.iter()
            .filter(|c| c.get("type").and_then(Value::as_str) != Some("null"))
            .collect(),
    )
}

/// The field names of a multipart type (also looking inside `allOf`): `(non-file fields, file fields)`.
pub fn multipart_fields(schema: &'static Value) -> (Vec<String>, Vec<String>) {
    let mut fields = Vec::new();
    let mut files = Vec::new();
    collect_fields(schema, &mut fields, &mut files);
    (fields, files)
}

fn collect_fields(schema: &'static Value, fields: &mut Vec<String>, files: &mut Vec<String>) {
    if let Some(parts) = schema.get("allOf").and_then(Value::as_array) {
        for part in parts {
            collect_fields(part, fields, files);
        }
    }
    if let Some(props) = schema.get("properties").and_then(Value::as_object) {
        for (name, prop) in props {
            if is_binary(prop) {
                files.push(name.clone());
            } else {
                fields.push(name.clone());
            }
        }
    }
}

pub fn is_binary(schema: &Value) -> bool {
    schema.get("contentEncoding").and_then(Value::as_str) == Some("binary")
}

/// Removes the file fields from an example of a multipart-only body (files are passed separately).
pub fn without_files(sample: Value, schema: &'static Value) -> Value {
    let (_, files) = multipart_fields(schema);
    match sample {
        Value::Object(map) => Value::Object(
            map.into_iter()
                .filter(|(k, _)| !files.contains(k))
                .collect::<Map<_, _>>(),
        ),
        v => v,
    }
}
