//! 組みこみのサーバーの設定。

use std::time::Duration;

use crate::verify::Verifier;

/// app が interaction に答えないまま時間が来たときに、サーバーが代わりに返すもの。
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum TimeoutAction {
    /// 500 を返す (既定)。使った人には「アプリが応答しませんでした」と出る。
    ///
    /// 答えなかったことがそのまま見えるので、取りこぼしに気づける。
    #[default]
    Fail,
    /// 代わりに defer する (あとで答えると伝える)。
    ///
    /// コマンドとモーダルには「考え中」(`DEFERRED_CHANNEL_MESSAGE_WITH_SOURCE`)、
    /// 部品には `DEFERRED_UPDATE_MESSAGE`、オートコンプリートには空の候補を返す
    /// (オートコンプリートは defer できない)。そのほかの種類には 500 を返す。
    ///
    /// app はあとから REST (discord-rest) の followup か元の応答の編集で答える
    /// (15 分以内)。答えないと、使った人には「考え中」が出たままになる。
    Defer,
}

/// 組みこみのサーバーの設定。
#[derive(Debug, Clone)]
pub struct ServerConfig {
    pub(crate) verifier: Verifier,
    pub(crate) interactions_path: Option<String>,
    pub(crate) events_path: Option<String>,
    /// 本文の大きさの上限 (バイト)。超えたら 413。
    pub body_limit: usize,
    /// interaction が届いてから、app の答えを待つ時間。Discord は 3 秒で見切るので、
    /// それより短くする (届くまでと返すまでの通信の時間を残す)。
    pub response_timeout: Duration,
    /// app が答えないまま `response_timeout` が来たときに返すもの。
    pub on_timeout: TimeoutAction,
    /// リクエストの見出し (ヘッダ) を読み終えるまでの時間。超えたら接続を切る。
    pub header_read_timeout: Duration,
    /// 本文を読み終えるまでの時間。超えたら 408。
    pub body_read_timeout: Duration,
    /// 止めるとき、処理中のリクエストが終わるのを待つ時間。
    pub shutdown_timeout: Duration,
}

impl ServerConfig {
    /// 既定の設定: 受け口は `/interactions` と `/events`、本文は 1 MiB まで、
    /// app の答えを 2.5 秒待ち、来なければ 500 を返す。
    #[must_use]
    pub fn new(verifier: Verifier) -> Self {
        Self {
            verifier,
            interactions_path: Some("/interactions".into()),
            events_path: Some("/events".into()),
            body_limit: 1024 * 1024,
            response_timeout: Duration::from_millis(2500),
            on_timeout: TimeoutAction::Fail,
            header_read_timeout: Duration::from_secs(10),
            body_read_timeout: Duration::from_secs(10),
            shutdown_timeout: Duration::from_secs(5),
        }
    }

    /// interaction の受け口のパス (`/` で始める)。None なら受け付けない (404)。
    #[must_use]
    pub fn interactions_path(mut self, path: Option<&str>) -> Self {
        self.interactions_path = path.map(normalize);
        self
    }

    /// Webhook Events の受け口のパス (`/` で始める)。None なら受け付けない (404)。
    #[must_use]
    pub fn events_path(mut self, path: Option<&str>) -> Self {
        self.events_path = path.map(normalize);
        self
    }

    /// app が答えないまま時間が来たときに返すもの。
    #[must_use]
    pub fn on_timeout(mut self, action: TimeoutAction) -> Self {
        self.on_timeout = action;
        self
    }
}

/// 先頭に `/` を付ける。
fn normalize(path: &str) -> String {
    if path.starts_with('/') {
        path.to_owned()
    } else {
        format!("/{path}")
    }
}
