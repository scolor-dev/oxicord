//! Reads the tables of the official docs (spec/discord-docs/*.mdx) and builds sample JSON values.
//!
//! Used to check Gateway types (and Webhook Events types) that are not in the official
//! `OpenAPI` spec.
//!
//! # What is read
//! - Tables (`| Field | Type | Description |` and so on). The name is the heading right before
//!   the table.
//!   - Field tables (header `Field` and `Type`): `name?` may be omitted, and `?` on the type
//!     means it may be null.
//!   - Value tables (all others): the `Value` / `ID` / `Code` / `Status` column holds the values
//!     (`1 << n` is read too).
//! - The `List of Intents` code block (intent names, bits and their events).
//! - The first `json` code block under a heading (an example of what is sent or received).
//! - In the [`EXAMPLE_FILES`] files, every `json` code block ([`Docs::examples`]).
//!   The Voice Gateway has no `Send Events` / `Receive Events` tables, so each example is checked.
//!   Webhook Events likewise (they have tables, but each example is checked with its envelope).
//!   For `OAuth2` (oauth2.mdx), the examples of token URL responses are checked (they are not in
//!   the `OpenAPI` spec).
//!
//! In the [`SECTIONED`] files, tables and examples inside an endpoint section (`## `) are named
//! `<section>: <heading>` (every section has `Path Parameters` and the like).
//!
//! Tables and examples in the [`PREFIXES`] files get a per-file prefix on their names
//! (`Payload Structure` in webhook-events.mdx has the same name as a table in
//! gateway-events.mdx; oauth2.mdx gets one too, to keep it apart from the rest).
//!
//! # How types are read
//! `snowflake`, `string`, `integer`, `float` / `double`, `boolean`, `ISO8601 timestamp`,
//! `array of ...`, `array of two integers`, `X or Y` (the first is used), and links
//! (to a table in the same docs, or to a spec type chosen with `DocsRegistry::link`).
//! When the type is just `object` / `array`, the link in the description is used.

use std::collections::{BTreeMap, HashMap};
use std::sync::LazyLock;

use serde_json::{Map, Value, json};

use crate::docs_registry::{DocsRegistry, TableCheck};
use crate::spec;

/// The files to read, with their paths on the docs site (used to resolve links).
pub const FILES: &[(&str, &str)] = &[
    ("/developers/events/gateway-events", "gateway-events.mdx"),
    ("/developers/events/gateway", "gateway.mdx"),
    (
        "/developers/topics/opcodes-and-status-codes",
        "opcodes-and-status-codes.mdx",
    ),
    (
        "/developers/topics/voice-connections",
        "voice-connections.mdx",
    ),
    ("/developers/events/webhook-events", "webhook-events.mdx"),
    ("/developers/topics/oauth2", "oauth2.mdx"),
    ("/developers/resources/sku", "sku.mdx"),
    (
        "/developers/resources/application-identity-profile",
        "application-identity-profile.mdx",
    ),
];

/// Files whose table and example names get a prefix (file name, prefix).
pub const PREFIXES: &[(&str, &str)] = &[
    ("webhook-events.mdx", "Webhook Events: "),
    ("oauth2.mdx", "OAuth2: "),
    ("sku.mdx", "SKU: "),
    ("application-identity-profile.mdx", "Application Identity: "),
];

/// Files where every endpoint section (`## `) has tables and examples with the same names
/// (`Path Parameters` and so on). Tables and examples inside a `## ` section are named
/// `<section>: <heading>` (the prefix goes before that).
pub const SECTIONED: &[&str] = &["application-identity-profile.mdx"];

/// For a sectioned file, turns the heading `name` inside a `## ` section into
/// `<section>: <heading>`.
fn sectioned(file: &str, section: Option<&str>, name: &str) -> String {
    let file = file.rsplit('/').next().unwrap_or(file);
    match section {
        Some(section) if SECTIONED.contains(&file) && section != name => {
            format!("{section}: {name}")
        }
        _ => name.to_owned(),
    }
}

/// The name of a table or example in `file` (a path from spec or spec/discord-docs).
fn qualified(file: &str, name: &str) -> String {
    PREFIXES
        .iter()
        .find(|(f, _)| file.rsplit('/').next() == Some(*f))
        .map_or_else(|| name.to_owned(), |(_, prefix)| format!("{prefix}{name}"))
}

