//! 仕様の操作 (エンドポイント) の一覧と、そのサンプル。

use std::collections::BTreeMap;
use std::sync::LazyLock;

use serde_json::{Map, Value, json};

use crate::spec::{self, SPEC};

/// 仕様の 1 つの操作。
pub struct Op {
    pub id: &'static str,
    /// 大文字 (`GET` など)。
    pub method: String,
    /// 仕様のパス (`/guilds/{guild_id}` など)。
    pub path: &'static str,
    pub op: &'static Value,
    /// パスと操作のパラメータ (`in` が `path` / `query`)。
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

    /// 本文の `Content-Type` ごとの型。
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

    /// 成功したとき (2xx) の応答。`(状態コード, Content-Type と型)`。本文がなければ None。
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

    /// `security` の各選択肢 (`BotToken` / `OAuth2` / 空 = 認証なし)。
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

/// 仕様のすべての操作 (`operationId` の順)。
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

/// 型の例。選択肢のある型 (`oneOf` / `anyOf`) は選択肢ごと、選択肢の配列も選択肢ごとに作る。
///
/// `$ref` は先にたどる (oxicord-model の型の確かめと同じ深さまで、全項目を入れるため)。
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

/// `{"$ref": "#/components/schemas/X"}` なら X の型。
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

/// null でない選択肢。選択肢のない型なら None。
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

/// multipart の型の、項目の名前 (`allOf` の中も見る)。`(ファイルでない項目, ファイルの項目)`。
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

/// multipart だけの本文の例から、ファイルの項目を除く (ファイルは別に渡すため)。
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
