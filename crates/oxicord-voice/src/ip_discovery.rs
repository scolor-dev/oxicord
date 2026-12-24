//! IP Discovery: asks the voice server for the bot's own IP address and UDP port as seen from
//! outside the NAT.
//!
//! Sending a request over UDP to the voice server IP and port learned from the Voice Gateway's
//! Ready returns a response of the same shape. The discovered address and port are sent to the
//! Voice Gateway with Select Protocol.
//!
//! ```text
//! | type (2) | length = 70 (2) | SSRC (4) | address (64, NUL-terminated) | port (2) |
//! ```
//! All numbers are big-endian.

use std::time::Duration;

use tokio::net::UdpSocket;

use crate::packet::MAX_UDP_PACKET;

/// The length of a request or response.
pub const PACKET_LEN: usize = 74;

/// The length excluding the type and length fields (the value of the length field).
const BODY_LEN: u16 = 70;
const REQUEST: u16 = 0x1;
const RESPONSE: u16 = 0x2;
const ADDRESS_LEN: usize = 64;

/// How long to wait for a response to a single request.
pub const ATTEMPT_TIMEOUT: Duration = Duration::from_secs(1);
/// How many times the request is sent (UDP may be lost, so it is resent).
pub const ATTEMPTS: u32 = 5;

/// The discovered external address and port.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Discovered {
    /// The IP address (put into Select Protocol's `address` as a string, unchanged).
    pub address: String,
    /// The UDP port (put into Select Protocol's `port`).
    pub port: u16,
}