/// Files from which every `json` code block (example) is collected (paths from spec).
/// Each example is put into checked, excluded or pending.
///
/// Only the examples of the DAVE whitepaper are read (not its tables).
pub const EXAMPLE_FILES: &[&str] = &[
    "discord-docs/voice-connections.mdx",
    "dave-protocol/protocol.md",
    "discord-docs/webhook-events.mdx",
    "discord-docs/oauth2.mdx",
    "discord-docs/sku.mdx",
    "discord-docs/application-identity-profile.mdx",
];

/// A `json` code block (example). The name is the heading right before it.
#[derive(Debug)]
pub struct Example {
    /// The file the example is in (a path from spec).
    pub file: &'static str,
    pub text: String,
}

impl Example {
    /// Decodes it as JSON.
    ///
    /// Examples elide parts here and there with `...` (`"d": { ..., "x": 1 }`, `[ ...1, 2...]`).
    /// Removes `...`, then drops lines that became empty (and lines with only `,`) before decoding.
    pub fn value(&self) -> Result<Value, String> {
        let text: String = self
            .text
            .replace("...", "")
            .lines()
            .filter(|l| {
                let t = l.trim();
                !t.is_empty() && t != "," && !t.starts_with("//")
            })
            .collect::<Vec<_>>()
            .join("\n");
        serde_json::from_str(&text).map_err(|e| format!("not valid JSON ({}): {e}", self.file))
    }
}

/// The name of the table built from the `List of Intents` code block.
pub const INTENTS_TABLE: &str = "List of Intents";

pub static DOCS: LazyLock<Docs> = LazyLock::new(Docs::load);

/// A table.
#[derive(Debug)]
pub struct Table {
    pub name: String,
    pub header: Vec<String>,
    pub rows: Vec<Vec<String>>,
}

impl Table {
    /// Whether this is a field table (header `Field` and `Type`).
    pub fn is_structure(&self) -> bool {
        self.header.first().map(String::as_str) == Some("Field")
            && self.header.get(1).map(String::as_str) == Some("Type")
    }

    /// The index of a column.
    pub fn column(&self, name: &str) -> Option<usize> {
        self.header.iter().position(|h| h == name)
    }

    /// The values of a value table (the `Value` / `ID` / `Code` / `Status` column).
    pub fn values(&self) -> Vec<Value> {
        let Some(col) = ["Value", "ID", "Code", "Status"]
            .iter()
            .find_map(|c| self.column(c))
        else {
            return Vec::new();
        };
        self.rows.iter().map(|row| parse_value(&row[col])).collect()
    }
}

/// A heading.
#[derive(Debug)]
pub struct Heading {
    pub file: &'static str,
    pub level: usize,
    pub slug: String,
    /// The line number in the file.
    pub line: usize,
}

pub struct Docs {
    /// Tables (by name).
    pub tables: BTreeMap<String, Table>,
    /// From `(file, anchor)` to the name of the first table below it.
    anchors: HashMap<(&'static str, String), String>,
    pub headings: Vec<Heading>,
    lines: HashMap<&'static str, Vec<String>>,
    /// Examples from [`EXAMPLE_FILES`] (by heading).
    pub examples: BTreeMap<String, Example>,
}

impl Docs {
    fn load() -> Self {
        let mut docs = Self {
            tables: BTreeMap::new(),
            anchors: HashMap::new(),
            headings: Vec::new(),
            lines: HashMap::new(),
            examples: BTreeMap::new(),
        };
        for (_, file) in FILES {
            let path = format!(
                "{}/../../spec/discord-docs/{file}",
                env!("CARGO_MANIFEST_DIR")
            );
            let text = std::fs::read_to_string(&path)
                .unwrap_or_else(|e| panic!("failed to read {path}: {e}"));
            docs.parse(file, &text);
        }
        for file in EXAMPLE_FILES {
            let path = format!("{}/../../spec/{file}", env!("CARGO_MANIFEST_DIR"));
            let text = std::fs::read_to_string(&path)
                .unwrap_or_else(|e| panic!("failed to read {path}: {e}"));
            docs.collect_examples(file, &text);
        }
        docs
    }

