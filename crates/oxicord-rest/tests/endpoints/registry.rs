//! The table mapping spec operations to the endpoint structs that cover them.

use std::collections::{BTreeMap, BTreeSet};
use std::panic::{AssertUnwindSafe, catch_unwind};

use oxicord_rest::{Auth, BearerToken, Body, File, Query, RawResponse, Request};
use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_json::Value;

use crate::docs::{self, ROUTES};
use crate::ops::{self, Op};
use crate::spec;

type CheckFn = Box<dyn Fn(&Op) -> Vec<String> + Send + Sync>;

type DocsOnlyFn = Box<dyn Fn() -> Vec<String> + Send + Sync>;

#[derive(Default)]
pub struct Registry {
    pub checks: Vec<(&'static str, CheckFn)>,
    pub excluded: Vec<(&'static str, &'static str)>,
    /// Endpoints not in the `OpenAPI` spec (in the `POST /oauth2/token` form, check function).
    pub docs_only: Vec<(&'static str, DocsOnlyFn)>,
    /// Endpoints not in the `OpenAPI` spec that are not covered (in the `PUT /path/{}` form, reason).
    pub docs_only_excluded: Vec<(&'static str, &'static str)>,
}

/// The authentication the docs state for an endpoint not in the `OpenAPI` spec.
#[derive(Debug, Clone, Copy)]
pub enum DocsAuth {
    /// The bot token.
    Bot,
    /// The app identifies itself with the client ID and secret (the `OAuth2` token URL; Basic or in the body).
    Client,
}

impl Registry {
    /// Covers the spec operation `id` with the endpoint `R` that `build` builds.
    ///
    /// `build` gets the spec's example values from a [`Sampler`] and builds `R`. Everything in
    /// the spec (and the docs) goes in: path values, queries, the body, the audit log reason, etc.
    pub fn op<R>(&mut self, id: &'static str, build: fn(&mut Sampler) -> R)
    where
        R: Request + 'static,
        R::Response: DeserializeOwned,
    {
        self.checks.push((
            id,
            Box::new(move |op| {
                check::<R>(
                    op,
                    build,
                    ResponseKind::Json(decode_response::<R::Response>),
                )
            }),
        ));
    }

    /// An operation that returns a non-JSON body (`R::Response` is [`RawResponse`]).
    pub fn raw<R>(&mut self, id: &'static str, build: fn(&mut Sampler) -> R)
    where
        R: Request<Response = RawResponse> + 'static,
    {
        self.checks.push((
            id,
            Box::new(move |op| check::<R>(op, build, ResponseKind::Raw)),
        ));
    }

    /// An operation the `OpenAPI` spec says returns JSON, but for which real Discord also returns
    /// non-JSON bodies (`R::Response` is [`RawResponse`]). The response shape is not checked (any body can be read).
    pub fn raw_any<R>(&mut self, id: &'static str, build: fn(&mut Sampler) -> R)
    where
        R: Request<Response = RawResponse> + 'static,
    {
        self.checks.push((
            id,
            Box::new(move |op| check::<R>(op, build, ResponseKind::RawAny)),
        ));
    }

    /// Covers the endpoint `route` that is only in the docs, not in the `OpenAPI` spec (in the
    /// `POST /oauth2/token` form, path values as `{}`), with the endpoint `R` that `build` builds.
    /// `auth` is the authentication the docs state.
    ///
    /// There are no spec examples, so only the method and path shape, authentication, and the
    /// audit log reason are checked. `build` adds a reason if the docs say it supports
    /// `X-Audit-Log-Reason`. The body and response are checked by the per-endpoint tests (fake HTTP server).
    pub fn docs_only<R: Request + 'static>(
        &mut self,
        route: &'static str,
        auth: DocsAuth,
        build: fn() -> R,
    ) {
        self.docs_only.push((
            route,
            Box::new(move || {
                let request = build();
                let r = request.route();
                let actual = format!("{} {}", r.method(), docs::normalize(r.template()));
                let mut problems = Vec::new();
                if actual != route {
                    problems.push(format!("the endpoint is {actual}"));
                }
                let sent = request.auth();
                let ok = match auth {
                    DocsAuth::Bot => sent == Auth::Bot,
                    DocsAuth::Client => matches!(sent, Auth::Basic { .. } | Auth::None),
                };
                if !ok {
                    problems.push(format!("auth is {sent:?}, but the docs say {auth:?}"));
                }
                let (method, path) = route.split_once(' ').expect("METHOD /path");
                let documented = ROUTES
                    .get(&(method.to_owned(), path.to_owned()))
                    .is_some_and(|d| d.audit_log_reason);
                match (documented, request.audit_log_reason()) {
                    (true, None) => problems.push(
                        "the docs support X-Audit-Log-Reason, but no reason was given".to_owned(),
                    ),
                    (false, Some(_)) => problems.push(
                        "sends X-Audit-Log-Reason, but the docs do not support it".to_owned(),
                    ),
                    _ => {}
                }
                problems
            }),
        ));
    }

    /// Does not cover the endpoint `route` that is only in the docs, not in the `OpenAPI` spec (with a reason).
    pub fn docs_only_exclude(&mut self, route: &'static str, reason: &'static str) {
        self.docs_only_excluded.push((route, reason));
    }

    /// Does not cover the spec operation `id` (with a reason).
    pub fn exclude(&mut self, id: &'static str, reason: &'static str) {
        self.excluded.push((id, reason));
    }
}

enum ResponseKind {
    /// Reads the JSON value (None if there is no body) and returns the problems.
    Json(fn(Option<&Value>) -> Vec<String>),
    /// A non-JSON body ([`RawResponse`]). The `OpenAPI` spec must also describe a non-JSON shape.
    Raw,
    /// Accepts any body ([`RawResponse`]). The spec's shape is not checked ([`Registry::raw_any`]).
    RawAny,
}

/// Makes example values and remembers which were used.
pub struct Sampler<'a> {
    op: &'a Op,
    problems: Vec<String>,
    /// The names of path values and the values put in (as they appear in the path).
    path: BTreeMap<String, String>,
    /// The names of query parameters and the JSON of the values put in.
    query: BTreeMap<String, Value>,
    /// The body example (the first choice).
    body: Option<Value>,
    files: usize,
    reason: Option<String>,
}

/// The contents of the example file.
const FILE_DATA: &[u8] = b"\x89PNG sample";
/// The example audit log reason (includes characters that need URL encoding).
const REASON: &str = "テスト: reason/1";

impl<'a> Sampler<'a> {
    fn new(op: &'a Op) -> Self {
        Self {
            op,
            problems: Vec::new(),
            path: BTreeMap::new(),
            query: BTreeMap::new(),
            body: None,
            files: 0,
            reason: None,
        }
    }

    /// A path value. A different value per name (so putting it in the wrong place is noticed).
    pub fn path<T: DeserializeOwned>(&mut self, name: &str) -> T {
        let Some(param) = self.op.param("path", name) else {
            panic!("no path parameter {name}");
        };
        let index = self
            .op
            .names("path")
            .iter()
            .position(|n| *n == name)
            .unwrap_or(0);
        let snowflake = param["schema"]["$ref"]
            .as_str()
            .is_some_and(|r| r.ends_with("/SnowflakeType"))
            || param["schema"]["format"] == "snowflake";
        // Integers (poll answer numbers, etc.) are passed as numbers
        if param["schema"]["type"] == "integer" {
            let n = index as u64 + 1;
            self.path.insert(name.to_owned(), n.to_string());
            return decode(Value::from(n), &format!("path {name}"));
        }
        let text = if snowflake {
            (175_928_847_299_117_063_u64 + index as u64 * 1_000).to_string()
        } else {
            format!("{name}{index}")
        };
        self.path.insert(name.to_owned(), text.clone());
        decode(Value::String(text), &format!("path {name}"))
    }

    /// A query value (the spec's example).
    pub fn query<T: DeserializeOwned>(&mut self, name: &str) -> T {
        let Some(param) = self.op.param("query", name) else {
            panic!("no query parameter {name}");
        };
        let value = spec::sample(&param["schema"], 0);
        self.query.insert(name.to_owned(), value.clone());
        decode(value, &format!("query {name}"))
    }

    /// The body (the spec's example). For types with choices, checks that `T` reads every
    /// choice, and returns the first one.
    pub fn body<T: DeserializeOwned + Serialize>(&mut self) -> T {
        let (schema, multipart_only) = match (
            self.op.body("application/json"),
            self.op.body("multipart/form-data"),
        ) {
            (Some(json), _) => (json, false),
            (None, Some(multipart)) => (multipart, true),
            (None, None) => panic!("the spec has no request body"),
        };
        let mut samples = ops::samples(schema);
        if multipart_only {
            samples = samples
                .into_iter()
                .map(|s| ops::without_files(s, schema))
                .collect();
        }
        for (i, sample) in samples.iter().enumerate() {
            for p in check_object::<T>(sample) {
                self.problems.push(format!("body (choice {i}): {p}"));
            }
        }
        let sample = samples.swap_remove(0);
        self.body = Some(sample.clone());
        decode(sample, "body")
    }

    /// A file to send (one).
    pub fn file(&mut self) -> File {
        self.files += 1;
        File::new("sample.png", FILE_DATA.to_vec()).content_type("image/png")
    }

    /// Files to send (sent as `files[n]`; two).
    pub fn files(&mut self) -> Vec<File> {
        vec![self.file(), self.file()]
    }

    /// The audit log reason.
    pub fn reason(&mut self) -> String {
        self.reason = Some(REASON.to_owned());
        REASON.to_owned()
    }

    /// An `OAuth2` access token.
    pub fn token(&mut self) -> BearerToken {
        BearerToken::new("sample-access-token")
    }
}

/// Panics if it cannot be read (`check` picks it up as a problem).
fn decode<T: DeserializeOwned>(value: Value, what: &str) -> T {
    match serde_json::from_value(value.clone()) {
        Ok(v) => v,
        Err(e) => panic!("{what}: failed to decode {value}: {e}"),
    }
}

/// Reads the JSON `sample` with all fields set as `T`, and looks for fields missed when reading or writing.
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
    let written = spec::paths(&serde_json::to_value(&value).expect("serialize"));
    for path in spec::paths(sample) {
        if !written.contains(&path) {
            problems.push(format!("not written: {path}"));
        }
    }
    problems
}

/// Reads the response JSON (None if there is no body) as `T`, and looks for fields missed when reading.
fn decode_response<T: DeserializeOwned>(sample: Option<&Value>) -> Vec<String> {
    let Some(sample) = sample else {
        // No body (204) is read as null
        return match serde_json::from_value::<T>(Value::Null) {
            Ok(_) => Vec::new(),
            Err(e) => vec![format!("cannot read an empty response: {e}")],
        };
    };
    let mut ignored = Vec::new();
    match serde_ignored::deserialize::<_, _, T>(sample.clone(), |path| {
        ignored.push(path.to_string());
    }) {
        Ok(_) => ignored
            .into_iter()
            // If a value without fields was discarded whole (`IgnoredAny`), nothing was missed
            .filter(|p| !(p == "." && spec::paths(sample).is_empty()))
            .map(|p| format!("not read: {p}"))
            .collect(),
        Err(e) => vec![format!("failed to decode: {e}")],
    }
}

/// Turns a `snake_case` `operationId` into a struct name (`UpperCamelCase`).
pub fn type_name_of(id: &str) -> String {
    id.split('_')
        .map(|w| {
            let mut c = w.chars();
            c.next()
                .map(|f| f.to_uppercase().chain(c).collect::<String>())
                .unwrap_or_default()
        })
        .collect()
}

/// The name of `R` (without the module and type arguments).
fn short_type_name<R>() -> &'static str {
    let full = std::any::type_name::<R>();
    let base = full.split('<').next().unwrap_or(full);
    base.rsplit("::").next().unwrap_or(base)
}

/// Checks one operation.
fn check<R: Request>(op: &Op, build: fn(&mut Sampler) -> R, response: ResponseKind) -> Vec<String> {
    let mut problems = Vec::new();

    // Name
    let expected = type_name_of(op.id);
    if short_type_name::<R>() != expected {
        problems.push(format!(
            "type name {} should be {expected}",
            short_type_name::<R>()
        ));
    }

    let mut s = Sampler::new(op);
    let built = catch_unwind(AssertUnwindSafe(|| build(&mut s)));
    problems.append(&mut s.problems);
    let request = match built {
        Ok(r) => r,
        Err(e) => {
            let message = e
                .downcast_ref::<String>()
                .cloned()
                .or_else(|| e.downcast_ref::<&str>().map(|s| (*s).to_owned()))
                .unwrap_or_default();
            problems.push(format!("failed to build the request: {message}"));
            return problems;
        }
    };

    check_route(op, &s, &request, &mut problems);
    check_query(op, &s, &request, &mut problems);
    check_body(op, &s, &request, &mut problems);
    check_response(op, &response, &mut problems);
    check_auth(op, &request, &mut problems);
    check_reason(op, &s, &request, &mut problems);
    problems
}

/// (a) Method and path.
fn check_route<R: Request>(op: &Op, s: &Sampler, request: &R, problems: &mut Vec<String>) {
    let route = request.route();
    if route.method().as_str() != op.method {
        problems.push(format!("method {} should be {}", route.method(), op.method));
    }
    if route.template() != op.path {
        problems.push(format!(
            "template {} should be {}",
            route.template(),
            op.path
        ));
        return;
    }
    let mut expected = op.path.to_owned();
    for name in op.names("path") {
        match s.path.get(name) {
            Some(value) => expected = expected.replace(&format!("{{{name}}}"), value),
            None => problems.push(format!("path parameter {name} was not sampled")),
        }
    }
    if route.path() != expected {
        problems.push(format!(
            "path {} should be {expected} (are the path values swapped?)",
            route.path()
        ));
    }
}

/// (b) Query. Whether every field in the spec is sent under the spec's name, exactly as given.
fn check_query<R: Request>(op: &Op, s: &Sampler, request: &R, problems: &mut Vec<String>) {
    let mut query = Query::default();
    request.query(&mut query);
    let query = match query.into_result() {
        Ok(q) => q,
        Err(e) => {
            problems.push(format!("query: {e}"));
            return;
        }
    };
    let spec_names: BTreeSet<&str> = op.names("query").into_iter().collect();
    let sent: BTreeSet<&str> = query.pairs().iter().map(|(k, _)| *k).collect();
    for name in &spec_names {
        if !s.query.contains_key(*name) {
            problems.push(format!("query {name} was not sampled (not supported?)"));
        } else if !sent.contains(name) {
            problems.push(format!("query {name} is not sent"));
        }
    }
    for name in &sent {
        if !spec_names.contains(name) {
            problems.push(format!("query {name} is not in the spec"));
        }
    }
    for (name, value) in &s.query {
        let mut expected = Query::default();
        let key: &'static str = spec_names
            .iter()
            .find(|n| *n == name)
            .copied()
            .unwrap_or("?");
        expected.push(key, value);
        let expected: Vec<&String> = expected.pairs().iter().map(|(_, v)| v).collect();
        let actual: Vec<&String> = query
            .pairs()
            .iter()
            .filter(|(k, _)| k == name)
            .map(|(_, v)| v)
            .collect();
        // Timestamps are fine if they denote the same time, even if written differently
        let date_time = op
            .param("query", name)
            .is_some_and(|p| p["schema"]["format"] == "date-time");
        if expected != actual && !(date_time && same_times(&expected, &actual)) {
            problems.push(format!(
                "query {name} is sent as {actual:?}, expected {expected:?}"
            ));
        }
    }
}

/// Whether sequences of timestamp strings denote the same times.
fn same_times(a: &[&String], b: &[&String]) -> bool {
    let parse = |s: &str| serde_json::from_value::<oxicord_model::Timestamp>(Value::from(s)).ok();
    a.len() == b.len()
        && a.iter().zip(b).all(|(a, b)| {
            let (a, b) = (parse(a), parse(b));
            a.is_some() && a == b
        })
}

/// (c) Body.
fn check_body<R: Request>(op: &Op, s: &Sampler, request: &R, problems: &mut Vec<String>) {
    let body = match request.body() {
        Ok(b) => b,
        Err(e) => {
            problems.push(format!("failed to encode the body: {e}"));
            return;
        }
    };
    let json = op.body("application/json");
    let multipart = op.body("multipart/form-data");

    if !op.has_body() {
        if !matches!(body, Body::Empty) {
            problems.push("sends a body, but the spec has none".into());
        }
        return;
    }
    let Some(sample) = &s.body else {
        // An empty body (`{}`) need not be sent
        let empty = json.is_some_and(|j| spec::sample(j, 0) == serde_json::json!({}));
        if !(empty && matches!(body, Body::Empty)) {
            problems.push("the body was not sampled (Sampler::body)".into());
        }
        return;
    };

    match (&body, json, multipart) {
        (Body::Empty, _, _) => problems.push("sends no body".into()),
        (Body::Json(bytes), Some(_), _) => {
            if s.files > 0 {
                problems.push("files were given, but the body is JSON".into());
            }
            check_sent_json(bytes, sample, "body", problems);
        }
        (Body::Json(_), None, _) => {
            problems.push("sends JSON, but the spec has only multipart".into());
        }
        (Body::Multipart(_), _, None) => {
            problems.push("sends multipart, but the spec has none".into());
        }
        // No spec operation uses x-www-form-urlencoded (only the OAuth2 token URL uses it)
        (Body::UrlEncoded(_), _, _) => {
            problems.push("sends x-www-form-urlencoded, but the spec has none".into());
        }
        (Body::Multipart(form), Some(_), Some(multipart)) => {
            // JSON goes in payload_json, and files are sent as files[n]
            let (_, spec_files) = ops::multipart_fields(multipart);
            let mut names = Vec::new();
            for part in form.parts() {
                names.push(part.name.clone());
                if part.name == "payload_json" {
                    check_sent_json(&part.data, sample, "payload_json", problems);
                } else if !(part.name.starts_with("files[") || spec_files.contains(&part.name)) {
                    problems.push(format!("multipart part {} is not in the spec", part.name));
                } else if part.filename.is_none() {
                    problems.push(format!("multipart part {} has no filename", part.name));
                }
            }
            if !names.iter().any(|n| n == "payload_json") {
                problems.push("multipart has no payload_json".into());
            }
            let files = names.iter().filter(|n| *n != "payload_json").count();
            if files != s.files {
                problems.push(format!(
                    "{} files were given, but {files} are sent",
                    s.files
                ));
            }
        }
        (Body::Multipart(form), None, Some(multipart)) => {
            // A multipart body without JSON has one part per field
            let (fields, spec_files) = ops::multipart_fields(multipart);
            let mut expected: BTreeSet<String> = fields.into_iter().collect();
            expected.extend(spec_files.iter().cloned());
            let sent: BTreeSet<String> = form.parts().iter().map(|p| p.name.clone()).collect();
            for name in expected.difference(&sent) {
                problems.push(format!("multipart part {name} is not sent"));
            }
            for name in sent.difference(&expected) {
                problems.push(format!("multipart part {name} is not in the spec"));
            }
            for part in form.parts() {
                if spec_files.contains(&part.name) != part.filename.is_some() {
                    problems.push(format!(
                        "multipart part {} should be a file iff the spec says binary",
                        part.name
                    ));
                }
            }
        }
        _ => problems.push("sends a kind of body this check does not know".into()),
    }

    // If files can be passed (the spec's multipart has files[n]), make it possible to pass them
    if let Some(multipart) = multipart {
        let (_, spec_files) = ops::multipart_fields(multipart);
        if !spec_files.is_empty() && s.files == 0 {
            problems.push(format!(
                "the spec takes files ({}), but none were given",
                spec_files.join(", ")
            ));
        }
    }
}

/// Whether the JSON sent contains every field of the example.
fn check_sent_json(bytes: &[u8], sample: &Value, what: &str, problems: &mut Vec<String>) {
    let sent: Value = match serde_json::from_slice(bytes) {
        Ok(v) => v,
        Err(e) => {
            problems.push(format!("{what} is not JSON: {e}"));
            return;
        }
    };
    let sent_paths = spec::paths(&sent);
    for path in spec::paths(sample) {
        if !sent_paths.contains(&path) {
            problems.push(format!("{what}: not sent: {path}"));
        }
    }
}

/// (d) Response. Whether every success response can be read.
fn check_response(op: &Op, kind: &ResponseKind, problems: &mut Vec<String>) {
    for (code, content) in op.successes() {
        match (kind, content) {
            (ResponseKind::Json(read), None) => {
                for p in read(None) {
                    problems.push(format!("response {code}: {p}"));
                }
            }
            (ResponseKind::Json(read), Some(("application/json", schema))) => {
                for (i, sample) in ops::samples(schema).iter().enumerate() {
                    for p in read(Some(sample)) {
                        problems.push(format!("response {code} (choice {i}): {p}"));
                    }
                }
            }
            (ResponseKind::Json(_), Some((content_type, _))) => problems.push(format!(
                "response {code} is {content_type}; register with Registry::raw"
            )),
            (ResponseKind::Raw, Some(("application/json", _)) | None) => {
                problems.push(format!(
                    "response {code} is JSON or empty; register with Registry::op"
                ));
            }
            (ResponseKind::Raw, Some(_)) | (ResponseKind::RawAny, _) => {}
        }
    }
}

/// Operations where the `OpenAPI` spec allows a bot token, but the official docs say only an
/// `OAuth2` access token (Bearer). When they disagree, the docs win
/// (src/endpoints/mod.rs).
const BEARER_ONLY_PER_DOCS: &[&str] = &[
    // Permissions in application-commands.mdx:
    // "Authenticating with a bot token will result in an error."
    "set_guild_application_command_permissions",
];

/// (e) Authentication.
fn check_auth<R: Request>(op: &Op, request: &R, problems: &mut Vec<String>) {
    let security = op.security();
    let optional = security.iter().any(Vec::is_empty);
    let bot =
        security.iter().any(|s| s.contains(&"BotToken")) && !BEARER_ONLY_PER_DOCS.contains(&op.id);
    let oauth = security.iter().any(|s| s.contains(&"OAuth2"));
    // Those authenticated by the token in the URL do not send the bot token (nor are subject to the global limit)
    let token_in_path =
        op.path.contains("{webhook_token}") || op.path.contains("{interaction_token}");
    let auth = request.auth();
    let ok = match auth {
        Auth::None => optional,
        Auth::Bot => bot && !token_in_path,
        Auth::Bearer(_) => oauth && !bot,
        // Identifying with the client ID and secret (Basic) is only for the OAuth2 token URL, which is not in the spec.
        // Unknown authentication (added later) cannot be said to match the spec either
        _ => false,
    };
    if !ok {
        let expected = if token_in_path {
            "None"
        } else if optional {
            "None or Bot"
        } else if bot {
            "Bot"
        } else {
            "Bearer"
        };
        problems.push(format!(
            "auth is {auth:?}, but the spec says {expected} ({security:?})"
        ));
    }
}

/// (f) Audit log reason. Whether only those the docs say support it can send one.
fn check_reason<R: Request>(op: &Op, s: &Sampler, request: &R, problems: &mut Vec<String>) {
    let doc = ROUTES.get(&(op.method.clone(), docs::normalize(op.path)));
    let documented = doc.is_some_and(|r| r.audit_log_reason);
    let source = doc.map_or_else(
        || "not in the docs".to_owned(),
        |d| format!("{} \"{}\"", d.file, d.title),
    );
    match (documented, &s.reason, request.audit_log_reason()) {
        (true, None, _) => problems.push(format!(
            "the docs ({source}) support X-Audit-Log-Reason, but no reason was given"
        )),
        (true, Some(given), sent) if sent != Some(given.as_str()) => {
            problems.push(format!("reason {given:?} was given, but {sent:?} is sent"));
        }
        (false, Some(_), _) | (false, None, Some(_)) => problems.push(format!(
            "sends X-Audit-Log-Reason, but the docs ({source}) do not support it"
        )),
        _ => {}
    }
}
