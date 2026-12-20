//! Gateway の close code と、そのときどうするか。
//!
//! <https://discord.com/developers/docs/topics/opcodes-and-status-codes#gateway-gateway-close-event-codes>

/// 切断されたときにどうするか。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum CloseAction {
    /// 再接続して Resume する。
    Resume,
    /// セッションを捨てて Identify からやり直す。
    Reidentify,
    /// 回復できない。タスクを終了する。
    Fatal,
}

pub(crate) fn classify(code: u16) -> CloseAction {
    match code {
        // 4007 Invalid seq / 4009 Session timed out
        4007 | 4009 => CloseAction::Reidentify,
        // 4004 Authentication failed / 4010 Invalid shard / 4011 Sharding required /
        // 4012 Invalid API version / 4013 Invalid intent(s) / 4014 Disallowed intent(s)
        4004 | 4010..=4014 => CloseAction::Fatal,
        // 4000 Unknown error / 4001 Unknown opcode / 4002 Decode error /
        // 4003 Not authenticated / 4005 Already authenticated / 4008 Rate limited,
        // 1006 などの通信の切断も、まず Resume を試す
        _ => CloseAction::Resume,
    }
}

/// close code の説明 (エラーメッセージ用)。
pub(crate) fn describe(code: u16) -> &'static str {
    match code {
        4000 => "unknown error",
        4001 => "unknown opcode",
        4002 => "decode error",
        4003 => "not authenticated",
        4004 => "authentication failed (the token is invalid)",
        4005 => "already authenticated",
        4007 => "invalid seq",
        4008 => "rate limited",
        4009 => "session timed out",
        4010 => "invalid shard",
        4011 => "sharding required",
        4012 => "invalid API version",
        4013 => "invalid intents",
        4014 => "disallowed intents (enable the privileged intents in the Developer Portal)",
        _ => "connection closed",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn classifies_codes() {
        assert_eq!(classify(4000), CloseAction::Resume);
        assert_eq!(classify(4008), CloseAction::Resume);
        assert_eq!(classify(4009), CloseAction::Reidentify);
        assert_eq!(classify(4007), CloseAction::Reidentify);
        assert_eq!(classify(4004), CloseAction::Fatal);
        assert_eq!(classify(4014), CloseAction::Fatal);
        assert_eq!(classify(1006), CloseAction::Resume);
    }
}