    /// Collects every `json` code block under the name of the heading right before it.
    fn collect_examples(&mut self, file: &'static str, text: &str) {
        let mut heading = String::new();
        let mut section: Option<String> = None;
        let mut lines = text.lines();
        while let Some(line) = lines.next() {
            if let Some((level, title)) = parse_heading(line.trim_end()) {
                heading = sectioned(file, section.as_deref(), title);
                if level == 2 {
                    section = Some(title.to_owned());
                    heading = title.to_owned();
                }
            } else if line.trim() == "```json" {
                let body: Vec<&str> = lines.by_ref().take_while(|l| l.trim() != "```").collect();
                let example = Example {
                    file,
                    text: body.join("\n"),
                };
                let name = qualified(file, &heading);
                let previous = self.examples.insert(name.clone(), example);
                assert!(
                    previous.is_none(),
                    "two examples are under the heading {name:?}"
                );
            }
        }
    }

    fn parse(&mut self, file: &'static str, text: &str) {
        let lines: Vec<String> = text.lines().map(str::to_owned).collect();
        // Anchors not yet tied to a table (heading level, anchor)
        let mut pending: Vec<(usize, String)> = Vec::new();
        let mut manual: Vec<String> = Vec::new();
        let mut heading = String::new();
        // The current `## ` section (used for table names in SECTIONED files)
        let mut section: Option<String> = None;
        let mut i = 0;
        while i < lines.len() {
            let line = lines[i].trim_end();
            if let Some(id) = line
                .strip_prefix("<ManualAnchor id=\"")
                .and_then(|s| s.split('"').next())
            {
                manual.push(id.to_owned());
            } else if let Some((level, title)) = parse_heading(line) {
                pending.retain(|(l, _)| *l < level);
                pending.push((level, slug(title)));
                pending.extend(manual.drain(..).map(|id| (level, id)));
                if level == 2 {
                    section = Some(title.to_owned());
                }
                heading = sectioned(file, section.as_deref(), title);
                self.headings.push(Heading {
                    file,
                    level,
                    slug: slug(title),
                    line: i,
                });
            } else if line.starts_with('|')
                && lines
                    .get(i + 1)
                    .is_some_and(|l| l.starts_with("|-") || l.starts_with("| -"))
            {
                let header = cells(line);
                let mut rows = Vec::new();
                i += 2;
                while i < lines.len() && lines[i].starts_with('|') {
                    rows.push(cells(&lines[i]));
                    i += 1;
                }
                self.add_table(file, &heading, header, rows, &mut pending);
                continue;
            } else if heading == INTENTS_TABLE && line.starts_with("```") {
                let mut rows: Vec<Vec<String>> = Vec::new();
                i += 1;
                while i < lines.len() && !lines[i].starts_with("```") {
                    let l = lines[i].trim();
                    if let Some(event) = l.strip_prefix("- ") {
                        let event = event.trim_end_matches(['*', ' ']);
                        if let Some(row) = rows.last_mut() {
                            row[2].push_str(event);
                            row[2].push(' ');
                        }
                    } else if let Some((name, bit)) = l.split_once(" (") {
                        let bit = bit.split(')').next().unwrap_or_default();
                        rows.push(vec![name.to_owned(), bit.to_owned(), String::new()]);
                    }
                    i += 1;
                }
                let header = vec!["Name".into(), "Value".into(), "Events".into()];
                self.add_table(file, INTENTS_TABLE, header, rows, &mut pending);
            }
            i += 1;
        }
        self.lines.insert(file, lines);
    }

    fn add_table(
        &mut self,
        file: &'static str,
        name: &str,
        header: Vec<String>,
        rows: Vec<Vec<String>>,
        pending: &mut Vec<(usize, String)>,
    ) {
        let name = &qualified(file, name);
        for (_, anchor) in pending.drain(..) {
            self.anchors
                .entry((file, anchor))
                .or_insert_with(|| name.to_owned());
        }
        let table = Table {
            name: name.to_owned(),
            header,
            rows,
        };
        let previous = self.tables.insert(name.to_owned(), table);
        assert!(previous.is_none(), "two tables are named {name:?}");
    }

