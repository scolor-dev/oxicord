//! 仕様の型と、それを受け持つ Rust の型の対応表。

use discord_model::Known;
use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_json::Value;

use crate::spec;

/// 1 つの仕様の型の確かめ方。
pub enum Check {
    /// 項目を持つ型。全項目を入れた JSON を読み、読み落としと書き落としを探す。
    Object(fn(&Value) -> Vec<String>),
    /// 列挙。仕様にあるすべての値を、知っている値として読めるか。
    Enum(fn(&Value) -> Vec<String>),
}

#[derive(Default)]
pub struct Registry {
    pub checks: Vec<(&'static str, Check)>,
    pub excluded: Vec<(&'static str, &'static str)>,
}

impl Registry {
    /// 仕様の型 `schema` を、Rust の型 `T` で受け持つ。
    pub fn object<T: DeserializeOwned + Serialize>(&mut self, schema: &'static str) {
        self.checks.push((schema, Check::Object(check_object::<T>)));
    }

    /// 仕様の列挙 `schema` を、Rust の列挙 `T` で受け持つ。
    pub fn enumeration<T: DeserializeOwned + Known>(&mut self, schema: &'static str) {
        self.checks.push((schema, Check::Enum(check_enum::<T>)));
    }

    /// 仕様の型 `schema` は対応しない (理由を書く)。
    pub fn exclude(&mut self, schema: &'static str, reason: &'static str) {
        self.excluded.push((schema, reason));
    }
}

/// 全項目を入れた JSON `sample` を `T` で読み、読み落とし・書き落としを探す。
pub fn check_object<T: DeserializeOwned + Serialize>(sample: &Value) -> Vec<String> {
    let mut problems = Vec::new();
    let mut ignored = Vec::new();
    let value: T = match serde_ignored::deserialize(sample.clone(), |path| {
        ignored.push(path.to_string());
    }) {
        Ok(v) => v,
        Err(e) => return vec![format!("failed to decode: {e}")],
    };
    for path in ignored {
        problems.push(format!("not read: {path}"));
    }
    // 読んだ項目を、書き出すときにも落としていないか (送信に使うとき困る)
    let written = serde_json::to_value(&value).expect("serialize");
    let written_paths = spec::paths(&written);
    for path in spec::paths(sample) {
        if !written_paths.contains(&path) {
            problems.push(format!("not written: {path}"));
        }
    }
    problems
}

fn check_enum<T: DeserializeOwned + Known>(schema: &Value) -> Vec<String> {
    let Some(values) = spec::enum_values(schema) else {
        return vec!["the spec type is not an enum".into()];
    };
    check_enum_values::<T>(&values)
}

/// 値をすべて、`T` の知っている値として読めるか。
pub fn check_enum_values<T: DeserializeOwned + Known>(values: &[Value]) -> Vec<String> {
    let mut problems = Vec::new();
    for v in values {
        match serde_json::from_value::<T>(v.clone()) {
            Ok(t) if t.is_known() => {}
            Ok(_) => problems.push(format!("unknown value: {v}")),
            Err(e) => problems.push(format!("failed to decode {v}: {e}")),
        }
    }
    problems
}
