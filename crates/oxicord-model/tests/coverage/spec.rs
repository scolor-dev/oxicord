//! Reads the official `OpenAPI` spec and builds a sample JSON value with every field filled in
//! for each type.

use std::sync::LazyLock;

use serde_json::{Map, Value, json};

/// The `OpenAPI` spec (spec/discord-openapi.json).
pub static SPEC: LazyLock<Value> = LazyLock::new(|| {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../spec/discord-openapi.json"
    );
    let text = std::fs::read_to_string(path).expect("failed to read the vendored spec");
    serde_json::from_str(&text).expect("the vendored spec is not valid JSON")
});

pub fn schemas() -> &'static Map<String, Value> {
    SPEC["components"]["schemas"]
        .as_object()
        .expect("components.schemas")
}

pub fn schema(name: &str) -> &'static Value {
    schemas()
        .get(name)
        .unwrap_or_else(|| panic!("schema {name} is not in the spec"))
}

fn resolve(reference: &str) -> (&'static str, &'static Value) {
    let name = reference
        .strip_prefix("#/components/schemas/")
        .unwrap_or_else(|| panic!("unsupported $ref {reference}"));
    let (name, value) = schemas()
        .get_key_value(name)
        .unwrap_or_else(|| panic!("schema {name} is not in the spec"));
    (name.as_str(), value)
}

/// The spec name of `schema` (if it is a value inside `components.schemas`).
fn name_of(schema: &Value) -> Option<&'static str> {
    schemas()
        .iter()
        .find(|(_, v)| std::ptr::eq(*v, schema))
        .map(|(k, _)| k.as_str())
}

/// Below this depth, nested types are built with required fields only (so recursive types
/// terminate).
const FULL_DEPTH: usize = 3;
/// Nothing is built below this depth (components nest deeply: message -> forwarded snapshot ->
/// component -> ...).
const MAX_DEPTH: usize = 16;

/// Builds an example value of `schema`. When `full`, every optional field is filled in too.
pub fn sample(schema: &Value, depth: usize) -> Value {
    sample_named(schema, name_of(schema), depth, depth <= FULL_DEPTH)
}

fn sample_inner(schema: &Value, depth: usize, full: bool) -> Value {
    sample_named(schema, None, depth, full)
}

/// `name` is the spec name of `schema` (if known).
fn sample_named(schema: &Value, name: Option<&str>, depth: usize, full: bool) -> Value {
    assert!(depth <= MAX_DEPTH, "schema nests too deeply: {schema}");

    if let Some(reference) = schema.get("$ref").and_then(Value::as_str) {
        let (name, resolved) = resolve(reference);
        return sample_named(resolved, Some(name), depth + 1, full && depth < FULL_DEPTH);
    }
    if let Some(value) = schema.get("const") {
        return value.clone();
    }
    if let Some(values) = schema.get("enum").and_then(Value::as_array)
        && let Some(first) = values.iter().find(|v| !v.is_null())
    {
        return first.clone();
    }
    if let Some(parts) = schema.get("allOf").and_then(Value::as_array) {
        let mut merged = Map::new();
        let mut other = None;
        for part in parts {
            match sample_inner(part, depth, full) {
                Value::Object(obj) => merged.extend(obj),
                v => other = Some(v),
            }
        }
        if !merged.is_empty() || schema.get("properties").is_some() {
            if let Value::Object(own) = object_sample(schema, name, depth, full) {
                merged.extend(own);
            }
            return Value::Object(merged);
        }
        return other.unwrap_or(Value::Null);
    }
    for key in ["oneOf", "anyOf"] {
        if let Some(choices) = schema.get(key).and_then(Value::as_array) {
            // The first non-null choice (for an enum of constants, the first value)
            let choice = choices
                .iter()
                .find(|c| c.get("type").and_then(Value::as_str) != Some("null"))
                .unwrap_or(&choices[0]);
            return sample_inner(choice, depth, full);
        }
    }

    match primary_type(schema) {
        Some("object") => object_sample(schema, name, depth, full),
        Some("array") => {
            let item = schema.get("items").cloned().unwrap_or(json!({}));
            Value::Array(vec![sample_inner(&item, depth + 1, full)])
        }
        Some("string") => string_sample(schema),
        Some("integer") => integer_sample(schema),
        Some("number") => json!(1.5),
        Some("boolean") => json!(true),
        Some("null") => Value::Null,
        _ if schema.get("properties").is_some() => object_sample(schema, name, depth, full),
        // No type given (anything goes)
        _ => json!("any"),
    }
}

/// If `type` is an array (such as ["string", "null"]), the first entry that is not null.
fn primary_type(schema: &Value) -> Option<&str> {
    match schema.get("type")? {
        Value::String(t) => Some(t),
        Value::Array(ts) => ts.iter().filter_map(Value::as_str).find(|t| *t != "null"),
        _ => None,
    }
}