    /// The table a link in the docs (`/developers/...#anchor`) points at.
    pub fn table_at(&self, url: &str) -> Option<&Table> {
        let (path, anchor) = url.split_once('#')?;
        let (_, file) = FILES.iter().find(|(p, _)| *p == path)?;
        let name = self.anchors.get(&(*file, anchor.to_owned()))?;
        self.tables.get(name)
    }

    /// The first `json` code block under a heading (the link's anchor), without `//` lines.
    pub fn example_at(&self, url: &str) -> Option<Value> {
        let (path, anchor) = url.split_once('#')?;
        let (_, file) = FILES.iter().find(|(p, _)| *p == path)?;
        let index = self
            .headings
            .iter()
            .position(|h| h.file == *file && h.slug == anchor)?;
        let start = &self.headings[index];
        let end = self.headings[index + 1..]
            .iter()
            .find(|h| h.file == *file && h.level <= start.level)
            .map_or(usize::MAX, |h| h.line);
        let lines = &self.lines[file];
        let mut i = start.line;
        while i < lines.len().min(end) {
            if lines[i].trim() == "```json" {
                let mut text = String::new();
                for l in &lines[i + 1..] {
                    if l.trim() == "```" {
                        break;
                    }
                    if !l.trim_start().starts_with("//") {
                        text.push_str(l);
                        text.push('\n');
                    }
                }
                return Some(
                    serde_json::from_str(&text).unwrap_or_else(|e| {
                        panic!("the example under {url} is not valid JSON: {e}")
                    }),
                );
            }
            i += 1;
        }
        None
    }

    /// The events in the `Send Events` / `Receive Events` table (name and link).
    pub fn events(&self, table: &str) -> Vec<(String, String)> {
        self.tables[table]
            .rows
            .iter()
            .filter_map(|row| links(&row[0]).into_iter().next())
            .collect()
    }
}

/// `### Title` -> (3, "Title").
fn parse_heading(line: &str) -> Option<(usize, &str)> {
    let level = line.chars().take_while(|c| *c == '#').count();
    if level == 0 {
        return None;
    }
    let title = line[level..].strip_prefix(' ')?;
    Some((level, title.trim()))
}

/// The anchor of a heading (`Activity Object` -> `activity-object`).
pub fn slug(title: &str) -> String {
    title
        .to_lowercase()
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || *c == ' ' || *c == '-' || *c == '_')
        .collect::<String>()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join("-")
}

fn cells(line: &str) -> Vec<String> {
    line.trim()
        .trim_start_matches('|')
        .trim_end_matches('|')
        .split('|')
        .map(|c| c.trim().to_owned())
        .collect()
}

/// Every `[label](url)`.
pub fn links(text: &str) -> Vec<(String, String)> {
    let mut out = Vec::new();
    let mut rest = text;
    while let Some(open) = rest.find('[') {
        let after = &rest[open + 1..];
        let Some(close) = after.find("](") else { break };
        let label = &after[..close];
        let url_part = &after[close + 2..];
        let Some(end) = url_part.find(')') else { break };
        out.push((label.to_owned(), url_part[..end].to_owned()));
        rest = &url_part[end + 1..];
    }
    out
}

/// A value from a value table (`` `1 << 3` `` -> 8, `4000` -> 4000, `online` -> "online").
pub fn parse_value(cell: &str) -> Value {
    let text = cell.trim().trim_matches('`').trim();
    if let Some((base, shift)) = text.split_once("<<")
        && let (Ok(base), Ok(shift)) = (base.trim().parse::<u64>(), shift.trim().parse::<u32>())
    {
        return json!(base << shift);
    }
    text.parse::<i64>()
        .map_or_else(|_| json!(text), |n| json!(n))
}

/// A field name cell (`name?`, `content ***`, `added_members?\*`) -> (name, may be omitted).
pub fn parse_field(cell: &str) -> (String, bool) {
    // Turn Markdown `\_` (such as `user\_id` in application-identity-profile.mdx) into `_`
    let cell = cell.replace("\\_", "_");
    let name: String = cell
        .chars()
        .take_while(|c| c.is_ascii_alphanumeric() || *c == '_' || *c == '$')
        .collect();
    let optional = cell[name.len()..].trim_start().starts_with('?');
    (name, optional)
}

