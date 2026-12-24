//! 手元に立てる偽の HTTP サーバー。
//!
//! `src/tests` (crate の中のテスト) と `tests/common` (外から確かめるテスト) の両方が使う
//! (`tests/common` は `#[path]` でこのファイルを読みこむ)。そのため crate の中のものは使わない。

use std::time::Duration;

use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};
use tokio::task::JoinHandle;
use tokio::time::timeout;

/// 待つ時間の上限。
pub const WAIT: Duration = Duration::from_secs(5);

/// 届いたリクエスト (先頭行とヘッダを小文字にしたもの、本文)。
pub type Received = (String, Vec<u8>);

/// 偽サーバーが返す 1 件の応答。
pub struct Reply {
    status: &'static str,
    headers: Vec<(&'static str, String)>,
    body: String,
}

pub fn reply(status: &'static str, body: impl Into<String>) -> Reply {
    Reply {
        status,
        headers: Vec::new(),
        body: body.into(),
    }
}

impl Reply {
    #[must_use]
    pub fn header(mut self, name: &'static str, value: impl Into<String>) -> Self {
        self.headers.push((name, value.into()));
        self
    }
}

/// 決めた応答を順に 1 件ずつ返す偽サーバー。返し終わったら閉じる (以降の接続は拒否される)。
pub struct Server {
    pub base: String,
    task: JoinHandle<Vec<Received>>,
}

impl Server {
    pub async fn start(replies: Vec<Reply>) -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        Self::on(listener, replies)
    }

    #[must_use]
    pub fn on(listener: TcpListener, replies: Vec<Reply>) -> Self {
        let base = format!("http://{}", listener.local_addr().unwrap());
        let task = tokio::spawn(async move {
            let mut requests = Vec::new();
            for reply in replies {
                let (mut tcp, _) = listener.accept().await.unwrap();
                requests.push(read_request(&mut tcp).await);
                write_reply(&mut tcp, reply).await;
            }
            requests
        });
        Self { base, task }
    }

    /// 届いたリクエスト (先頭行とヘッダ。小文字にしたもの) を、届いた順に返す。
    pub async fn requests(self) -> Vec<String> {
        self.requests_with_bodies()
            .await
            .into_iter()
            .map(|(head, _)| head)
            .collect()
    }

    /// 届いたリクエストの、先頭行とヘッダ (小文字にしたもの) と本文。
    pub async fn requests_with_bodies(self) -> Vec<Received> {
        timeout(WAIT, self.task).await.unwrap().unwrap()
    }
}

async fn read_request(tcp: &mut TcpStream) -> Received {
    let mut buf = Vec::new();
    let mut chunk = [0u8; 1024];
    let head_end = loop {
        if let Some(i) = buf.windows(4).position(|w| w == b"\r\n\r\n") {
            break i + 4;
        }
        let n = tcp.read(&mut chunk).await.unwrap();
        assert!(n > 0, "connection closed before the request ended");
        buf.extend_from_slice(&chunk[..n]);
    };
    let head = String::from_utf8_lossy(&buf[..head_end]).to_lowercase();
    let length: usize = head
        .lines()
        .find_map(|l| l.strip_prefix("content-length: "))
        .map_or(0, |v| v.trim().parse().unwrap());
    while buf.len() < head_end + length {
        let n = tcp.read(&mut chunk).await.unwrap();
        assert!(n > 0, "connection closed before the body ended");
        buf.extend_from_slice(&chunk[..n]);
    }
    (head, buf[head_end..head_end + length].to_vec())
}

async fn write_reply(tcp: &mut TcpStream, reply: Reply) {
    let mut response = format!("HTTP/1.1 {}\r\nConnection: close\r\n", reply.status);
    // 204 には Content-Length を付けない
    if !reply.status.starts_with("204") {
        response += &format!("Content-Length: {}\r\n", reply.body.len());
        // 本物の Discord と同じく、指定がなければ JSON として返す
        if !reply
            .headers
            .iter()
            .any(|(name, _)| name.eq_ignore_ascii_case("content-type"))
        {
            response += "Content-Type: application/json\r\n";
        }
    }
    for (name, value) in reply.headers {
        response += &format!("{name}: {value}\r\n");
    }
    response += "\r\n";
    response += &reply.body;
    tcp.write_all(response.as_bytes()).await.unwrap();
    tcp.shutdown().await.ok();
}
