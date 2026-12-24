//! A fake local HTTP server.
//!
//! Used by both `src/tests` (tests inside the crate) and `tests/common` (tests from outside)
//! (`tests/common` loads this file with `#[path]`), so nothing from inside the crate is used.

use std::time::Duration;

use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};
use tokio::task::JoinHandle;
use tokio::time::timeout;

/// The upper limit on waiting.
pub const WAIT: Duration = Duration::from_secs(5);

/// A received request (the request line and headers, lowercased, and the body).
pub type Received = (String, Vec<u8>);

/// One reply returned by the fake server.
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

/// A fake server that returns the given replies one at a time, in order. Closes once done (later connections are refused).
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

    /// Returns the received requests (request line and headers, lowercased), in the order received.
    pub async fn requests(self) -> Vec<String> {
        self.requests_with_bodies()
            .await
            .into_iter()
            .map(|(head, _)| head)
            .collect()
    }

    /// The request line and headers (lowercased) and the body of the received requests.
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
    // No Content-Length for a 204
    if !reply.status.starts_with("204") {
        response += &format!("Content-Length: {}\r\n", reply.body.len());
        // Like real Discord, return JSON unless told otherwise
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
