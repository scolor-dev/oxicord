//! discord-model の型が、Discord の公式仕様の型を取りこぼしていないかを確かめる。
//!
//! 仕様 (rikka/spec/discord-openapi.json) のすべての型は、次のどれかに入っていなければならない。
//!
//! - 受け持ち済み: `domains/*.rs` で Rust の型に対応づける。全項目を入れた JSON を読み、
//!   読み落とし・書き落とし・知らない列挙の値がないことを確かめる。
//! - 除外: `domains/*.rs` の `exclude` に理由を書く。
//! - 未着手: `pending/*.txt` に書く (作業中だけ。最終的には空にする)。
//!
//! どれにも入っていない型があると、このテストは失敗する (仕様が更新されたときも同じ)。
//!
//! 仕様にない Gateway の型は、公式ドキュメント (rikka/spec/discord-docs/*.mdx) の表と
//! イベントで同じことをする (`docs.rs`, `docs_registry.rs`, `domains/gateway.rs`,
//! `pending/docs/*.txt`)。表はすべて、イベントは `Send Events` / `Receive Events` の表に
//! あるものすべてを、受け持ち済み・除外・未着手のどれかに入れる。項目の表は、全項目を
//! 入れたサンプルに加えて、null になりうる項目を null にしたもの・省かれうる項目を
//! 省いたものも読めることを確かめる。
//!
//! Voice Gateway には `Send Events` / `Receive Events` の表がないので、voice-connections.mdx と
//! DAVE の whitepaper (rikka/spec/dave-protocol/protocol.md) の `json` の例をすべて、
//! 同じように受け持ち済み・除外・未着手 (`example: 見出し`) のどれかに入れる。
//!
//! Webhook Events (webhook-events.mdx) も同じで、表をすべてと `json` の例をすべて入れる
//! (`domains/webhook.rs`, `pending/docs/webhook.txt`)。名前には `Webhook Events: ` を前に付ける。
//! 例は封筒 (`version`, `application_id`, `type`, `event`) ごと読み、中身を型で確かめる。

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

/// `pending/*.txt` の型と、その分野。
fn pending() -> Vec<(String, String)> {
    read_pending(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/coverage/pending"
    ))
}

/// `pending/docs/*.txt` の表 (`table: 名前`) とイベント (`event: 名前`) と、その分野。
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
        // pending/docs は公式ドキュメントの分 (docs_pending で読む)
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

/// 進み具合 (`cargo test -p discord-model --test coverage -- --ignored --nocapture`)。
#[test]
#[ignore = "進み具合を表示するだけ"]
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
    // 項目のサンプルの指定が、ある表の、ある項目を指しているか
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

/// 確かめる仕組みそのものが、取りこぼしを見つけられること。
mod self_test {
    use crate::registry::{Check, Registry};
    use crate::spec;

    discord_model::int_enum! {
        /// わざと一部の値だけを持つ列挙。
        enum HalfChannelType: u8 {
            GuildText = 0,
        }
    }

    #[derive(serde::Serialize, serde::Deserialize)]
    struct OnlyId {
        id: discord_model::UserId,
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
        // ドキュメントで省かれうる項目 (query?) を必須にした型
        #[derive(serde::Serialize, serde::Deserialize)]
        struct StrictQuery {
            guild_id: discord_model::GuildId,
            query: String,
            limit: u32,
            presences: Option<bool>,
            user_ids: Option<discord_model::UserId>,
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
