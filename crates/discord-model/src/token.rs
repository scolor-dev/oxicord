use std::fmt;

/// bot のトークン。
///
/// 前後の空白と先頭の `Bot ` を取り除いた形で持つ (どちらの形で渡されても同じになる)。
/// ログやエラーに出さないよう、Debug は伏せ字にし、Display は実装しない。
/// 中身が要るとき (認証ヘッダや Identify) だけ [`Token::expose`] で取り出す。
#[derive(Clone, PartialEq, Eq)]
pub struct Token(String);

impl Token {
    #[must_use]
    pub fn new(raw: &str) -> Self {
        let raw = raw.trim();
        Self(raw.strip_prefix("Bot ").unwrap_or(raw).trim().to_owned())
    }

    /// トークンそのもの。送信するときだけ使い、ログには出さない。
    #[must_use]
    pub fn expose(&self) -> &str {
        &self.0
    }
}

impl fmt::Debug for Token {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Token(<redacted>)")
    }
}

impl From<&str> for Token {
    fn from(raw: &str) -> Self {
        Self::new(raw)
    }
}

impl From<&String> for Token {
    fn from(raw: &String) -> Self {
        Self::new(raw)
    }
}

impl From<String> for Token {
    fn from(raw: String) -> Self {
        Self::new(&raw)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalizes_every_form_the_same() {
        for raw in [
            "secret-token",
            "Bot secret-token",
            "  Bot secret-token\n",
            " secret-token ",
            "Bot  secret-token",
        ] {
            assert_eq!(Token::new(raw).expose(), "secret-token", "{raw:?}");
        }
    }

    #[test]
    fn debug_hides_the_token() {
        let token = Token::new("secret-token");
        assert_eq!(format!("{token:?}"), "Token(<redacted>)");
        assert!(!format!("{:?}", Some(token)).contains("secret"));
    }
}
