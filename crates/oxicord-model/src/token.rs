//! Bot tokens, `OAuth2` access tokens, and voice server tokens and session IDs (normalization and redaction).

use std::fmt;

use serde::{Deserialize, Deserializer, Serialize, Serializer};

/// A bot token.
///
/// Stored with surrounding whitespace and a leading `Bot ` removed (either form yields the same value).
/// To keep it out of logs and errors, Debug is redacted and Display is not implemented.
/// Use [`Token::expose`] only when the contents are needed (the authorization header or Identify).
///
/// In JSON, a string (sent in the Gateway's Identify / Resume). When read, it is normalized the same
/// way as [`Token::new`].
#[derive(Clone, PartialEq, Eq)]
pub struct Token(String);

impl Token {
    /// Creates a token, removing surrounding whitespace and a leading `Bot `.
    #[must_use]
    pub fn new(raw: &str) -> Self {
        let raw = raw.trim();
        Self(raw.strip_prefix("Bot ").unwrap_or(raw).trim().to_owned())
    }

    /// The token itself. Use only when sending; never log it.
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

/// An `OAuth2` access token (sent as `Authorization: Bearer`).
///
/// Stored with surrounding whitespace and a leading `Bearer ` removed. Debug is redacted and Display
/// is not implemented. In JSON, a string (such as `access_token` in a token response). When read,
/// it is normalized the same way as [`BearerToken::new`].
#[derive(Clone, PartialEq, Eq, Hash)]
pub struct BearerToken(String);

impl BearerToken {
    /// Creates a token, removing surrounding whitespace and a leading `Bearer `.
    #[must_use]
    pub fn new(raw: &str) -> Self {
        let raw = raw.trim();
        Self(raw.strip_prefix("Bearer ").unwrap_or(raw).trim().to_owned())
    }

    /// The token itself. Use only when sending; never log it.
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

secret_string! {
    /// A token for connecting to a voice server (`token` of `VOICE_SERVER_UPDATE`).
    ///
    /// Distinct from the bot token ([`Token`]); kept as is without modification. Debug is redacted.
    pub struct VoiceToken;
}

secret_string! {
    /// A Voice Gateway session ID (`session_id` of the bot's own `VOICE_STATE_UPDATE`).
    ///
    /// Used together with the voice server token to connect to voice, so Debug is redacted.
    /// The value is not modified.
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