fn object_sample(schema: &Value, name: Option<&str>, depth: usize, full: bool) -> Value {
    let mut out = Map::new();
    let required: Vec<&str> = schema
        .get("required")
        .and_then(Value::as_array)
        .map(|r| r.iter().filter_map(Value::as_str).collect())
        .unwrap_or_default();
    if let Some(props) = schema.get("properties").and_then(Value::as_object) {
        for (key, prop) in props {
            if full || required.contains(&key.as_str()) {
                let value = (key == "type")
                    .then(|| tag_for(prop, name?))
                    .flatten()
                    .unwrap_or_else(|| sample_inner(prop, depth + 1, full));
                out.insert(key.clone(), value);
            }
        }
    } else if let Some(extra) = schema.get("additionalProperties")
        && extra.is_object()
    {
        // Keys are often Snowflakes (such as resolved users). Digits also decode as a string key
        out.insert(
            "175928847299117063".into(),
            sample_inner(extra, depth + 1, full),
        );
    }
    Value::Object(out)
}

/// The `type` value of a type whose shape depends on its kind (components, command options, ...).
///
/// In the spec, `type` only points at the whole enum, so it would get the first value (for
/// components, `ACTION_ROW`), which does not match the type. Picks the longest enum value name
/// contained in the type name (`BUTTON` for `ButtonComponentResponse`).
fn tag_for(prop: &Value, schema_name: &str) -> Option<Value> {
    let reference = prop.get("$ref").or_else(|| {
        prop.get("allOf")
            .and_then(Value::as_array)
            .and_then(|parts| parts.first())
            .and_then(|part| part.get("$ref"))
    })?;
    let (_, enumeration) = resolve(reference.as_str()?);
    let normalize = |s: &str| {
        s.chars()
            .filter(char::is_ascii_alphanumeric)
            .map(|c| c.to_ascii_lowercase())
            .collect::<String>()
    };
    let schema_name = normalize(schema_name);
    enumeration
        .get("oneOf")?
        .as_array()?
        .iter()
        .filter_map(|choice| {
            let title = normalize(choice.get("title")?.as_str()?);
            let value = choice.get("const")?;
            schema_name.contains(&title).then_some((title.len(), value))
        })
        .max_by_key(|(len, _)| *len)
        .map(|(_, value)| value.clone())
}

fn string_sample(schema: &Value) -> Value {
    match schema.get("format").and_then(Value::as_str) {
        Some("snowflake") => json!("175928847299117063"),
        Some("date-time") => json!("2026-01-01T00:00:00.000000+00:00"),
        Some("uri" | "url") => json!("https://example.com/x"),
        Some("int64") => json!("1"),
        _ => {
            let min = schema
                .get("minLength")
                .and_then(Value::as_u64)
                .unwrap_or(1)
                .max(1);
            // Use digits: some strings represent numbers even without a format (such as
            // permissions), and digits also decode as a plain string
            json!("1".repeat(usize::try_from(min).unwrap_or(1)))
        }
    }
}

fn integer_sample(schema: &Value) -> Value {
    let min = schema.get("minimum").and_then(Value::as_i64);
    let max = schema.get("maximum").and_then(Value::as_i64);
    match (min, max) {
        (Some(min), _) => json!(min.max(1).min(max.unwrap_or(i64::MAX))),
        (None, Some(max)) => json!(1.min(max)),
        (None, None) => json!(1),
    }
}

/// The values an enum type can take (oneOf consts / enum). `None` if it is not an enum.
pub fn enum_values(schema: &Value) -> Option<Vec<Value>> {
    if let Some(values) = schema.get("enum").and_then(Value::as_array) {
        return Some(values.iter().filter(|v| !v.is_null()).cloned().collect());
    }
    let choices = schema.get("oneOf")?.as_array()?;
    choices
        .iter()
        .map(|c| c.get("const").cloned())
        .collect::<Option<Vec<_>>>()
}

/// The paths of every field in the value (`a.b.c`). Fields of array items count as `a.b`.
pub fn paths(value: &Value) -> Vec<String> {
    fn walk(value: &Value, prefix: &str, out: &mut Vec<String>) {
        match value {
            Value::Object(map) => {
                for (key, v) in map {
                    let path = if prefix.is_empty() {
                        key.clone()
                    } else {
                        format!("{prefix}.{key}")
                    };
                    out.push(path.clone());
                    walk(v, &path, out);
                }
            }
            Value::Array(items) => {
                for item in items {
                    walk(item, prefix, out);
                }
            }
            _ => {}
        }
    }
    let mut out = Vec::new();
    walk(value, "", &mut out);
    out.sort();
    out.dedup();
    out
}
