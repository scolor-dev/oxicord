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

mod domains;
mod registry;
mod spec;

use std::collections::{BTreeMap, BTreeSet};

use registry::{Check, Registry};

fn registry() -> Registry {
    let mut r = Registry::default();
    domains::register(&mut r);
    r
}

/// `pending/*.txt` の型と、その分野。
fn pending() -> Vec<(String, String)> {
    let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/coverage/pending");
    let mut out = Vec::new();
    for entry in std::fs::read_dir(dir).expect("pending dir") {
        let path = entry.expect("entry").path();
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
fn every_spec_type_is_accounted_for() {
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
fn checked_types_match_the_spec() {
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
