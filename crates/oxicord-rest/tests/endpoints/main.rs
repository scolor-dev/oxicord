//! Checks that the oxicord-rest endpoints do not miss any endpoint of Discord's official spec.
//!
//! Every operation (`operationId`) in the `OpenAPI` spec (spec/discord-openapi.json) must be in
//! exactly one of the following.
//!
//! - Covered: register a function that builds the endpoint struct in `domains/*.rs`.
//!   It is built from the spec's example values, and the following are checked.
//!   - (a) The struct name equals the `operationId`. The method and path shape match the spec,
//!     and path values go in the right places.
//!   - (b) Every query parameter in the spec is sent under the same name, exactly as given
//!     (nothing outside the spec is sent).
//!   - (c) The body type can read and write every body example in the spec (per choice) (no
//!     `not read` / `not written`). The JSON and multipart parts sent match the spec.
//!   - (d) The response type reads every success response example (per choice) without missing
//!     anything. Responses without a body (204) can be read too. Non-JSON responses use
//!     [`oxicord_rest::RawResponse`].
//!   - (e) Authentication matches the spec's `security`.
//!   - (f) Those the official docs (spec/discord-docs/*.mdx) say support `X-Audit-Log-Reason`
//!     can send a reason; the others do not send one.
//! - Excluded: write the reason in `exclude` in `domains/*.rs`.
//! - Pending: list it in `pending/*.txt` (only while work is in progress; empty in the end).
//!
//! Endpoints that are not in the `OpenAPI` spec but only in the official docs ([`docs::DOCS_ONLY`];
//! the `OAuth2` token URL, etc.) must also be covered (`Registry::docs_only`), excluded
//! (`Registry::docs_only_exclude`), or pending (`docs_only_pending.txt`).
//!
//! The spec examples are built by `tests/coverage/spec.rs` of oxicord-model (this loads the same file).

#[path = "../../../oxicord-model/tests/coverage/spec.rs"]
#[expect(
    dead_code,
    reason = "only part of the shared spec helpers is used here"
)]
mod spec;

mod docs;
mod domains;
mod ops;
mod registry;

use std::collections::BTreeMap;

use ops::OPS;
use registry::Registry;

fn registry() -> Registry {
    let mut r = Registry::default();
    domains::register(&mut r);
    r
}

/// The operations in `pending/*.txt` and their areas. One per line; everything after `#` is a comment.
fn pending() -> Vec<(String, String)> {
    let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/endpoints/pending");
    let mut out = Vec::new();
    for entry in std::fs::read_dir(dir).expect("pending dir") {
        let path = entry.expect("entry").path();
        let area = path.file_stem().unwrap().to_string_lossy().into_owned();
        for line in std::fs::read_to_string(&path)
            .expect("read pending")
            .lines()
        {
            // Everything after `#` is a comment
            let line = line.split('#').next().unwrap_or("").trim();
            if !line.is_empty() {
                out.push((line.to_owned(), area.clone()));
            }
        }
    }
    out
}

#[test]
fn every_spec_operation_is_accounted_for() {
    let problems = accounting_problems(&registry(), &pending());
    assert!(problems.is_empty(), "\n{}\n", problems.join("\n"));
}

/// Whether every spec operation is in exactly one of covered, excluded, or pending.
fn accounting_problems(r: &Registry, pending: &[(String, String)]) -> Vec<String> {
    let mut seen: BTreeMap<String, Vec<&str>> = BTreeMap::new();
    for (id, _) in &r.checks {
        seen.entry((*id).to_owned()).or_default().push("checked");
    }
    for (id, _) in &r.excluded {
        seen.entry((*id).to_owned()).or_default().push("excluded");
    }
    for (id, _) in pending {
        seen.entry(id.clone()).or_default().push("pending");
    }

    let mut problems = Vec::new();
    for id in OPS.keys() {
        match seen.get(*id) {
            None => problems.push(format!("{id}: not checked, excluded or pending")),
            Some(places) if places.len() > 1 => {
                problems.push(format!(
                    "{id}: listed more than once ({})",
                    places.join(", ")
                ));
            }
            Some(_) => {}
        }
    }
    for id in seen.keys() {
        if !OPS.contains_key(id.as_str()) {
            problems.push(format!("{id}: not in the spec (removed or misspelled?)"));
        }
    }
    problems
}

