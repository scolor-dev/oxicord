//! [`Request`] (1 つのエンドポイント) と、認証・クエリの組み立て。

use std::fmt;

use discord_model::{AccessToken, ApplicationId};
use serde::Serialize;
use serde_json::Value;

use crate::oauth2::Secret;
use crate::{Body, FromResponse, Route};

/// 1 つのエンドポイント。
///
/// エンドポイントを足すときは、この trait を実装した構造体を 1 つ作るだけでよい。
/// 送信・レート制限・エラー処理 ([`crate::Rest::send`]) には手を入れない。
pub trait Request {
    /// 成功したときの戻り値。本文がない (204) エンドポイントは `()`。
    /// JSON でない本文 (画像など) は [`crate::RawResponse`]。
    type Response: FromResponse;

    /// メソッドとパス ([`crate::Route`]。crate の中では `route!` で作る)。
    fn route(&self) -> Route;

    /// クエリ文字列。あるときだけ実装し、項目を [`Query::push`] で足す。
    fn query(&self, query: &mut Query) {
        let _ = query;
    }

    /// 本文。ないときは実装しない ([`Body::Empty`])。
    fn body(&self) -> Result<Body, serde_json::Error> {
        Ok(Body::Empty)
    }

    /// どの認証で送るか。既定は bot のトークン ([`Auth::Bot`])。
    fn auth(&self) -> Auth<'_> {
        Auth::Bot
    }

    /// 監査ログに残す理由 (`X-Audit-Log-Reason`)。対応するエンドポイントだけが実装する。
    fn audit_log_reason(&self) -> Option<&str> {
        None
    }
}

/// どの認証で送るか。
#[derive(Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum Auth<'a> {
    /// `Authorization: Bot <token>` を付ける ([`crate::Rest`] が持つ bot のトークン)。
    Bot,
    /// 付けない。interaction への返答や followup、Webhook など、URL の token で
    /// 認証されるエンドポイント用。グローバルのレート制限も受けない。
    None,
    /// `Authorization: Bearer <token>` を付ける (`OAuth2` のユーザーのアクセストークン)。
    /// bot のグローバルのレート制限は受けない。
    Bearer(&'a BearerToken),
    /// `Authorization: Basic <base64(client_id:client_secret)>` を付ける
    /// (`OAuth2` のトークンの URL で、アプリがクライアントとして名乗る。`client_secret_basic`)。
    /// bot のグローバルのレート制限は受けない。
    Basic {
        /// アプリの ID。
        client_id: ApplicationId,
        /// クライアントの秘密。
        client_secret: &'a Secret,
    },
}

// トークンと秘密を出さない
impl fmt::Debug for Auth<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Bot => f.write_str("Bot"),
            Self::None => f.write_str("None"),
            Self::Bearer(_) => f.write_str("Bearer(<redacted>)"),
            Self::Basic { client_id, .. } => write!(f, "Basic({client_id}:<redacted>)"),
        }
    }
}

/// `OAuth2` のアクセストークン (`Authorization: Bearer` で送るもの)。
///
/// 前後の空白と先頭の `Bearer ` を取り除いた形で持つ。Debug は伏せ字にする。
#[derive(Clone, PartialEq, Eq)]
pub struct BearerToken(String);

impl BearerToken {
    #[must_use]
    pub fn new(raw: &str) -> Self {
        let raw = raw.trim();
        Self(raw.strip_prefix("Bearer ").unwrap_or(raw).trim().to_owned())
    }

    /// トークンそのもの。送信するときだけ使い、ログには出さない。
    #[must_use]
    pub fn expose(&self) -> &str {
        &self.0
    }
}

// トークンを出さない
impl fmt::Debug for BearerToken {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("BearerToken(<redacted>)")
    }
}

impl From<&str> for BearerToken {
    fn from(raw: &str) -> Self {
        Self::new(raw)
    }
}

impl From<String> for BearerToken {
    fn from(raw: String) -> Self {
        Self::new(&raw)
    }
}

impl From<&AccessToken> for BearerToken {
    fn from(token: &AccessToken) -> Self {
        Self::new(&token.access_token)
    }
}

/// bot のトークンの代わりに、ユーザーのアクセストークンで送る。
///
/// bot と `OAuth2` のどちらでも使えるエンドポイント (`GET /users/@me` など) を、
/// ユーザーとして呼ぶときに包む。
///
/// ```no_run
/// # async fn f(rest: discord_rest::Rest) -> Result<(), discord_rest::Error> {
/// use discord_rest::{Bearer, endpoints::GetMyUser};
///
/// let user = rest.send(&Bearer::new(GetMyUser, "access-token")).await?;
/// # Ok(()) }
/// ```
#[derive(Debug, Clone)]
pub struct Bearer<R> {
    /// 包むエンドポイント。
    pub request: R,
    /// ユーザーのアクセストークン。
    pub token: BearerToken,
}

impl<R> Bearer<R> {
    #[must_use]
    pub fn new(request: R, token: impl Into<BearerToken>) -> Self {
        Self {
            request,
            token: token.into(),
        }
    }
}

impl<R: Request> Request for Bearer<R> {
    type Response = R::Response;

    fn route(&self) -> Route {
        self.request.route()
    }

    fn query(&self, query: &mut Query) {
        self.request.query(query);
    }

    fn body(&self) -> Result<Body, serde_json::Error> {
        self.request.body()
    }

    fn auth(&self) -> Auth<'_> {
        Auth::Bearer(&self.token)
    }

    fn audit_log_reason(&self) -> Option<&str> {
        self.request.audit_log_reason()
    }
}

