//! oxicord-rest のエンドポイントが、Discord の公式仕様のエンドポイントを取りこぼしていないかを
//! 確かめる。
//!
//! 仕様 (rikka/spec/discord-openapi.json) のすべての操作 (`operationId`) は、次のどれかに
//! 入っていなければならない。
//!
//! - 受け持ち済み: `domains/*.rs` で、エンドポイントの構造体を作る関数を登録する。
//!   仕様の例の値で作り、次を確かめる。
//!   - (a) 構造体の名前が `operationId` と同じ。メソッドとパスの形が仕様と同じで、
//!     パスの値が正しい場所に入る。
//!   - (b) 仕様のすべてのクエリを、同じ名前で、入れた値のとおりに送る (仕様にないものは送らない)。
//!   - (c) 本文の型が、仕様の本文の例 (選択肢ごと) をすべて読み・書ける (`not read` /
//!     `not written` がない)。送った JSON・multipart の部分が仕様のとおり。
//!   - (d) 応答の型が、成功したときのすべての応答の例 (選択肢ごと) を読み落としなく読める。
//!     本文のない応答 (204) も読める。JSON でない応答は [`oxicord_rest::RawResponse`]。
//!   - (e) 認証が仕様の `security` と合う。
//!   - (f) 公式ドキュメント (rikka/spec/discord-docs/*.mdx) が `X-Audit-Log-Reason` に対応すると
//!     書いているものは理由を送れ、書いていないものは送らない。
//! - 除外: `domains/*.rs` の `exclude` に理由を書く。
//! - 未着手: `pending/*.txt` に書く (作業中だけ。最終的には空にする)。
//!
//! 仕様になく公式ドキュメントにだけあるエンドポイント ([`docs::DOCS_ONLY`]。`OAuth2` の
//! トークンの URL など) も、受け持ち済み (`Registry::docs_only`)・除外
//! (`Registry::docs_only_exclude`)・未着手 (`docs_only_pending.txt`) のどれかに入れる。
//!
//! 仕様の例は oxicord-model の `tests/coverage/spec.rs` で作る (同じファイルを読みこむ)。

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

/// `pending/*.txt` の操作と、その分野。1 行に 1 つ書き、`#` から後ろは注釈。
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
            // `#` から後ろは注釈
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

/// 仕様のすべての操作が、受け持ち済み・除外・未着手のちょうど 1 つに入っているか。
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

/// `docs_only_pending.txt` のエンドポイント (`GET /path/{}` の形)。`#` から後ろは注釈。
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
            continue; // every_spec_operation_is_accounted_for が見つける
        };
        for p in check(op) {
            report.push(format!("{id}: {p}"));
        }
    }
    assert!(report.is_empty(), "\n{}\n", report.join("\n"));
}

/// 進み具合 (`cargo test -p oxicord-rest --test endpoints -- --ignored --nocapture`)。
#[test]
#[ignore = "進み具合を表示するだけ"]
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

/// 確かめる仕組みそのものが、取りこぼしを見つけられること。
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

    /// 仕様と同じ `get_guild` (`GET /guilds/{guild_id}?with_counts=`) を、わざと間違えて作る。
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

        // 名前を間違えて送る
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

    /// `update_guild` の本文を、項目の足りない型で読む。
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
        // 名前も間違っている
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

    /// 応答の型が項目を読み落とす。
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
        r.exclude("get_guild", "理由");
        r.exclude("no_such_operation", "理由");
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

    /// `GET /guilds/{guild_id}/widget.png` (応答は PNG)。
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

    /// `POST /channels/{channel_id}/messages` (ファイルも送れる)。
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

        // ファイルを渡せない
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
