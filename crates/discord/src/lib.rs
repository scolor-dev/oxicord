//! app が Discord bot を扱うための窓口。
//!
//! app は Discord に関することをこの crate 越しにだけ扱い、下位の crate
//! (discord-gateway / discord-rest / 後で discord-voice) を直接は触らない。
//!
//! # 責務
//! - bot を起動する: トークンと intents を受け取り、下位 crate を組み立てて繋ぐ。
//! - app に見せる口を用意する: イベントの受信、REST の操作、(後で) VC への参加。
//! - 複数の下位 crate をまたがないとできない段取りをまとめる。
//!   例: VC 参加 = Gateway に Voice State Update を送る →
//!   VOICE_STATE_UPDATE と VOICE_SERVER_UPDATE が揃うのを待つ →
//!   discord-voice に渡して接続する。
//!
//! # 責務でないもの
//! - プロトコルそのもの。接続・heartbeat・レート制限・暗号化などは下位 crate の役目。
//! - bot として何をするかの判断。どのコマンドを plugins に回すか、AI に何を渡すか、
//!   誰の発言に反応するかなどは app の役目。
//! - 状態やキャッシュの保持。必要なものは app が持つ。
//! - 下位 crate の型の言い換え。discord-model の型はそのまま見せる。
//!
//! # ここに何かを足すときの基準
//! 次のどちらかに当てはまるものだけを足す。
//! 1. app が bot を扱うために必要で、下位 crate を app から隠すためのもの。
//! 2. 複数の下位 crate をまたぐ段取り。
//!
//! どちらでもないものは、下位 crate か app に置く。
