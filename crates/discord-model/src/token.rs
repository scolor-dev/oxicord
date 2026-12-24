//! bot のトークン・`OAuth2` のアクセストークン・ボイスサーバーのトークンとセッションの ID (整え方と伏せ字)。

use std::fmt;

use serde::{Deserialize, Deserializer, Serialize, Serializer};

/// bot のトークン。
///
/// 前後の空白と先頭の `Bot ` を取り除いた形で持つ (どちらの形で渡されても同じになる)。
/// ログやエラーに出さないよう、Debug は伏せ字にし、Display は実装しない。
/// 中身が要るとき (認証ヘッダや Identify) だけ [`Token::expose`] で取り出す。
///
/// JSON では文字列 (Gateway の Identify / Resume で送るため)。読むときも [`Token::new`] と
/// 同じく整える。
#[derive(Clone, PartialEq, Eq)]
pub struct Token(String);

impl Token {
    /// 前後の空白と先頭の `Bot ` を取り除いて作る。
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

impl Serialize for Token {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(&self.0)
    }
}

impl<'de> Deserialize<'de> for Token {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let raw = <std::borrow::Cow<'de, str>>::deserialize(deserializer)?;
        Ok(Self::new(&raw))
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

/// `OAuth2` のアクセストークン (`Authorization: Bearer` で送るもの)。
///
/// 前後の空白と先頭の `Bearer ` を取り除いた形で持つ。Debug は伏せ字にし、Display は
/// 実装しない。JSON では文字列 (トークンの応答の `access_token` など)。読むときも
/// [`BearerToken::new`] と同じく整える。
#[derive(Clone, PartialEq, Eq, Hash)]
pub struct BearerToken(String);

impl BearerToken {
    /// 前後の空白と先頭の `Bearer ` を取り除いて作る。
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

impl fmt::Debug for BearerToken {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("BearerToken(<redacted>)")
    }
}

impl Serialize for BearerToken {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(&self.0)
    }
}

impl<'de> Deserialize<'de> for BearerToken {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let raw = <std::borrow::Cow<'de, str>>::deserialize(deserializer)?;
        Ok(Self::new(&raw))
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

impl From<&crate::AccessToken> for BearerToken {
    fn from(token: &crate::AccessToken) -> Self {
        token.access_token.clone()
    }
}

secret_string! {
    /// ボイスサーバーに接続するためのトークン (`VOICE_SERVER_UPDATE` の `token`)。
    ///
    /// bot のトークン ([`Token`]) とは別物で、手を加えずにそのまま持つ。Debug は伏せ字にする。
    pub struct VoiceToken;
}

secret_string! {
    /// Voice Gateway のセッションの ID (自分の `VOICE_STATE_UPDATE` の `session_id`)。
    ///
    /// ボイスサーバーのトークンと組みで VC の接続に使うので、Debug は伏せ字にする。
    /// 値には手を加えない。
    pub struct VoiceSessionId;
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
    fn encodes_the_bare_token() {
        let token: Token = serde_json::from_str(r#""Bot secret-token""#).unwrap();
        assert_eq!(token.expose(), "secret-token");
        assert_eq!(serde_json::to_string(&token).unwrap(), r#""secret-token""#);
    }

    #[test]
    fn normalizes_bearer_token_and_hides_it() {
        let token: BearerToken = serde_json::from_str(r#""Bearer secret-token ""#).unwrap();
        assert_eq!(token.expose(), "secret-token");
        assert_eq!(serde_json::to_string(&token).unwrap(), r#""secret-token""#);
        assert_eq!(format!("{token:?}"), "BearerToken(<redacted>)");
    }

    #[test]
    fn keeps_voice_token_as_is_and_hides_it() {
        let token: VoiceToken = serde_json::from_str(r#""Bot abc""#).unwrap();
        assert_eq!(token.expose(), "Bot abc");
        assert_eq!(format!("{token:?}"), "VoiceToken(<redacted>)");
    }

    #[test]
    fn hides_secrets_in_request_bodies() {
        let member: crate::AddGuildMember =
            serde_json::from_str(r#"{"access_token":"secret-access"}"#).unwrap();
        let recipient: crate::AddGroupDmRecipient =
            serde_json::from_str(r#"{"access_token":"secret-access"}"#).unwrap();
        let lobby: crate::CreateOrJoinLobby =
            serde_json::from_str(r#"{"secret":"secret-lobby"}"#).unwrap();
        let shown = format!("{member:?} {recipient:?} {lobby:?}");
        assert!(!shown.contains("secret-"), "{shown}");
        assert_eq!(
            serde_json::to_value(&lobby).unwrap()["secret"],
            "secret-lobby"
        );
    }

    #[test]
    fn keeps_voice_session_id_as_is_and_hides_it() {
        let id: VoiceSessionId = serde_json::from_str(r#""session-1""#).unwrap();
        assert_eq!(id.expose(), "session-1");
        assert_eq!(serde_json::to_string(&id).unwrap(), r#""session-1""#);
        assert_eq!(format!("{id:?}"), "VoiceSessionId(<redacted>)");
    }

    #[test]
    fn hides_the_token_in_debug() {
        let token = Token::new("secret-token");
        assert_eq!(format!("{token:?}"), "Token(<redacted>)");
        assert!(!format!("{:?}", Some(token)).contains("secret"));
    }
}
