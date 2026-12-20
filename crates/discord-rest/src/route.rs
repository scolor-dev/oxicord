use reqwest::Method;

/// 1 件のリクエストの行き先と、レート制限上の区分。
///
/// Discord のレート制限は「ルートの形 (template)」と「主要パラメータ (major)」の
/// 組で区切られる。主要パラメータは channel_id / guild_id / webhook_id (+token)。
/// それ以外の ID (message_id など) は同じ bucket として数える。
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
    /// `template` はログ用の形、`path` は実際のパス。
    pub fn new(method: Method, template: &'static str, path: impl Into<String>) -> Self {
        Self {
            method,
            template,
            path: path.into(),
            major: String::new(),
        }
    }

    /// 主要パラメータを指定する (channel_id / guild_id / webhook_id など)。
    pub fn major(mut self, major: impl ToString) -> Self {
        self.major = major.to_string();
        self
    }

    pub fn method(&self) -> &Method {
        &self.method
    }

    pub fn template(&self) -> &'static str {
        self.template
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

// path にトークンが入ることがあるので、Debug には template だけを出す。
impl std::fmt::Debug for Route {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{} {}", self.method, self.template)
    }
}
