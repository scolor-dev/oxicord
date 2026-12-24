//! 組みこみのサーバーの設定。

use std::time::Duration;

use crate::verify::Verifier;

/// app が interaction に答えないまま時間が来たときに、サーバーが代わりに返すもの。
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
#[non_exhaustive]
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

/// interaction の受け口の既定のパス。
const DEFAULT_INTERACTIONS_PATH: &str = "/interactions";
/// Webhook Events の受け口の既定のパス。
const DEFAULT_EVENTS_PATH: &str = "/events";
/// 本文の大きさの既定の上限 (1 MiB)。
const DEFAULT_BODY_LIMIT: usize = 1024 * 1024;
/// app の答えを待つ既定の時間。Discord が見切る 3 秒より、通信の時間のぶん短くする。
const DEFAULT_RESPONSE_TIMEOUT: Duration = Duration::from_millis(2500);
/// リクエストの見出し (ヘッダ) を読み終えるまでの既定の時間。
const DEFAULT_HEADER_READ_TIMEOUT: Duration = Duration::from_secs(10);
/// 本文を読み終えるまでの既定の時間。
const DEFAULT_BODY_READ_TIMEOUT: Duration = Duration::from_secs(10);
/// 止めるとき、処理中のリクエストが終わるのを待つ既定の時間。
const DEFAULT_SHUTDOWN_TIMEOUT: Duration = Duration::from_secs(5);

/// 組みこみのサーバーの設定。
#[derive(Debug, Clone)]
pub struct WebhookServerConfig {
    pub(crate) verifier: Verifier,
    pub(crate) interactions_path: Option<String>,
    pub(crate) events_path: Option<String>,
    pub(crate) body_limit: usize,
    pub(crate) response_timeout: Duration,
    pub(crate) on_timeout: TimeoutAction,
    pub(crate) header_read_timeout: Duration,
    pub(crate) body_read_timeout: Duration,
    pub(crate) shutdown_timeout: Duration,
}

impl WebhookServerConfig {
    /// 既定の設定: 受け口は `/interactions` と `/events`、本文は 1 MiB まで、
    /// app の答えを 2.5 秒待ち、来なければ 500 を返す。
    #[must_use]
    pub fn new(verifier: Verifier) -> Self {
        Self {
            verifier,
            interactions_path: Some(DEFAULT_INTERACTIONS_PATH.into()),
            events_path: Some(DEFAULT_EVENTS_PATH.into()),
            body_limit: DEFAULT_BODY_LIMIT,
            response_timeout: DEFAULT_RESPONSE_TIMEOUT,
            on_timeout: TimeoutAction::Fail,
            header_read_timeout: DEFAULT_HEADER_READ_TIMEOUT,
            body_read_timeout: DEFAULT_BODY_READ_TIMEOUT,
            shutdown_timeout: DEFAULT_SHUTDOWN_TIMEOUT,
        }
    }

    /// interaction の受け口のパス (`/` で始める。既定は `/interactions`)。
    /// `None` なら受け付けない (404)。
    #[must_use]
    pub fn interactions_path(mut self, path: Option<&str>) -> Self {
        self.interactions_path = path.map(normalize);
        self
    }

    /// Webhook Events の受け口のパス (`/` で始める。既定は `/events`)。
    /// `None` なら受け付けない (404)。
    #[must_use]
    pub fn events_path(mut self, path: Option<&str>) -> Self {
        self.events_path = path.map(normalize);
        self
    }

    /// 本文の大きさの上限 (バイト。既定は 1 MiB)。超えたら 413。
    #[must_use]
    pub fn body_limit(mut self, limit: usize) -> Self {
        self.body_limit = limit;
        self
    }

    /// interaction が届いてから、app の答えを待つ時間 (既定は 2.5 秒)。
    ///
    /// Discord は 3 秒で見切るので、それより短くする (届くまでと返すまでの通信の時間を残す)。
    #[must_use]
    pub fn response_timeout(mut self, timeout: Duration) -> Self {
        self.response_timeout = timeout;
        self
    }

    /// app が答えないまま [`response_timeout`](Self::response_timeout) が来たときに返すもの
    /// (既定は [`TimeoutAction::Fail`])。
    #[must_use]
    pub fn on_timeout(mut self, action: TimeoutAction) -> Self {
        self.on_timeout = action;
        self
    }

    /// リクエストの見出し (ヘッダ) を読み終えるまでの時間 (既定は 10 秒)。超えたら接続を切る。
    #[must_use]
    pub fn header_read_timeout(mut self, timeout: Duration) -> Self {
        self.header_read_timeout = timeout;
        self
    }

    /// 本文を読み終えるまでの時間 (既定は 10 秒)。超えたら 408。
    #[must_use]
    pub fn body_read_timeout(mut self, timeout: Duration) -> Self {
        self.body_read_timeout = timeout;
        self
    }

    /// 止めるとき、処理中のリクエストが終わるのを待つ時間 (既定は 5 秒)。
    #[must_use]
    pub fn shutdown_timeout(mut self, timeout: Duration) -> Self {
        self.shutdown_timeout = timeout;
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
