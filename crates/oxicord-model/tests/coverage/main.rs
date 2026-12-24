//! Checks that the oxicord-model types have no gaps against the types of Discord's official spec.
//!
//! Every type in the `OpenAPI` spec (spec/discord-openapi.json) must be in exactly one of these:
//!
//! - Checked: mapped to a Rust type in `domains/*.rs`. A JSON value with every field filled in
//!   is decoded to make sure no field is left unread or unwritten and no enum value is unknown.
//! - Excluded: listed with a reason in `exclude` in `domains/*.rs`.
//! - Pending: listed in `pending/*.txt` (only while work is in progress; eventually empty).
//!
//! If any type is in none of them, this test fails (including when the spec is updated).
//!
//! Gateway types that are not in the `OpenAPI` spec get the same treatment from the tables and
//! events of the official docs (spec/discord-docs/*.mdx) (`docs.rs`, `docs_registry.rs`,
//! `domains/gateway.rs`, `pending/docs/*.txt`). Every table, and every event in the
//! `Send Events` / `Receive Events` tables, is put into checked, excluded or pending. For field
//! tables, besides the sample with every field filled in, the test also makes sure that samples
//! with nullable fields set to null and with optional fields omitted can be decoded.
//!
//! The Voice Gateway has no `Send Events` / `Receive Events` tables, so every `json` example in
//! voice-connections.mdx and the DAVE whitepaper (spec/dave-protocol/protocol.md) is likewise put
//! into checked, excluded or pending (`example: <heading>`).
//!
//! Webhook Events (webhook-events.mdx) work the same way: every table and every `json` example
//! is included (`domains/webhook.rs`, `pending/docs/webhook.txt`), with names prefixed by
//! `Webhook Events: `. Examples are decoded together with their envelope (`version`,
//! `application_id`, `type`, `event`), and the payload is checked against its type.

mod docs;
mod docs_registry;
mod domains;
mod registry;
mod spec;

use std::collections::{BTreeMap, BTreeSet};

use docs::DOCS;
use docs_registry::DocsRegistry;
use registry::{Check, Registry};

fn registry() -> Registry {
    let mut r = Registry::default();
    domains::register(&mut r);
    r
}

fn docs_registry() -> DocsRegistry {
    let mut r = DocsRegistry::default();
    domains::register_docs(&mut r);
    r
}

/// The types in `pending/*.txt`, with their domain.
fn pending() -> Vec<(String, String)> {
    read_pending(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/coverage/pending"
    ))
}

/// The tables (`table: <name>`) and events (`event: <name>`) in `pending/docs/*.txt`, with their
/// domain.
fn docs_pending() -> Vec<(String, String)> {
    read_pending(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/coverage/pending/docs"
    ))
}

fn read_pending(dir: &str) -> Vec<(String, String)> {
    let mut out = Vec::new();
    for entry in std::fs::read_dir(dir).expect("pending dir") {
        let path = entry.expect("entry").path();
        // pending/docs is for the official docs (read by docs_pending)
        if path.is_dir() {
            continue;
        }
        let domain = path.file_stem().unwrap().to_string_lossy().into_owned();
        for line in std::fs::read_to_string(&path)
            .expect("read pending")
            .lines()
        {
            let line = line.trim();
            if !line.is_empty() && !line.starts_with('#') {
                out.push((line.to_owned(), domain.clone()));
            }
        }
    }
    out
}

#[test]
fn accounts_for_every_spec_type() {
    let r = registry();
    let mut seen: BTreeMap<String, Vec<&str>> = BTreeMap::new();
    for (name, _) in &r.checks {
        seen.entry((*name).to_owned()).or_default().push("checked");
    }
    for (name, _) in &r.excluded {
        seen.entry((*name).to_owned()).or_default().push("excluded");
    }
    let pending = pending();
    for (name, _) in &pending {
        seen.entry(name.clone()).or_default().push("pending");
    }

    let spec: BTreeSet<&String> = spec::schemas().keys().collect();
    let mut problems = Vec::new();
    for name in &spec {
        match seen.get(*name) {
            None => problems.push(format!("{name}: not checked, excluded or pending")),
            Some(places) if places.len() > 1 => {
                problems.push(format!(
                    "{name}: listed more than once ({})",
                    places.join(", ")
                ));
            }
            Some(_) => {}
        }
    }
    for name in seen.keys() {
        if !spec.contains(name) {
            problems.push(format!("{name}: not in the spec (removed or misspelled?)"));
        }
    }
    assert!(problems.is_empty(), "\n{}\n", problems.join("\n"));
}

