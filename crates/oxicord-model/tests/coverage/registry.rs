//! The mapping from spec types to the Rust types that cover them.

use oxicord_model::Known;
use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_json::Value;

use crate::spec;

/// How to check one spec type.
pub enum Check {
    /// A type with fields. Decodes a JSON value with every field filled in and looks for fields
    /// that are not read or not written.
    Object(fn(&Value) -> Vec<String>),
    /// An enum. Checks that every value in the spec decodes as a known value.
    Enum(fn(&Value) -> Vec<String>),
}

#[derive(Default)]
pub struct Registry {
    pub checks: Vec<(&'static str, Check)>,
    pub excluded: Vec<(&'static str, &'static str)>,
}

impl Registry {
    /// Covers the spec type `schema` with the Rust type `T`.
    pub fn object<T: DeserializeOwned + Serialize>(&mut self, schema: &'static str) {
        self.checks.push((schema, Check::Object(check_object::<T>)));
    }

    /// Covers the spec enum `schema` with the Rust enum `T`.
    pub fn enumeration<T: DeserializeOwned + Known>(&mut self, schema: &'static str) {
        self.checks.push((schema, Check::Enum(check_enum::<T>)));
    }

    /// Does not cover the spec type `schema` (with a reason).
    pub fn exclude(&mut self, schema: &'static str, reason: &'static str) {
        self.excluded.push((schema, reason));
    }
}

/// Decodes `sample`, a JSON value with every field filled in, as `T` and looks for fields that
/// are not read or not written.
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
    // Fields that were read must not be dropped when writing (that would break sending)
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

/// Checks that every value decodes as a known value of `T`.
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