/// The endpoints in `docs_only_pending.txt` (in the `GET /path/{}` form). Everything after `#` is a comment.
fn docs_only_pending() -> Vec<String> {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/endpoints/docs_only_pending.txt"
    );
    std::fs::read_to_string(path)
        .expect("read docs_only_pending.txt")
        .lines()
        .map(|l| l.split('#').next().unwrap_or("").trim().to_owned())
        .filter(|l| !l.is_empty())
        .collect()
}

#[test]
fn every_docs_only_route_is_accounted_for() {
    let r = registry();
    let mut seen: BTreeMap<String, Vec<&str>> = BTreeMap::new();
    for (route, _) in &r.docs_only {
        seen.entry((*route).to_owned()).or_default().push("checked");
    }
    for (route, _) in &r.docs_only_excluded {
        seen.entry((*route).to_owned())
            .or_default()
            .push("excluded");
    }
    for route in docs_only_pending() {
        seen.entry(route).or_default().push("pending");
    }
    let mut problems = Vec::new();
    for route in docs::DOCS_ONLY.iter() {
        match seen.get(route) {
            None => problems.push(format!("{route}: not checked, excluded or pending")),
            Some(places) if places.len() > 1 => problems.push(format!(
                "{route}: listed more than once ({})",
                places.join(", ")
            )),
            Some(_) => {}
        }
    }
    for route in seen.keys() {
        if !docs::DOCS_ONLY.contains(route) {
            problems.push(format!(
                "{route}: not a docs-only route (in the spec, removed or misspelled?)"
            ));
        }
    }
    for (route, check) in &r.docs_only {
        for p in check() {
            problems.push(format!("{route}: {p}"));
        }
    }
    assert!(problems.is_empty(), "\n{}\n", problems.join("\n"));
}

#[test]
fn checked_operations_match_the_spec() {
    let r = registry();
    let mut report = Vec::new();
    for (id, check) in &r.checks {
        let Some(op) = OPS.get(id) else {
            continue; // every_spec_operation_is_accounted_for finds it
        };
        for p in check(op) {
            report.push(format!("{id}: {p}"));
        }
    }
    assert!(report.is_empty(), "\n{}\n", report.join("\n"));
}

/// Progress (`cargo test -p oxicord-rest --test endpoints -- --ignored --nocapture`).
#[test]
#[ignore = "only prints progress"]
fn progress() {
    let r = registry();
    let mut by_area: BTreeMap<String, usize> = BTreeMap::new();
    for (_, area) in pending() {
        *by_area.entry(area).or_default() += 1;
    }
    println!(
        "spec operations: {} / checked: {} / excluded: {} / pending: {}",
        OPS.len(),
        r.checks.len(),
        r.excluded.len(),
        by_area.values().sum::<usize>()
    );
    for (area, n) in by_area {
        println!("  pending in {area}: {n}");
    }
    println!(
        "docs-only routes: {} / checked: {} / excluded: {} / pending: {}",
        docs::DOCS_ONLY.len(),
        r.docs_only.len(),
        r.docs_only_excluded.len(),
        docs_only_pending().len()
    );
}

/// The checking machinery itself can find gaps.
mod self_test {
    use oxicord_model::{EditGuild, Guild, GuildId};
    use oxicord_rest::{Body, Query, Request, Route};
    use serde::{Deserialize, Serialize};

    use crate::ops::OPS;
    use crate::registry::Registry;

    fn run(r: &Registry) -> Vec<String> {
        let (id, check) = &r.checks[0];
        check(&OPS[id])
    }

    fn has(problems: &[String], needle: &str) -> bool {
        problems.iter().any(|p| p.contains(needle))
    }

    /// The spec's `get_guild` (`GET /guilds/{guild_id}?with_counts=`), deliberately built wrong.
    struct GetGuild {
        guild_id: GuildId,
        template: &'static str,
        with_counts: Option<bool>,
        key: &'static str,
    }

    impl Request for GetGuild {
        type Response = Guild;

