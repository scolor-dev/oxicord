//! 組みこみの HTTP サーバー (`server` feature)。
//!
//! hyper (HTTP/1) で受け、同じプロセスの tokio タスクとして動く。外とはチャネルで繋がる。
//!
//! # 接続の閉じ方 (lingering close)
//! 本文を読み終える前に答える (404 / 405 / 413 など) と、読んでいない本文がソケットに残る。
//! そのまま閉じるとカーネルが RST を送り、相手は受け取り済みの応答まで失うことがある。
//! そこで hyper にはソケットを閉じさせず、応答のあとに送る側だけを閉じ (FIN)、残りを
//! 読み捨ててから閉じる。読み捨ては [`LINGER_TIMEOUT`] と [`LINGER_LIMIT`] までにとどめる。

mod config;
mod incoming;
mod service;

#[cfg(test)]
mod tests;

use std::future::{Future, poll_fn};
use std::io;
use std::net::SocketAddr;
use std::pin::Pin;
use std::sync::Arc;
use std::time::Duration;

use hyper::server::conn::http1;
use hyper::service::service_fn;
use hyper_util::rt::{TokioIo, TokioTimer};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream, ToSocketAddrs};
use tokio::sync::{mpsc, watch};
use tokio::task::JoinHandle;

use service::State;

pub use config::{TimeoutAction, WebhookServerConfig};
pub use incoming::{Incoming, Late, PendingInteraction, Responder, WebhookServerEvents};

/// 応答のあと、相手が送ってくる残りを読み捨てる時間の上限。
const LINGER_TIMEOUT: Duration = Duration::from_secs(2);
/// 応答のあと、読み捨てるバイト数の上限。
const LINGER_LIMIT: u64 = 16 * 1024 * 1024;
/// 読み捨てに使うバッファの大きさ。
const LINGER_BUFFER: usize = 8192;
/// 接続を受けるのに失敗したとき、次に受けるまで待つ時間。
const ACCEPT_RETRY_DELAY: Duration = Duration::from_millis(100);

/// 起動したサーバー。
pub struct WebhookServer {
    /// 止める・待ち受けているアドレスを知るためのハンドル。Clone して配れる。
    /// すべてのハンドルが drop されるとサーバーは止まる。
    pub handle: WebhookServerHandle,
    /// 届いたもの。
    pub events: WebhookServerEvents,
    /// サーバーのタスク本体。止まると終わる。
    pub task: JoinHandle<()>,
}

impl WebhookServer {
    /// `addr` で待ち受けを始める。待ち受けられなければエラー。
    pub async fn bind(addr: impl ToSocketAddrs, config: WebhookServerConfig) -> io::Result<Self> {
        let listener = TcpListener::bind(addr).await?;
        Self::serve(listener, config)
    }

    /// 待ち受け済みの `listener` で始める。
    pub fn serve(listener: TcpListener, config: WebhookServerConfig) -> io::Result<Self> {
        let local_addr = listener.local_addr()?;
        let (events_tx, events) = incoming::channel();
        let (shutdown_tx, shutdown_rx) = watch::channel(false);
        let state = Arc::new(State {
            config,
            events: events_tx,
        });
        tracing::info!(%local_addr, "webhook server listening");
        let task = tokio::spawn(run(listener, state, shutdown_rx));
        Ok(Self {
            handle: WebhookServerHandle {
                shutdown: Arc::new(shutdown_tx),
                local_addr,
            },
            events,
            task,
        })
    }
}

/// サーバーのハンドル。
#[derive(Debug, Clone)]
pub struct WebhookServerHandle {
    shutdown: Arc<watch::Sender<bool>>,
    local_addr: SocketAddr,
}

impl WebhookServerHandle {
    /// 止める。新しい接続を受けるのをやめ、処理中のリクエストが終わるのを
    /// [`WebhookServerConfig::shutdown_timeout`] まで待ってから、タスクが終わる。
    pub fn shutdown(&self) {
        self.shutdown.send_replace(true);
    }

