//! Discord のメイン Gateway (WebSocket)。
//!
//! # 責務
//! - 接続・Identify・heartbeat・Resume・再接続。close code ごとの判断も含む。
//! - 受け取った Dispatch を型付きのイベントにして流す。
//! - Gateway に送るコマンド (Voice State Update, Presence Update など) を受け付ける。
//!
//! 外からは「コマンドを送るハンドル」と「イベントを受け取る口」だけが見える。
//! 再接続は中で済ませ、外には接続状態の変化だけをイベントとして知らせる。
//!
//! # 責務でないもの
//! - HTTP (discord-rest の役目)。接続先の URL は `GET /gateway/bot` で取ったものを
//!   渡してもらう。
//! - VC の接続 (discord-voice の役目)。VC 参加に必要なイベントを流すところまで。
//! - イベントを受けて何をするかの判断 (app の役目)。
//! - キャッシュ。
//! - シャーディング (1 つの接続だけを扱う)。