/// クエリ文字列。
///
/// 値は JSON にしたときの形で書く (Discord の決まりに合わせる)。
/// - null (`None`) は項目ごと省く。
/// - 真偽値は `true` / `false`、数値はそのまま、文字列 (ID や時刻も) はそのまま。
/// - 配列は同じ名前を繰り返す (`?id=1&id=2`)。
///
/// 値を JSON にできなかったときは、送るときに [`crate::Error::Encode`] になる。
#[derive(Debug, Default)]
pub struct Query {
    pairs: Vec<(&'static str, String)>,
    error: Option<serde_json::Error>,
}

impl Query {
    /// 項目を足す。`None` なら何もしない。
    pub fn push<T: Serialize + ?Sized>(&mut self, key: &'static str, value: &T) {
        if self.error.is_some() {
            return;
        }
        match serde_json::to_value(value) {
            Ok(value) => self.push_value(key, value, true),
            Err(e) => self.error = Some(e),
        }
    }

    /// 配列を、同じ名前の繰り返しではなく `,` で繋いだ 1 つの値で足す
    /// (`?sku_ids=1,2` のように、公式ドキュメントが区切りを指定しているもの)。
    pub fn push_joined<T: Serialize>(&mut self, key: &'static str, values: Option<&[T]>) {
        let Some(values) = values else {
            return;
        };
        let mut parts = Vec::new();
        for v in values {
            match serde_json::to_value(v) {
                Ok(v) => match scalar(v) {
                    Ok(Some(s)) => parts.push(s),
                    Ok(None) => {}
                    Err(e) => {
                        self.error.get_or_insert(e);
                        return;
                    }
                },
                Err(e) => {
                    self.error.get_or_insert(e);
                    return;
                }
            }
        }
        self.pairs.push((key, parts.join(",")));
    }

    fn push_value(&mut self, key: &'static str, value: Value, top: bool) {
        match value {
            Value::Array(items) if top => {
                for item in items {
                    self.push_value(key, item, false);
                }
            }
            v => match scalar(v) {
                Ok(Some(s)) => self.pairs.push((key, s)),
                Ok(None) => {}
                Err(e) => {
                    self.error.get_or_insert(e);
                }
            },
        }
    }

    /// 足した項目 (名前と、エンコードする前の値)。
    #[must_use]
    pub fn pairs(&self) -> &[(&'static str, String)] {
        &self.pairs
    }

    /// 項目が 1 つもないか。
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.pairs.is_empty()
    }

    /// `a=1&b=2` の形 (先頭の `?` はつけない)。
    #[must_use]
    pub fn encode(&self) -> String {
        self.pairs
            .iter()
            .map(|(k, v)| format!("{}={}", percent_encode(k), percent_encode(v)))
            .collect::<Vec<_>>()
            .join("&")
    }

    /// 値を JSON にできなかったときはそのエラー。
    pub fn into_result(self) -> Result<Self, serde_json::Error> {
        match self.error {
            Some(e) => Err(e),
            None => Ok(self),
        }
    }
}

/// クエリの 1 つの値。null は None。
fn scalar(value: Value) -> Result<Option<String>, serde_json::Error> {
    match value {
        Value::Null => Ok(None),
        Value::Bool(b) => Ok(Some(b.to_string())),
        Value::Number(n) => Ok(Some(n.to_string())),
        Value::String(s) => Ok(Some(s)),
        Value::Array(_) | Value::Object(_) => {
            Err(<serde_json::Error as serde::ser::Error>::custom(
                "a query value must be a scalar or an array of scalars",
            ))
        }
    }
}

/// URL の中に入れられるようにする (英数字と `-_.~` 以外を `%XX` に)。
pub(crate) fn percent_encode(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for b in s.bytes() {
        if b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.' | b'~') {
            out.push(b as char);
        } else {
            out.push_str(&format!("%{b:02X}"));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use discord_model::{RoleId, UserId};

    use super::*;

    #[test]
    fn encodes_values_like_discord_expects() {
        let mut q = Query::default();
        q.push("with_counts", &Some(true));
        q.push("limit", &Some(100u32));
        q.push("after", &Some(UserId::new(42)));
        q.push("before", &None::<UserId>);
        q.push("query", &"a b&c=d/ü");
        q.push("author_id", &vec![UserId::new(1), UserId::new(2)]);
        q.push_joined("sku_ids", Some(&[RoleId::new(3), RoleId::new(4)][..]));
        q.push_joined("none", None::<&[u8]>);
        let q = q.into_result().unwrap();
        assert_eq!(
            q.encode(),
            "with_counts=true&limit=100&after=42&query=a%20b%26c%3Dd%2F%C3%BC\
             &author_id=1&author_id=2&sku_ids=3%2C4"
        );
    }

    #[test]
    fn rejects_objects() {
        let mut q = Query::default();
        q.push("x", &serde_json::json!({"a": 1}));
        assert!(q.into_result().is_err());
    }

    #[test]
    fn hides_bearer_tokens() {
        let token = BearerToken::new("Bearer secret");
        assert_eq!(token.expose(), "secret");
        assert!(!format!("{token:?} {:?}", Auth::Bearer(&token)).contains("secret"));
        let secret = Secret::new("client-secret");
        let basic = Auth::Basic {
            client_id: ApplicationId::new(1),
            client_secret: &secret,
        };
        assert_eq!(format!("{basic:?}"), "Basic(1:<redacted>)");
    }
}
