//! Gateway close codes and what to do on each.
//!
//! <https://discord.com/developers/docs/topics/opcodes-and-status-codes#gateway-gateway-close-event-codes>
//!
//! The close codes themselves (values, whether reconnecting is allowed, descriptions) are in oxicord-model's [`CloseCode`].

use oxicord_model::CloseCode;

/// What to do when disconnected.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum CloseAction {
    /// Reconnect and Resume.
    Resume,
    /// Discard the session and start over from Identify.
    Reidentify,
    /// Unrecoverable. End the task.
    Fatal,
}

pub(crate) fn classify(code: u16) -> CloseAction {
    let code = CloseCode::from(code);
    match code {
        // Resume is not possible, so start a new session
        CloseCode::InvalidSeq | CloseCode::SessionTimedOut => CloseAction::Reidentify,
        // Reconnecting would give the same result (invalid token, shard, version, Intents)
        _ if !code.can_reconnect() => CloseAction::Fatal,
        // Everything else (including transport disconnects such as 1006) tries Resume first
        _ => CloseAction::Resume,
    }
}

/// Describes a close code (for error messages).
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