#[test]
fn matches_checked_types_to_the_spec() {
    let r = registry();
    let mut report = Vec::new();
    for (name, check) in &r.checks {
        let schema = spec::schema(name);
        let problems = match check {
            Check::Object(run) => run(&spec::sample(schema, 0)),
            Check::Enum(run) => run(schema),
        };
        for p in problems {
            report.push(format!("{name}: {p}"));
        }
    }
    assert!(report.is_empty(), "\n{}\n", report.join("\n"));
}

/// Shows progress (`cargo test -p oxicord-model --test coverage -- --ignored --nocapture`).
#[test]
#[ignore = "only shows progress"]
fn progress() {
    let r = registry();
    let mut by_domain: BTreeMap<String, usize> = BTreeMap::new();
    for (_, domain) in pending() {
        *by_domain.entry(domain).or_default() += 1;
    }
    let total = spec::schemas().len();
    println!(
        "spec types: {total} / checked: {} / excluded: {} / pending: {}",
        r.checks.len(),
        r.excluded.len(),
        by_domain.values().sum::<usize>()
    );
    for (domain, n) in by_domain {
        println!("  pending in {domain}: {n}");
    }

    let d = docs_registry();
    let mut by_domain: BTreeMap<String, usize> = BTreeMap::new();
    for (_, domain) in docs_pending() {
        *by_domain.entry(domain).or_default() += 1;
    }
    let events = DOCS.events("Send Events").len() + DOCS.events("Receive Events").len();
    println!(
        "docs tables: {} / checked: {} / excluded: {}",
        DOCS.tables.len(),
        d.tables.len(),
        d.excluded_tables.len(),
    );
    println!(
        "docs events: {events} / checked: {} / excluded: {}",
        d.events.len(),
        d.excluded_events.len(),
    );
    println!(
        "docs examples: {} / checked: {} / excluded: {}",
        DOCS.examples.len(),
        d.examples.len(),
        d.excluded_examples.len(),
    );
    println!("docs pending: {}", by_domain.values().sum::<usize>());
    for (domain, n) in by_domain {
        println!("  pending in docs/{domain}: {n}");
    }
}

#[test]
fn accounts_for_every_docs_item() {
    let r = docs_registry();
    let mut seen: BTreeMap<String, Vec<&str>> = BTreeMap::new();
    for (name, _) in &r.tables {
        seen.entry(format!("table: {name}"))
            .or_default()
            .push("checked");
    }
    for (name, _) in &r.excluded_tables {
        seen.entry(format!("table: {name}"))
            .or_default()
            .push("excluded");
    }
    for (name, _) in &r.events {
        seen.entry(format!("event: {name}"))
            .or_default()
            .push("checked");
    }
    for (name, _) in &r.excluded_events {
        seen.entry(format!("event: {name}"))
            .or_default()
            .push("excluded");
    }
    for (name, _) in &r.examples {
        seen.entry(format!("example: {name}"))
            .or_default()
            .push("checked");
    }
    for (name, _) in &r.excluded_examples {
        seen.entry(format!("example: {name}"))
            .or_default()
            .push("excluded");
    }
    for (name, _) in docs_pending() {
        seen.entry(name).or_default().push("pending");
    }

    let mut docs: BTreeSet<String> = DOCS.tables.keys().map(|n| format!("table: {n}")).collect();
    for list in ["Send Events", "Receive Events"] {
        for (name, _) in DOCS.events(list) {
            docs.insert(format!("event: {name}"));
        }
    }
    docs.extend(DOCS.examples.keys().map(|n| format!("example: {n}")));
    let mut problems = Vec::new();
    for name in &docs {
        match seen.get(name) {
            None => problems.push(format!("{name}: not checked, excluded or pending")),
            Some(places) if places.len() > 1 => {
                problems.push(format!(
                    "{name}: listed more than once ({})",
                    places.join(", ")
                ));
            }
            Some(_) => {}
        }
    }
    for name in seen.keys() {
        if !docs.contains(name) {
            problems.push(format!("{name}: not in the docs (removed or misspelled?)"));
        }
    }
    // Each field sample override must point at an existing field of an existing table
    for (table, field, _) in &r.overrides {
        let found = DOCS.tables.get(*table).is_some_and(|t| {
            t.rows
                .iter()
                .any(|row| docs::parse_field(&row[0]).0 == *field)
        });
        if !found {
            problems.push(format!("sample for {table}.{field}: no such field"));
        }
    }
    assert!(problems.is_empty(), "\n{}\n", problems.join("\n"));
}