/// How samples are built.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    /// Fills in every field.
    Full,
    /// Sets nullable fields to null.
    Nulls,
    /// Omits optional fields.
    Required,
}

pub const SNOWFLAKE: &str = "175928847299117063";

/// Builds samples.
pub struct Sampler<'a> {
    pub docs: &'a Docs,
    pub registry: &'a DocsRegistry,
    pub mode: Mode,
}

impl Sampler<'_> {
    /// A sample of a type from the `OpenAPI` spec, with every field filled in.
    pub fn schema(&self, name: &str) -> Value {
        spec::sample(spec::schema(name), 0)
    }

    /// A sample of a table (for a table that extends a base type, added onto the base type's
    /// sample).
    pub fn table(&self, name: &str) -> Result<Value, String> {
        let table = self
            .docs
            .tables
            .get(name)
            .ok_or_else(|| format!("no table named {name:?}"))?;
        if !table.is_structure() {
            return Err(format!("{name:?} is not a structure table"));
        }
        let mut out = match self.registry.table_check(name) {
            Some(TableCheck::Object {
                base: Some(base), ..
            }) => match self.schema(base) {
                Value::Object(map) => map,
                other => return Err(format!("base {base} is not an object: {other}")),
            },
            _ => Map::new(),
        };
        let desc_col = table.column("Description");
        for row in &table.rows {
            let (field, optional) = parse_field(&row[0]);
            let type_cell = row[1].trim();
            let nullable = type_cell.starts_with('?');
            if optional && self.mode == Mode::Required {
                out.remove(&field);
                continue;
            }
            if nullable && self.mode == Mode::Nulls {
                out.insert(field, Value::Null);
                continue;
            }
            let value = if let Some(f) = self.registry.override_for(name, &field) {
                f(self)?
            } else {
                let desc = desc_col.map_or("", |c| row[c].as_str());
                self.type_sample(type_cell, desc)
                    .map_err(|e| format!("{name}.{field}: {e}"))?
            };
            out.insert(field, value);
        }
        Ok(Value::Object(out))
    }

    /// A sample for a type cell.
    fn type_sample(&self, cell: &str, desc: &str) -> Result<Value, String> {
        let mut t = cell.trim().trim_end_matches(['*', '\\', ' ']).trim();
        t = t.trim_start_matches('?');
        t = t.strip_prefix("a ").unwrap_or(t);
        t = t.strip_prefix("an ").unwrap_or(t);
        if let Some((first, _)) = t.split_once(" or ") {
            t = first;
        }
        if let Some(item) = t.strip_prefix("array of ") {
            if item.starts_with("two integers") {
                return Ok(json!([1, 2]));
            }
            return Ok(Value::Array(vec![self.type_sample(item, desc)?]));
        }
        match t {
            "snowflake" | "snowflakes" => return Ok(json!(SNOWFLAKE)),
            "string" | "strings" => return Ok(json!("1")),
            "integer" => return Ok(json!(1)),
            "float" | "double" => return Ok(json!(1.5)),
            "boolean" => return Ok(json!(true)),
            "ISO8601 timestamp" => return Ok(json!("2026-01-01T00:00:00.000000+00:00")),
            "array" => {
                let (_, url) = links(desc)
                    .into_iter()
                    .next()
                    .ok_or("`array` without a link in the description")?;
                return Ok(Value::Array(vec![self.link(&url)?]));
            }
            "object" => {
                let (_, url) = links(desc)
                    .into_iter()
                    .next()
                    .ok_or("`object` without a link in the description")?;
                return self.link(&url);
            }
            _ => {}
        }
        match links(t).into_iter().next() {
            Some((_, url)) => self.link(&url),
            None => Err(format!("unknown type {cell:?}")),
        }
    }

    /// A sample of the type a link points at.
    pub fn link(&self, url: &str) -> Result<Value, String> {
        if let Some(f) = self.registry.link_for(url) {
            return f(self);
        }
        match self.docs.table_at(url) {
            Some(table) => self.table(&table.name.clone()),
            None => Err(format!("no table or registered link for {url}")),
        }
    }
}
