//! [`Route`] (行き先とレート制限の区分) と、それを作る `route!`。

use std::fmt;

use reqwest::Method;

/// 主要パラメータになる部分。template の中でこれと同じ区切りにある値を、
/// 書かれた順に繋いだものが主要パラメータになる。
const MAJOR_PARAMS: &[&str] = &[
    "{channel_id}",
    "{guild_id}",
    "{webhook_id}",
    "{webhook_token}",
    "{interaction_id}",
    "{interaction_token}",
];

/// [`Route`] を作る。template を 1 回だけ書き、実際のパスはそこから `format!` で作る
/// (template とパスが食い違わないように)。
///
/// ```ignore
/// route!(GET "/users/@me")
/// route!(POST "/channels/{channel_id}/messages", channel_id = self.channel_id)
/// ```
///
/// 主要パラメータは template から決まる ([`Route::new`])。
macro_rules! route {
    ($method:ident $template:literal $(, $($args:tt)*)?) => {
        $crate::Route::new(
            ::reqwest::Method::$method,
            $template,
            format!($template $(, $($args)*)?),
        )
    };
}
pub(crate) use route;

/// 1 件のリクエストの行き先と、レート制限上の区分。
///
/// Discord のレート制限は「ルートの形 (template)」と「主要パラメータ (major)」の
/// 組で区切られる。主要パラメータは `channel_id` / `guild_id` / `webhook_id` (+token) /
/// interaction (id, token)。それ以外の ID (`message_id` など) は同じ bucket として数える。
#[derive(Clone)]
pub struct Route {
    pub(crate) method: Method,
    /// ログやエラーに出す、ID やトークンを含まない形。例: `/channels/{channel_id}/messages`
    pub(crate) template: &'static str,
    /// 実際に叩くパス。例: `/channels/123/messages`
    pub(crate) path: String,
    /// 主要パラメータ。ない場合は空。interaction token を含むことがあるので外に出さない。
    pub(crate) major: String,
}

impl Route {
    /// `template` はログ用の形、`path` は実際のパス。区切り (`/`) の数は同じにする。
    ///
    /// 主要パラメータは、template の `{channel_id}` などと同じ位置にある path の値から決まる。
    /// crate の中では、template を 1 回だけ書けばよい `route!` を使う。
    #[must_use]
    pub fn new(method: Method, template: &'static str, path: impl Into<String>) -> Self {
        let path = path.into();
        // path はトークンを含むことがあるので、メッセージには template だけを出す
        debug_assert_eq!(
            template.split('/').count(),
            path.split('/').count(),
            "path does not match the route template {template}"
        );
        let major = major_of(template, &path);
        Self {
            method,
            template,
            path,
            major,
        }
    }

    /// HTTP のメソッド。
    #[must_use]
    pub fn method(&self) -> &Method {
        &self.method
    }

    /// ID やトークンを含まないパスの形 (ログやエラーに出してよい)。
    #[must_use]
    pub fn template(&self) -> &'static str {
        self.template
    }

    /// 実際に叩くパス。token を含むことがあるので、ログやエラーには出さない。
    #[must_use]
    pub fn path(&self) -> &str {
        &self.path
    }

    /// bucket がまだ分からないときに使う区分。
    pub(crate) fn key(&self) -> String {
        format!("{} {} {}", self.method, self.template, self.major)
    }

    /// 同じリクエストを繰り返しても結果が変わらないメソッドか (5xx で再試行してよいか)。
    pub(crate) fn is_idempotent(&self) -> bool {
        matches!(self.method, Method::GET | Method::PUT | Method::DELETE)
    }
}

fn major_of(template: &str, path: &str) -> String {
    // クエリは主要パラメータに関係しない
    let path = path.split_once('?').map_or(path, |(path, _)| path);
    template
        .split('/')
        .zip(path.split('/'))
        .filter(|(t, _)| MAJOR_PARAMS.contains(t))
        .map(|(_, p)| p)
        .collect::<Vec<_>>()
        .join("/")
}

// path にトークンが入ることがあるので、template だけを出す。
impl fmt::Debug for Route {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} {}", self.method, self.template)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_path_from_template() {
        let r = route!(GET "/users/@me");
        assert_eq!(r.method, Method::GET);
        assert_eq!(r.template, "/users/@me");
        assert_eq!(r.path, "/users/@me");
        assert_eq!(r.major, "");

        let channel_id = 123;
        let r = route!(PATCH "/channels/{channel_id}/messages/{message_id}", channel_id = channel_id, message_id = 9);
        assert_eq!(r.template, "/channels/{channel_id}/messages/{message_id}");
        assert_eq!(r.path, "/channels/123/messages/9");
        // message_id は主要パラメータではない
        assert_eq!(r.major, "123");
    }

    #[test]
    fn derives_major_from_template() {
        let r = route!(GET "/guilds/{guild_id}/members", guild_id = 5);
        assert_eq!(r.major, "5");

        let r = route!(POST "/webhooks/{webhook_id}/{webhook_token}", webhook_id = 1, webhook_token = "tok");
        assert_eq!(r.major, "1/tok");

        let r = route!(
            POST "/interactions/{interaction_id}/{interaction_token}/callback",
            interaction_id = 7,
            interaction_token = "tok",
        );
        assert_eq!(r.major, "7/tok");

        // followup は Webhook のエンドポイントを使うので、webhook_id (= application_id) と
        // webhook_token (= interaction token) の組で区切られる
        let r = route!(
            PATCH "/webhooks/{webhook_id}/{webhook_token}/messages/@original",
            webhook_id = 3,
            webhook_token = "tok",
        );
        assert_eq!(r.major, "3/tok");

        let r = Route::new(
            Method::GET,
            "/channels/{channel_id}/messages",
            "/channels/1/messages?limit=10",
        );
        assert_eq!(r.major, "1");
    }

    #[test]
    fn debug_shows_only_the_template() {
        let r = route!(POST "/webhooks/{webhook_id}/{webhook_token}", webhook_id = 1, webhook_token = "secret");
        assert_eq!(
            format!("{r:?}"),
            "POST /webhooks/{webhook_id}/{webhook_token}"
        );
    }

    #[test]
    #[cfg(debug_assertions)]
    #[should_panic(expected = "path does not match the route template /channels/{channel_id}")]
    fn rejects_path_with_different_segments() {
        let _ = Route::new(Method::GET, "/channels/{channel_id}", "/channels/1/2");
    }
}