    /// 待ち受けているアドレス (ポートに 0 を指定したとき、実際のポートが分かる)。
    #[must_use]
    pub fn local_addr(&self) -> SocketAddr {
        self.local_addr
    }
}

/// 止める合図 (か、すべてのハンドルの drop) を待つ。
async fn stopped(shutdown: &mut watch::Receiver<bool>) {
    // `Err` はハンドルがすべて drop されたとき。それも止める合図とみなす
    let _ = shutdown.wait_for(|stop| *stop).await;
}

async fn run(listener: TcpListener, state: Arc<State>, mut shutdown: watch::Receiver<bool>) {
    // 接続ごとのタスクが写しを持つ。すべて drop されたら、処理中の接続がなくなった
    let (alive, mut all_done) = mpsc::channel::<()>(1);
    loop {
        let accepted = tokio::select! {
            accepted = listener.accept() => accepted,
            () = stopped(&mut shutdown) => break,
        };
        let (stream, peer) = match accepted {
            Ok(accepted) => accepted,
            Err(e) => {
                // ファイル記述子が足りないなど。少し待って受け続ける
                tracing::warn!(
                    error = &e as &dyn std::error::Error,
                    "failed to accept connection"
                );
                tokio::time::sleep(ACCEPT_RETRY_DELAY).await;
                continue;
            }
        };
        let state = state.clone();
        let shutdown = shutdown.clone();
        let alive = alive.clone();
        tokio::spawn(async move {
            serve_connection(stream, peer, state, shutdown).await;
            drop(alive);
        });
    }
    drop(listener);
    drop(alive);
    tracing::info!("webhook server shutting down");
    tokio::select! {
        _ = all_done.recv() => {}
        () = tokio::time::sleep(state.config.shutdown_timeout) => {
            tracing::warn!("timed out waiting for in-flight requests");
        }
    }
}

/// 1 つの接続を扱う。止める合図が来たら、処理中のリクエストに答えてから閉じる。
async fn serve_connection(
    stream: TcpStream,
    peer: SocketAddr,
    state: Arc<State>,
    mut shutdown: watch::Receiver<bool>,
) {
    let header_read_timeout = state.config.header_read_timeout;
    // poll_without_shutdown は Unpin な Future を求めるので、Box に入れる
    let service = service_fn(move |request| {
        let future: Pin<Box<dyn Future<Output = _> + Send>> =
            Box::pin(service::handle(state.clone(), request));
        future
    });
    let mut connection = http1::Builder::new()
        .timer(TokioTimer::new())
        .header_read_timeout(header_read_timeout)
        .serve_connection(TokioIo::new(stream), service);
    let mut stopping = false;
    let result = loop {
        tokio::select! {
            result = poll_fn(|cx| connection.poll_without_shutdown(cx)) => break result,
            () = stopped(&mut shutdown), if !stopping => {
                stopping = true;
                Pin::new(&mut connection).graceful_shutdown();
            }
        }
    };
    if let Err(e) = result {
        tracing::debug!(
            %peer,
            error = &e as &dyn std::error::Error,
            "connection ended with an error"
        );
    }
    let stream = connection.into_parts().io.into_inner();
    linger(stream).await;
}

/// 送る側を閉じ (FIN)、相手が閉じるまで残りを読み捨ててから閉じる。
async fn linger(mut stream: TcpStream) {
    if stream.shutdown().await.is_err() {
        return;
    }
    let drain = async {
        let mut buf = [0u8; LINGER_BUFFER];
        let mut total = 0u64;
        while total < LINGER_LIMIT {
            match stream.read(&mut buf).await {
                Ok(0) | Err(_) => break,
                Ok(n) => total += n as u64,
            }
        }
    };
    let _ = tokio::time::timeout(LINGER_TIMEOUT, drain).await;
}
