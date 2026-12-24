//! [`Route`] (the destination and rate limit category) and the `route!` macro that builds it.

use std::fmt;

use reqwest::Method;

/// Segments that are major parameters. The values in the same segments of the template,
/// joined in the order written, form the major parameter.
const MAJOR_PARAMS: &[&str] = &[
    "{channel_id}",
    "{guild_id}",
    "{webhook_id}",
    "{webhook_token}",
    "{interaction_id}",
    "{interaction_token}",
];

/// Builds a [`Route`]. The template is written only once, and the actual path is built from it
/// with `format!` (so the template and the path cannot disagree).
///
/// ```ignore
/// route!(GET "/users/@me")
/// route!(POST "/channels/{channel_id}/messages", channel_id = self.channel_id)
/// ```
///
/// The major parameter is derived from the template ([`Route::new`]).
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

/// The destination of one request and its rate limit category.
///
/// Discord rate limits are partitioned by the pair of "route shape (template)" and "major
/// parameter (major)". The major parameters are `channel_id` / `guild_id` / `webhook_id` (+token) /
/// interaction (id, token). Other IDs (`message_id`, etc.) count toward the same bucket.
#[derive(Clone)]
pub struct Route {
    pub(crate) method: Method,
    /// The form without IDs or tokens, shown in logs and errors. E.g. `/channels/{channel_id}/messages`
    pub(crate) template: &'static str,
    /// The path actually requested. E.g. `/channels/123/messages`
    pub(crate) path: String,
    /// The major parameter, empty if none. Never exposed, since it may contain an interaction token.
    pub(crate) major: String,
}

impl Route {
    /// `template` is the form for logs, `path` the actual path. Both must have the same number of `/` separators.
    ///
    /// The major parameter is taken from the values of `path` at the same positions as
    /// `{channel_id}` etc. in the template. Inside the crate, use `route!`, which needs the
    /// template written only once.
    #[must_use]
    pub fn new(method: Method, template: &'static str, path: impl Into<String>) -> Self {
        let path = path.into();
        // path may contain a token, so the message shows only the template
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

    /// The HTTP method.
    #[must_use]
    pub fn method(&self) -> &Method {
        &self.method
    }

    /// The shape of the path without IDs or tokens (safe to show in logs and errors).
    #[must_use]
    pub fn template(&self) -> &'static str {
        self.template
    }

    /// The path actually requested. Never shown in logs or errors, since it may contain a token.
    #[must_use]
    pub fn path(&self) -> &str {
        &self.path
    }

    /// The category used while the bucket is still unknown.
    pub(crate) fn key(&self) -> String {
        format!("{} {} {}", self.method, self.template, self.major)
    }

    /// Whether repeating the same request gives the same result (whether a 5xx may be retried).
    pub(crate) fn is_idempotent(&self) -> bool {
        matches!(self.method, Method::GET | Method::PUT | Method::DELETE)
    }
}

fn major_of(template: &str, path: &str) -> String {
    // The query does not affect the major parameter
    let path = path.split_once('?').map_or(path, |(path, _)| path);
    template
        .split('/')
        .zip(path.split('/'))
        .filter(|(t, _)| MAJOR_PARAMS.contains(t))
        .map(|(_, p)| p)
        .collect::<Vec<_>>()
        .join("/")
}

// path may contain a token, so only the template is shown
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
        // message_id is not a major parameter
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

        // Followups use the Webhook endpoints, so they are partitioned by the pair of
        // webhook_id (= application_id) and webhook_token (= interaction token)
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