#[test]
fn matches_checked_docs_items_to_the_docs() {
    let r = docs_registry();
    let mut report = Vec::new();
    for (name, check) in &r.tables {
        for p in r.check_table(&DOCS, name, check) {
            report.push(format!("table {name}: {p}"));
        }
    }
    let mut urls = BTreeMap::new();
    for list in ["Send Events", "Receive Events"] {
        urls.extend(DOCS.events(list));
    }
    for (title, check) in &r.events {
        let Some(url) = urls.get(*title) else {
            report.push(format!("event {title}: not in the docs"));
            continue;
        };
        for p in r.check_event(&DOCS, title, url, check) {
            report.push(format!("event {title}: {p}"));
        }
    }
    for (title, check) in &r.examples {
        for p in DocsRegistry::check_example(&DOCS, title, check) {
            report.push(format!("example {title}: {p}"));
        }
    }
    assert!(report.is_empty(), "\n{}\n", report.join("\n"));
}

/// The checking machinery itself must be able to find gaps.
mod self_test {
    use crate::registry::{Check, Registry};
    use crate::spec;

    oxicord_model::int_enum! {
        /// An enum that deliberately has only some of the values.
        enum HalfChannelType: u8 {
            GuildText = 0,
        }
    }

    #[derive(serde::Serialize, serde::Deserialize)]
    struct OnlyId {
        id: oxicord_model::UserId,
    }

    fn run(name: &str, check: &Check) -> Vec<String> {
        match check {
            Check::Object(run) => run(&spec::sample(spec::schema(name), 0)),
            Check::Enum(run) => run(spec::schema(name)),
        }
    }

    #[test]
    fn finds_fields_that_are_not_read() {
        let mut r = Registry::default();
        r.object::<OnlyId>("UserResponse");
        let problems = run("UserResponse", &r.checks[0].1);
        assert!(
            problems.contains(&"not read: username".to_owned()),
            "{problems:?}"
        );
    }

    #[test]
    fn finds_docs_fields_that_are_not_read() {
        #[derive(serde::Serialize, serde::Deserialize)]
        struct Empty {}

        let mut r = crate::docs_registry::DocsRegistry::default();
        r.object::<Empty>("Hello Structure");
        let (name, check) = &r.tables[0];
        let problems = r.check_table(&crate::docs::DOCS, name, check);
        assert!(
            problems.contains(&"not read: heartbeat_interval".to_owned()),
            "{problems:?}"
        );
    }

    #[test]
    fn finds_docs_fields_that_must_be_optional() {
        // A type that makes a field the docs mark as optional (query?) required
        #[derive(serde::Serialize, serde::Deserialize)]
        struct StrictQuery {
            guild_id: oxicord_model::GuildId,
            query: String,
            limit: u32,
            presences: Option<bool>,
            user_ids: Option<oxicord_model::UserId>,
            nonce: Option<String>,
        }

        let mut r = crate::docs_registry::DocsRegistry::default();
        r.object::<StrictQuery>("Request Guild Members Structure");
        let (name, check) = &r.tables[0];
        let problems = r.check_table(&crate::docs::DOCS, name, check);
        assert!(
            problems
                .iter()
                .any(|p| p.starts_with("fails without optional fields")),
            "{problems:?}"
        );
    }

    #[test]
    fn finds_enum_values_that_are_unknown() {
        let mut r = Registry::default();
        r.enumeration::<HalfChannelType>("ChannelTypes");
        let problems = run("ChannelTypes", &r.checks[0].1);
        assert!(
            problems.iter().any(|p| p == "unknown value: 1"),
            "{problems:?}"
        );
        assert!(
            !problems.iter().any(|p| p == "unknown value: 0"),
            "{problems:?}"
        );
    }
}
