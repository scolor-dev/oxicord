//! Reads the endpoint sections of the official docs (spec/discord-docs/*.mdx).
//!
//! The `OpenAPI` spec does not say whether an endpoint supports `X-Audit-Log-Reason`, so it is
//! decided by the docs' "This endpoint supports the `X-Audit-Log-Reason` header."
//!
//! Endpoints not in the `OpenAPI` spec ([`DOCS_ONLY`]) are also found from what is read here.

use std::collections::BTreeMap;
use std::sync::LazyLock;

/// The endpoints in the docs. The key is `(method, path with parameters as {})`.
pub static ROUTES: LazyLock<BTreeMap<(String, String), DocRoute>> = LazyLock::new(load);

pub struct DocRoute {
    /// The section heading (`Modify Guild`, etc.).
    pub title: String,
    pub file: String,
    pub audit_log_reason: bool,
}

/// Endpoints in the docs but not in the `OpenAPI` spec (in the `POST /oauth2/token` form).
///
/// Besides the sections' `<Route>`s, the API URLs (`https://discord.com/api/...`) in the
/// `OAuth2 URLs` table of oauth2.mdx are included. The table has no methods, but the text says
/// "`POST` request to the token (revocation) URL" for both, so they are `POST`.
pub static DOCS_ONLY: LazyLock<std::collections::BTreeSet<String>> = LazyLock::new(|| {
    let spec: std::collections::BTreeSet<(String, String)> = crate::ops::OPS
        .values()
        .map(|op| (op.method.clone(), normalize(op.path)))
        .collect();
    let mut out: std::collections::BTreeSet<String> = ROUTES
        .keys()
        .filter(|key| !spec.contains(*key))
        .map(|(method, path)| format!("{method} {path}"))
        .collect();
    out.extend(oauth2_urls().into_iter().map(|path| format!("POST {path}")));
    out
});

/// The paths of the API URLs in the `OAuth2 URLs` table of oauth2.mdx (`/oauth2/token`, etc.).
fn oauth2_urls() -> Vec<String> {
    const API: &str = "https://discord.com/api";
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../spec/discord-docs/oauth2.mdx"
    );
    let text = std::fs::read_to_string(path).expect("read oauth2.mdx");
    let table = text
        .split_once("###### OAuth2 URLs")
        .expect("OAuth2 URLs table")
        .1;
    table
        .lines()
        .skip_while(|l| !l.starts_with('|'))
        .take_while(|l| l.starts_with('|'))
        .filter_map(|l| l.trim_start_matches('|').split('|').next())
        .filter_map(|url| url.trim().strip_prefix(API))
        .map(str::to_owned)
        .collect()
}

/// Turns a spec path into the form compared with the docs (`/guilds/{guild_id}` -> `/guilds/{}`).
pub fn normalize(path: &str) -> String {
    let mut out = String::new();
    let mut in_param = false;
    for c in path.chars() {
        match c {
            '{' => {
                in_param = true;
                out.push_str("{}");
            }
            '}' => in_param = false,
            _ if in_param => {}
            c => out.push(c),
        }
    }
    out
}

fn load() -> BTreeMap<(String, String), DocRoute> {
    let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/../../spec/discord-docs");
    let mut files: Vec<_> = std::fs::read_dir(dir)
        .expect("docs dir")
        .map(|e| e.expect("entry").path())
        .filter(|p| p.extension().is_some_and(|e| e == "mdx"))
        .collect();
    files.sort();

    let mut out = BTreeMap::new();
    for path in files {
        let file = path.file_name().unwrap().to_string_lossy().into_owned();
        let text = std::fs::read_to_string(&path).expect("read docs");
        for section in sections(&text) {
            let title = section
                .lines()
                .next()
                .unwrap_or("")
                .trim_start_matches('#')
                .trim()
                .to_owned();
            let audit_log_reason = section.contains("`X-Audit-Log-Reason` header");
            for (method, route) in routes(section) {
                out.insert(
                    (method, normalize(&route)),
                    DocRoute {
                        title: title.clone(),
                        file: file.clone(),
                        audit_log_reason,
                    },
                );
            }
        }
    }
    out
}

/// Sections delimited by `## ` / `### ` headings.
fn sections(text: &str) -> Vec<&str> {
    let mut starts = vec![0];
    let mut offset = 0;
    for line in text.split_inclusive('\n') {
        if line.starts_with("## ") || line.starts_with("### ") {
            starts.push(offset);
        }
        offset += line.len();
    }
    starts.push(text.len());
    starts.windows(2).map(|w| &text[w[0]..w[1]]).collect()
}

/// Turns a section's `<Route method="GET">/guilds/[\{guild.id\}](...)</Route>` into
/// `(GET, /guilds/{guild.id})`.
fn routes(section: &str) -> Vec<(String, String)> {
    const OPEN: &str = "<Route method=\"";
    let mut out = Vec::new();
    let mut rest = section;
    while let Some(start) = rest.find(OPEN) {
        rest = &rest[start + OPEN.len()..];
        let Some((method, after)) = rest.split_once("\">") else {
            break;
        };
        let Some((route, after)) = after.split_once("</Route>") else {
            break;
        };
        out.push((method.to_owned(), unlink(route).replace(['\\'], "")));
        rest = after;
    }
    out
}

/// Turns a Markdown link `[text](URL)` into just the text.
fn unlink(s: &str) -> String {
    let mut out = String::new();
    let mut rest = s;
    while let Some(open) = rest.find('[') {
        out.push_str(&rest[..open]);
        let after = &rest[open + 1..];
        match after.find("](") {
            Some(close) => {
                out.push_str(&after[..close]);
                let url = &after[close + 2..];
                rest = url.find(')').map_or("", |end| &url[end + 1..]);
            }
            None => {
                out.push('[');
                rest = after;
            }
        }
    }
    out.push_str(rest);
    out
}

#[test]
fn finds_routes_that_only_the_docs_have() {
    assert!(DOCS_ONLY.contains("POST /oauth2/token"), "{:?}", *DOCS_ONLY);
    assert!(DOCS_ONLY.contains("POST /oauth2/token/revoke"));
    // Those in the spec are not included
    assert!(!DOCS_ONLY.contains("GET /oauth2/@me"));
    assert!(!DOCS_ONLY.contains("PATCH /guilds/{}"));
}

#[test]
fn reads_routes_and_audit_log_reason() {
    let modify = &ROUTES[&("PATCH".to_owned(), "/guilds/{}".to_owned())];
    assert_eq!(modify.title, "Modify Guild");
    assert!(modify.audit_log_reason);
    let get = &ROUTES[&("GET".to_owned(), "/guilds/{}/preview".to_owned())];
    assert!(!get.audit_log_reason);
    assert_eq!(
        normalize("/guilds/{guild_id}/members/{user_id}"),
        "/guilds/{}/members/{}"
    );
}
