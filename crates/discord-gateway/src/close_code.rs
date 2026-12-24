//! Gateway の close code と、そのときどうするか。
//!
//! <https://discord.com/developers/docs/topics/opcodes-and-status-codes#gateway-gateway-close-event-codes>
//!
//! close code そのもの (値・繋ぎ直してよいか・説明) は discord-model の [`CloseCode`] にある。

use discord_model::CloseCode;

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
    let code = CloseCode::from(code);
    match code {
        // Resume できないので、新しいセッションを始める
        CloseCode::InvalidSeq | CloseCode::SessionTimedOut => CloseAction::Reidentify,
        // 繋ぎ直しても同じ結果になる (トークン不正・シャード・バージョン・Intents)
        _ if !code.can_reconnect() => CloseAction::Fatal,
        // ほか (1006 などの通信の切断を含む) は、まず Resume を試す
        _ => CloseAction::Resume,
    }
}

/// close code の説明 (エラーメッセージ用)。
pub(crate) fn describe(code: u16) -> &'static str {
    CloseCode::from(code).description()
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
