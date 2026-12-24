//! 権限。

use serde::{Deserialize, Serialize};

flags! {
    /// 権限のビット。JSON では数値を表す文字列。
    ///
    /// ビットは公式ドキュメント (developers/topics/permissions.mdx の Bitwise Permission Flags) から。
    pub struct Permissions: u64 as string {
        /// 招待を作る。
        const CREATE_INSTANT_INVITE = 1 << 0;
        /// メンバーをキックする。
        const KICK_MEMBERS = 1 << 1;
        /// メンバーを BAN する。
        const BAN_MEMBERS = 1 << 2;
        /// 管理者 (すべての権限を持ち、チャンネルの上書きも受けない)。
        const ADMINISTRATOR = 1 << 3;
        /// チャンネルを管理する。
        const MANAGE_CHANNELS = 1 << 4;
        /// サーバーを管理する。
        const MANAGE_GUILD = 1 << 5;
        /// リアクションを新しく付ける。
        const ADD_REACTIONS = 1 << 6;
        /// 監査ログを見る。
        const VIEW_AUDIT_LOG = 1 << 7;
        /// ボイスチャンネルで優先スピーカーになる。
        const PRIORITY_SPEAKER = 1 << 8;
        /// 配信する (Go Live)。
        const STREAM = 1 << 9;
        /// チャンネルを見る (テキストを読む・ボイスに入る)。
        const VIEW_CHANNEL = 1 << 10;
        /// メッセージを送る (フォーラムではスレッドを作る)。
        const SEND_MESSAGES = 1 << 11;
        /// `/tts` のメッセージを送る。
        const SEND_TTS_MESSAGES = 1 << 12;
        /// メッセージを管理する。
        const MANAGE_MESSAGES = 1 << 13;
        /// 送ったリンクを埋め込みにする。
        const EMBED_LINKS = 1 << 14;
        /// ファイルを添付する。
        const ATTACH_FILES = 1 << 15;
        /// メッセージの履歴を読む。
        const READ_MESSAGE_HISTORY = 1 << 16;
        /// `@everyone` / `@here` を使う。
        const MENTION_EVERYONE = 1 << 17;
        /// ほかのサーバーの絵文字を使う。
        const USE_EXTERNAL_EMOJIS = 1 << 18;
        /// サーバーインサイトを見る。
        const VIEW_GUILD_INSIGHTS = 1 << 19;
        /// ボイスチャンネルに接続する。
        const CONNECT = 1 << 20;
        /// ボイスチャンネルで話す。
        const SPEAK = 1 << 21;
        /// メンバーをミュートする。
        const MUTE_MEMBERS = 1 << 22;
        /// メンバーをスピーカーミュートする。
        const DEAFEN_MEMBERS = 1 << 23;
        /// メンバーをほかのボイスチャンネルへ移す。
        const MOVE_MEMBERS = 1 << 24;
        /// 音声検出 (VAD) を使う。
        const USE_VAD = 1 << 25;
        /// 自分のニックネームを変える。
        const CHANGE_NICKNAME = 1 << 26;
        /// ほかの人のニックネームを変える。
        const MANAGE_NICKNAMES = 1 << 27;
        /// ロールを管理する。
        const MANAGE_ROLES = 1 << 28;
        /// Webhook を管理する。
        const MANAGE_WEBHOOKS = 1 << 29;
        /// 絵文字・スタンプ・サウンドボードを管理する。
        const MANAGE_GUILD_EXPRESSIONS = 1 << 30;
        /// アプリケーションコマンドを使う。
        const USE_APPLICATION_COMMANDS = 1 << 31;
        /// ステージで発言をリクエストする。
        const REQUEST_TO_SPEAK = 1 << 32;
        /// イベントを管理する (ほかの人が作ったものも)。
        const MANAGE_EVENTS = 1 << 33;
        /// スレッドを管理する。
        const MANAGE_THREADS = 1 << 34;
        /// 公開スレッド・アナウンススレッドを作る。
        const CREATE_PUBLIC_THREADS = 1 << 35;
        /// プライベートスレッドを作る。
        const CREATE_PRIVATE_THREADS = 1 << 36;
        /// ほかのサーバーのスタンプを使う。
        const USE_EXTERNAL_STICKERS = 1 << 37;
        /// スレッドでメッセージを送る。
        const SEND_MESSAGES_IN_THREADS = 1 << 38;
        /// アクティビティを使う。
        const USE_EMBEDDED_ACTIVITIES = 1 << 39;
        /// メンバーをタイムアウトする。
        const MODERATE_MEMBERS = 1 << 40;
        /// 収益化の分析を見る。
        const VIEW_CREATOR_MONETIZATION_ANALYTICS = 1 << 41;
        /// サウンドボードを使う。
        const USE_SOUNDBOARD = 1 << 42;
        /// 絵文字・スタンプ・サウンドボードを作る (自分が作ったものは編集・削除もできる)。
        const CREATE_GUILD_EXPRESSIONS = 1 << 43;
        /// イベントを作る (自分が作ったものは編集・削除もできる)。
        const CREATE_EVENTS = 1 << 44;
        /// ほかのサーバーのサウンドボードの音を使う。
        const USE_EXTERNAL_SOUNDS = 1 << 45;
        /// ボイスメッセージを送る。
        const SEND_VOICE_MESSAGES = 1 << 46;
        /// ボイスチャンネルのステータスを設定する。
        const SET_VOICE_CHANNEL_STATUS = 1 << 48;
        /// 投票を送る。
        const SEND_POLLS = 1 << 49;
        /// ユーザーがインストールしたアプリが公開の応答を送る。
        const USE_EXTERNAL_APPS = 1 << 50;
        /// メッセージをピン留めする。
        const PIN_MESSAGES = 1 << 51;
        /// 低速モードを無視する。
        const BYPASS_SLOWMODE = 1 << 52;
    }
}

/// 権限を計算した結果 (`GET /channels/{id}/permissions/...` と
/// `GET /guilds/{id}/permissions/...` の応答)。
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
        // 公式ドキュメントのロールの例 ("66321471")
        let p: Permissions = serde_json::from_str(r#""66321471""#).unwrap();
        assert!(p.contains(Permissions::CREATE_INSTANT_INVITE | Permissions::SEND_MESSAGES));
        assert!(p.contains(Permissions::ADMINISTRATOR));
        assert!(!p.contains(Permissions::MANAGE_ROLES));
        assert!(p.is_known());
        assert_eq!(serde_json::to_string(&p).unwrap(), r#""66321471""#);
    }
}
