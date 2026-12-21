//! 公式ドキュメント (rikka/spec/discord-docs/*.mdx) の、エンドポイントの節を読む。
//!
//! 仕様 (`OpenAPI`) は `X-Audit-Log-Reason` に対応するかを書いていないので、
//! ドキュメントの「This endpoint supports the `X-Audit-Log-Reason` header.」で決める。

use std::collections::BTreeMap;
use std::sync::LazyLock;

/// ドキュメントのエンドポイント。鍵は `(メソッド, パラメータを {} にしたパス)`。
pub static ROUTES: LazyLock<BTreeMap<(String, String), DocRoute>> = LazyLock::new(load);

pub struct DocRoute {
    /// 節の見出し (`Modify Guild` など)。
    pub title: String,
    pub file: String,
    pub audit_log_reason: bool,
}

/// 仕様のパスを、ドキュメントと比べる形にする (`/guilds/{guild_id}` → `/guilds/{}`)。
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

/// `## ` / `### ` の見出しで区切った節。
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

/// 節の `<Route method="GET">/guilds/[\{guild.id\}](...)</Route>` を、
/// `(GET, /guilds/{guild.id})` にする。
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

/// Markdown のリンク `[文字](URL)` を文字だけにする。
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