        fn route(&self) -> Route {
            Route::new(
                oxicord_rest::Method::GET,
                self.template,
                format!("/guilds/{}", self.guild_id),
            )
        }

        fn query(&self, query: &mut Query) {
            query.push(self.key, &self.with_counts);
        }
    }

    #[test]
    fn accepts_a_correct_endpoint() {
        let mut r = Registry::default();
        r.op("get_guild", |s| GetGuild {
            guild_id: s.path("guild_id"),
            template: "/guilds/{guild_id}",
            with_counts: s.query("with_counts"),
            key: "with_counts",
        });
        assert_eq!(run(&r), Vec::<String>::new());
    }

    #[test]
    fn finds_a_wrong_template() {
        let mut r = Registry::default();
        r.op("get_guild", |s| GetGuild {
            guild_id: s.path("guild_id"),
            template: "/guild/{guild_id}",
            with_counts: s.query("with_counts"),
            key: "with_counts",
        });
        let problems = run(&r);
        assert!(
            has(&problems, "template /guild/{guild_id} should be"),
            "{problems:?}"
        );
    }

    #[test]
    fn finds_a_missing_query_parameter() {
        let mut r = Registry::default();
        r.op("get_guild", |s| GetGuild {
            guild_id: s.path("guild_id"),
            template: "/guilds/{guild_id}",
            with_counts: None,
            key: "with_counts",
        });
        let problems = run(&r);
        assert!(
            has(&problems, "query with_counts was not sampled"),
            "{problems:?}"
        );

        // Sends under the wrong name
        let mut r = Registry::default();
        r.op("get_guild", |s| GetGuild {
            guild_id: s.path("guild_id"),
            template: "/guilds/{guild_id}",
            with_counts: s.query("with_counts"),
            key: "withCounts",
        });
        let problems = run(&r);
        assert!(
            has(&problems, "query with_counts is not sent"),
            "{problems:?}"
        );
        assert!(
            has(&problems, "query withCounts is not in the spec"),
            "{problems:?}"
        );
    }

    /// Reads the `update_guild` body with a type missing fields.
    #[derive(Debug, Serialize, Deserialize)]
    struct OnlyName {
        name: Option<String>,
    }

    struct UpdateGuildWith<B> {
        guild_id: GuildId,
        body: B,
        reason: Option<String>,
    }

    impl<B: Serialize> Request for UpdateGuildWith<B> {
        type Response = Guild;

        fn route(&self) -> Route {
            Route::new(
                oxicord_rest::Method::PATCH,
                "/guilds/{guild_id}",
                format!("/guilds/{}", self.guild_id),
            )
        }

        fn body(&self) -> Result<Body, serde_json::Error> {
            Body::json(&self.body)
        }

        fn audit_log_reason(&self) -> Option<&str> {
            self.reason.as_deref()
        }
    }

    #[test]
    fn finds_body_fields_that_are_not_read() {
        let mut r = Registry::default();
        r.op("update_guild", |s| UpdateGuildWith::<OnlyName> {
            guild_id: s.path("guild_id"),
            body: s.body(),
            reason: Some(s.reason()),
        });
        let problems = run(&r);
        assert!(has(&problems, "not read: description"), "{problems:?}");
        // The name is wrong too
        assert!(
            has(&problems, "type name UpdateGuildWith should be UpdateGuild"),
            "{problems:?}"
        );
    }

    #[test]
    fn finds_a_missing_audit_log_reason() {
        let mut r = Registry::default();
        r.op("update_guild", |s| UpdateGuildWith::<EditGuild> {
            guild_id: s.path("guild_id"),
            body: s.body(),
            reason: None,
        });
        let problems = run(&r);
        assert!(
            has(
                &problems,
                "support X-Audit-Log-Reason, but no reason was given"
            ),
            "{problems:?}"
        );
    }

    /// The response type misses fields.
    #[derive(Debug, Deserialize)]
    struct OnlyId {
        #[expect(dead_code, reason = "the field exists only to be deserialized")]
        id: GuildId,
    }

    struct GetGuildPreview(GuildId);

    impl Request for GetGuildPreview {
        type Response = OnlyId;

