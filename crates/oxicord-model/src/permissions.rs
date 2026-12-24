//! Permissions.

use serde::{Deserialize, Serialize};

flags! {
    /// Permission bits. In JSON, a string representing a number.
    ///
    /// Bits from the official docs (Bitwise Permission Flags in developers/topics/permissions.mdx).
    pub struct Permissions: u64 as string {
        /// Create invites.
        const CREATE_INSTANT_INVITE = 1 << 0;
        /// Kick members.
        const KICK_MEMBERS = 1 << 1;
        /// Ban members.
        const BAN_MEMBERS = 1 << 2;
        /// Administrator (has every permission and bypasses channel overwrites).
        const ADMINISTRATOR = 1 << 3;
        /// Manage channels.
        const MANAGE_CHANNELS = 1 << 4;
        /// Manage the server.
        const MANAGE_GUILD = 1 << 5;
        /// Add new reactions.
        const ADD_REACTIONS = 1 << 6;
        /// View the audit log.
        const VIEW_AUDIT_LOG = 1 << 7;
        /// Be a priority speaker in voice channels.
        const PRIORITY_SPEAKER = 1 << 8;
        /// Stream (Go Live).
        const STREAM = 1 << 9;
        /// View channels (read text, join voice).
        const VIEW_CHANNEL = 1 << 10;
        /// Send messages (create threads in forums).
        const SEND_MESSAGES = 1 << 11;
        /// Send `/tts` messages.
        const SEND_TTS_MESSAGES = 1 << 12;
        /// Manage messages.
        const MANAGE_MESSAGES = 1 << 13;
        /// Show sent links as embeds.
        const EMBED_LINKS = 1 << 14;
        /// Attach files.
        const ATTACH_FILES = 1 << 15;
        /// Read message history.
        const READ_MESSAGE_HISTORY = 1 << 16;
        /// Use `@everyone` / `@here`.
        const MENTION_EVERYONE = 1 << 17;
        /// Use emojis from other servers.
        const USE_EXTERNAL_EMOJIS = 1 << 18;
        /// View server insights.
        const VIEW_GUILD_INSIGHTS = 1 << 19;
        /// Connect to voice channels.
        const CONNECT = 1 << 20;
        /// Speak in voice channels.
        const SPEAK = 1 << 21;
        /// Mute members.
        const MUTE_MEMBERS = 1 << 22;
        /// Deafen members.
        const DEAFEN_MEMBERS = 1 << 23;
        /// Move members to other voice channels.
        const MOVE_MEMBERS = 1 << 24;
        /// Use voice activity detection (VAD).
        const USE_VAD = 1 << 25;
        /// Change one's own nickname.
        const CHANGE_NICKNAME = 1 << 26;
        /// Change other members' nicknames.
        const MANAGE_NICKNAMES = 1 << 27;
        /// Manage roles.
        const MANAGE_ROLES = 1 << 28;
        /// Manage webhooks.
        const MANAGE_WEBHOOKS = 1 << 29;
        /// Manage emojis, stickers, and soundboard sounds.
        const MANAGE_GUILD_EXPRESSIONS = 1 << 30;
        /// Use application commands.
        const USE_APPLICATION_COMMANDS = 1 << 31;
        /// Request to speak on stages.
        const REQUEST_TO_SPEAK = 1 << 32;
        /// Manage events (including those created by others).
        const MANAGE_EVENTS = 1 << 33;
        /// Manage threads.
        const MANAGE_THREADS = 1 << 34;
        /// Create public threads and announcement threads.
        const CREATE_PUBLIC_THREADS = 1 << 35;
        /// Create private threads.
        const CREATE_PRIVATE_THREADS = 1 << 36;
        /// Use stickers from other servers.
        const USE_EXTERNAL_STICKERS = 1 << 37;
        /// Send messages in threads.
        const SEND_MESSAGES_IN_THREADS = 1 << 38;
        /// Use activities.
        const USE_EMBEDDED_ACTIVITIES = 1 << 39;
        /// Time out members.
        const MODERATE_MEMBERS = 1 << 40;
        /// View monetization analytics.
        const VIEW_CREATOR_MONETIZATION_ANALYTICS = 1 << 41;
        /// Use the soundboard.
        const USE_SOUNDBOARD = 1 << 42;
        /// Create emojis, stickers, and soundboard sounds (and edit or delete one's own).
        const CREATE_GUILD_EXPRESSIONS = 1 << 43;
        /// Create events (and edit or delete one's own).
        const CREATE_EVENTS = 1 << 44;
        /// Use soundboard sounds from other servers.
        const USE_EXTERNAL_SOUNDS = 1 << 45;
        /// Send voice messages.
        const SEND_VOICE_MESSAGES = 1 << 46;
        /// Set the voice channel status.
        const SET_VOICE_CHANNEL_STATUS = 1 << 48;
        /// Send polls.
        const SEND_POLLS = 1 << 49;
        /// Let user-installed apps send public responses.
        const USE_EXTERNAL_APPS = 1 << 50;
        /// Pin messages.
        const PIN_MESSAGES = 1 << 51;
        /// Bypass slowmode.
        const BYPASS_SLOWMODE = 1 << 52;
    }
}

/// The result of a permission computation (the response of `GET /channels/{id}/permissions/...` and
/// `GET /guilds/{id}/permissions/...`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ComputedPermissions {
    pub permissions: Permissions,
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Known;

    #[test]
    fn decodes_role_permissions() {
        // The role example from the official docs ("66321471")
        let p: Permissions = serde_json::from_str(r#""66321471""#).unwrap();
        assert!(p.contains(Permissions::CREATE_INSTANT_INVITE | Permissions::SEND_MESSAGES));
        assert!(p.contains(Permissions::ADMINISTRATOR));
        assert!(!p.contains(Permissions::MANAGE_ROLES));
        assert!(p.is_known());
        assert_eq!(serde_json::to_string(&p).unwrap(), r#""66321471""#);
    }
}