/// IP Discovery failed.
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum IpDiscoveryError {
    /// A UDP socket operation failed.
    #[error("UDP socket error")]
    Io(#[from] std::io::Error),
    /// No response even after resending the set number of times.
    #[error("no IP Discovery response after {0} attempts")]
    Timeout(u32),
    /// The response is malformed.
    #[error("malformed IP Discovery response: {0}")]
    Malformed(&'static str),
}

/// Builds a request.
#[must_use]
pub fn request(ssrc: u32) -> [u8; PACKET_LEN] {
    let mut b = [0u8; PACKET_LEN];
    b[0..2].copy_from_slice(&REQUEST.to_be_bytes());
    b[2..4].copy_from_slice(&BODY_LEN.to_be_bytes());
    b[4..8].copy_from_slice(&ssrc.to_be_bytes());
    b
}

/// Builds a response (for tests and fake servers). Returns `None` if the address is longer than
/// 63 bytes.
#[must_use]
pub fn response(ssrc: u32, address: &str, port: u16) -> Option<[u8; PACKET_LEN]> {
    if address.len() >= ADDRESS_LEN {
        return None;
    }
    let mut b = [0u8; PACKET_LEN];
    b[0..2].copy_from_slice(&RESPONSE.to_be_bytes());
    b[2..4].copy_from_slice(&BODY_LEN.to_be_bytes());
    b[4..8].copy_from_slice(&ssrc.to_be_bytes());
    b[8..8 + address.len()].copy_from_slice(address.as_bytes());
    b[72..74].copy_from_slice(&port.to_be_bytes());
    Some(b)
}

/// Parses a response. Returns an error if it is not addressed to the given SSRC.
pub fn parse_response(packet: &[u8], ssrc: u32) -> Result<Discovered, IpDiscoveryError> {
    let malformed = IpDiscoveryError::Malformed;
    if packet.len() != PACKET_LEN {
        return Err(malformed("wrong length"));
    }
    if u16::from_be_bytes([packet[0], packet[1]]) != RESPONSE {
        return Err(malformed("not a response"));
    }
    if u16::from_be_bytes([packet[2], packet[3]]) != BODY_LEN {
        return Err(malformed("wrong length field"));
    }
    if u32::from_be_bytes([packet[4], packet[5], packet[6], packet[7]]) != ssrc {
        return Err(malformed("ssrc does not match"));
    }
    let address = &packet[8..8 + ADDRESS_LEN];
    let end = address
        .iter()
        .position(|b| *b == 0)
        .ok_or(malformed("address is not nul-terminated"))?;
    let address =
        std::str::from_utf8(&address[..end]).map_err(|_| malformed("address is not utf-8"))?;
    if address.is_empty() {
        return Err(malformed("address is empty"));
    }
    Ok(Discovered {
        address: address.to_owned(),
        port: u16::from_be_bytes([packet[72], packet[73]]),
    })
}

/// Sends a request to the voice server and waits for the response.
///
/// `socket` must already be `connect`ed to the voice server (the OS drops packets from other
/// senders). Without a response, the request is resent every [`ATTEMPT_TIMEOUT`], giving up after
/// [`ATTEMPTS`] tries. Packets that are not responses (such as audio that arrived first) and
/// responses for other SSRCs are skipped.
pub async fn discover(socket: &UdpSocket, ssrc: u32) -> Result<Discovered, IpDiscoveryError> {
    discover_with(socket, ssrc, ATTEMPT_TIMEOUT, ATTEMPTS).await
}

async fn discover_with(
    socket: &UdpSocket,
    ssrc: u32,
    attempt_timeout: Duration,
    attempts: u32,
) -> Result<Discovered, IpDiscoveryError> {
    let req = request(ssrc);
    let mut buf = [0u8; MAX_UDP_PACKET];
    for attempt in 1..=attempts {
        socket.send(&req).await?;
        let deadline = tokio::time::Instant::now() + attempt_timeout;
        loop {
            let Ok(received) = tokio::time::timeout_at(deadline, socket.recv(&mut buf)).await
            else {
                tracing::debug!(attempt, "no IP Discovery response yet");
                break;
            };
            let n = received?;
            match parse_response(&buf[..n], ssrc) {
                Ok(found) => return Ok(found),
                Err(e) => tracing::debug!(
                    error = &e as &dyn std::error::Error,
                    "ignoring a packet during IP Discovery"
                ),
            }
        }
    }
    Err(IpDiscoveryError::Timeout(attempts))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_request() {
        let r = request(0x0102_0304);
        assert_eq!(r.len(), 74);
        assert_eq!(&r[..8], &[0, 1, 0, 70, 1, 2, 3, 4]);
        assert!(r[8..].iter().all(|b| *b == 0));
    }

    #[test]
    fn parses_response() {
        let r = response(42, "203.0.113.5", 50_000).unwrap();
        assert_eq!(&r[..4], &[0, 2, 0, 70]);
        assert_eq!(
            parse_response(&r, 42).unwrap(),
            Discovered {
                address: "203.0.113.5".into(),
                port: 50_000
            }
        );
        // IPv6 is kept as a string too
        let r = response(1, "2001:db8::1", 1).unwrap();
        assert_eq!(parse_response(&r, 1).unwrap().address, "2001:db8::1");
    }

    #[test]
    fn rejects_malformed_responses() {
        let ok = response(42, "1.2.3.4", 1).unwrap();
        let check =
            |p: &[u8], ssrc| matches!(parse_response(p, ssrc), Err(IpDiscoveryError::Malformed(_)));
        assert!(check(&ok, 43), "other ssrc");
        assert!(check(&ok[..73], 42), "short");
        assert!(check(&request(42), 42), "request, not response");
        let mut bad = ok;
        bad[3] = 69;
        assert!(check(&bad, 42), "length field");
        let mut bad = ok;
        bad[8..72].fill(b'1');
        assert!(check(&bad, 42), "no nul");
        let mut bad = ok;
        bad[8..72].fill(0);
        assert!(check(&bad, 42), "empty");
        let mut bad = ok;
        bad[8] = 0xFF;
        assert!(check(&bad, 42), "not utf-8");
        assert!(response(1, &"1".repeat(64), 1).is_none());
        assert!(response(1, &"1".repeat(63), 1).is_some());
    }

    async fn pair() -> (UdpSocket, UdpSocket) {
        let server = UdpSocket::bind("127.0.0.1:0").await.unwrap();
        let client = UdpSocket::bind("127.0.0.1:0").await.unwrap();
        client.connect(server.local_addr().unwrap()).await.unwrap();
        (client, server)
    }

    #[tokio::test]
    async fn discovers_through_a_fake_server() {
        let (client, server) = pair().await;
        let fake = tokio::spawn(async move {
            let mut buf = [0u8; 100];
            let (n, from) = server.recv_from(&mut buf).await.unwrap();
            assert_eq!(n, PACKET_LEN);
            let ssrc = u32::from_be_bytes(buf[4..8].try_into().unwrap());
            // Send unrelated packets first (audio, a response for another SSRC), then answer
            server.send_to(&[0x80, 0x78, 0, 0], from).await.unwrap();
            server
                .send_to(&response(ssrc + 1, "9.9.9.9", 9).unwrap(), from)
                .await
                .unwrap();
            let port = from.port();
            server
                .send_to(&response(ssrc, "127.0.0.1", port).unwrap(), from)
                .await
                .unwrap();
            port
        });
        let found = discover(&client, 77).await.unwrap();
        let port = fake.await.unwrap();
        assert_eq!(found.address, "127.0.0.1");
        assert_eq!(found.port, port);
    }

    #[tokio::test]
    async fn retries_when_a_request_is_lost() {
        let (client, server) = pair().await;
        let fake = tokio::spawn(async move {
            let mut buf = [0u8; 100];
            // Ignore the first one (pretend it was lost)
            server.recv_from(&mut buf).await.unwrap();
            let (_, from) = server.recv_from(&mut buf).await.unwrap();
            server
                .send_to(&response(5, "10.0.0.1", 1234).unwrap(), from)
                .await
                .unwrap();
        });
        let found = discover_with(&client, 5, Duration::from_millis(100), 5)
            .await
            .unwrap();
        fake.await.unwrap();
        assert_eq!(found.port, 1234);
    }

    #[tokio::test]
    async fn gives_up_after_attempts() {
        let (client, server) = pair().await;
        let err = discover_with(&client, 5, Duration::from_millis(20), 3)
            .await
            .unwrap_err();
        assert!(matches!(err, IpDiscoveryError::Timeout(3)), "{err:?}");
        // It sent three times
        let mut buf = [0u8; 100];
        for _ in 0..3 {
            let n = server.recv(&mut buf).await.unwrap();
            assert_eq!(n, PACKET_LEN);
        }
    }
}