        fn route(&self) -> Route {
            Route::new(
                oxicord_rest::Method::GET,
                "/guilds/{guild_id}/preview",
                format!("/guilds/{}/preview", self.0),
            )
        }
    }

    #[test]
    fn finds_response_fields_that_are_not_read() {
        let mut r = Registry::default();
        r.op("get_guild_preview", |s| GetGuildPreview(s.path("guild_id")));
        let problems = run(&r);
        assert!(
            has(&problems, "response 200 (choice 0): not read: name"),
            "{problems:?}"
        );
    }

    #[test]
    fn finds_operations_listed_twice_or_missing() {
        let mut r = Registry::default();
        r.exclude("get_guild", "reason");
        r.exclude("no_such_operation", "reason");
        let pending = vec![("get_guild".to_owned(), "core".to_owned())];
        let problems = crate::accounting_problems(&r, &pending);
        assert!(
            has(
                &problems,
                "get_guild: listed more than once (excluded, pending)"
            ),
            "{problems:?}"
        );
        assert!(
            has(&problems, "no_such_operation: not in the spec"),
            "{problems:?}"
        );
        assert!(
            has(&problems, "get_my_user: not checked, excluded or pending"),
            "{problems:?}"
        );
    }

    /// `GET /guilds/{guild_id}/widget.png` (the response is a PNG).
    struct GetGuildWidgetPng<T> {
        guild_id: GuildId,
        style: Option<String>,
        response: std::marker::PhantomData<T>,
    }

    impl<T: oxicord_rest::FromResponse> Request for GetGuildWidgetPng<T> {
        type Response = T;

        fn route(&self) -> Route {
            Route::new(
                oxicord_rest::Method::GET,
                "/guilds/{guild_id}/widget.png",
                format!("/guilds/{}/widget.png", self.guild_id),
            )
        }

        fn query(&self, query: &mut Query) {
            query.push("style", &self.style);
        }

        fn auth(&self) -> oxicord_rest::Auth<'_> {
            oxicord_rest::Auth::None
        }
    }

    #[test]
    fn requires_raw_responses_for_non_json_bodies() {
        let mut r = Registry::default();
        r.raw("get_guild_widget_png", |s| GetGuildWidgetPng::<
            oxicord_rest::RawResponse,
        > {
            guild_id: s.path("guild_id"),
            style: s.query("style"),
            response: std::marker::PhantomData,
        });
        assert_eq!(run(&r), Vec::<String>::new());

        let mut r = Registry::default();
        r.op("get_guild_widget_png", |s| GetGuildWidgetPng::<
            serde_json::Value,
        > {
            guild_id: s.path("guild_id"),
            style: s.query("style"),
            response: std::marker::PhantomData,
        });
        let problems = run(&r);
        assert!(has(&problems, "response 200 is image/png"), "{problems:?}");
    }

    /// `POST /channels/{channel_id}/messages` (can send files too).
    struct CreateMessage {
        channel_id: oxicord_model::ChannelId,
        body: oxicord_model::CreateMessage,
        files: Vec<oxicord_rest::File>,
    }

    impl Request for CreateMessage {
        type Response = oxicord_model::Message;

        fn route(&self) -> Route {
            Route::new(
                oxicord_rest::Method::POST,
                "/channels/{channel_id}/messages",
                format!("/channels/{}/messages", self.channel_id),
            )
        }

        fn body(&self) -> Result<Body, serde_json::Error> {
            Body::json_with_files(&self.body, &self.files)
        }
    }

    #[test]
    fn checks_multipart_with_files() {
        let mut r = Registry::default();
        r.op("create_message", |s| CreateMessage {
            channel_id: s.path("channel_id"),
            body: s.body(),
            files: s.files(),
        });
        assert_eq!(run(&r), Vec::<String>::new());

        // Cannot pass files
        let mut r = Registry::default();
        r.op("create_message", |s| CreateMessage {
            channel_id: s.path("channel_id"),
            body: s.body(),
            files: Vec::new(),
        });
        let problems = run(&r);
        assert!(has(&problems, "the spec takes files"), "{problems:?}");
    }
}
