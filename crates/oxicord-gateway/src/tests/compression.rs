//! Transport compression.

use super::*;
use crate::payload::opcode::{HELLO, RESUME};

/// Discord's role when compressing. Keeps one compression state for the whole connection.
enum Packer {
    #[cfg(feature = "zlib-stream")]
    Zlib(crate::compression::testing::ZlibCompressor),
    #[cfg(feature = "zstd-stream")]
    Zstd(crate::compression::testing::ZstdCompressor),
}

impl Packer {
    /// A fresh compression state for a new connection.
    fn new(compression: Compression) -> Self {
        match compression {
            #[cfg(feature = "zlib-stream")]
            Compression::ZlibStream => {
                Self::Zlib(crate::compression::testing::ZlibCompressor::new())
            }
            #[cfg(feature = "zstd-stream")]
            Compression::ZstdStream => {
                Self::Zstd(crate::compression::testing::ZstdCompressor::new())
            }
            Compression::None => unreachable!("no compression"),
        }
    }

    fn pack(&mut self, bytes: &[u8]) -> Vec<u8> {
        match self {
            #[cfg(feature = "zlib-stream")]
            Self::Zlib(c) => c.compress(bytes),
            #[cfg(feature = "zstd-stream")]
            Self::Zstd(c) => c.compress(bytes),
        }
    }
}

impl FakeGatewayConn {
    /// Compresses and sends in a single binary message.
    async fn send_packed(&mut self, packer: &mut Packer, v: Value) {
        let data = packer.pack(&self.encode(&v));
        self.ws.send(WsMessage::binary(data)).await.unwrap();
    }
}

/// On a compressed connection, receives everything from Hello to a Dispatch, and after reconnecting reads with a fresh state.
/// With ETF, Discord's role sends ETF too, and what we send is read as ETF.
async fn receives_compressed_payloads(compression: Compression, query: &str, encoding: Encoding) {
    let etf = encoding != Encoding::Json;
    let server = FakeGateway::new().await;
    let Gateway {
        handle,
        mut events,
        task,
    } = Gateway::spawn(server.config().compression(compression).encoding(encoding));
    let (mut conn, path) = server.accept().await;
    conn.etf = etf;
    let encoding_query = if etf { "etf" } else { "json" };
    assert_eq!(
        path,
        format!("/?v=10&encoding={encoding_query}&compress={query}")
    );

    let mut packer = Packer::new(compression);
    conn.send_packed(
        &mut packer,
        json!({"op":HELLO,"d":{"heartbeat_interval":LONG_INTERVAL_MS}}),
    )
    .await;
    // What we send is not compressed
    let identify = conn.recv_op(IDENTIFY).await;
    assert_eq!(identify["d"]["token"], TOKEN);
    assert!(identify["d"].get("compress").is_none());

    conn.send_packed(&mut packer, server.ready(1)).await;
    assert!(matches!(next(&mut events).await, GatewayEvent::Ready(_)));
    for seq in 2..5 {
        conn.send_packed(
            &mut packer,
            json!({"op":DISPATCH,"t":"MESSAGE_CREATE","s":seq,"d":{"content":"やっほ やっほ やっほ"}}),
        )
        .await;
        let GatewayEvent::Dispatch(d) = next(&mut events).await else {
            panic!("expected Dispatch")
        };
        assert_eq!(d.seq, seq);
        assert_eq!(
            d.decode::<Value>().unwrap()["content"],
            "やっほ やっほ やっほ"
        );
    }

    conn.send_packed(&mut packer, json!({"op":RECONNECT,"d":null}))
        .await;
    assert_eq!(conn.expect_close().await, Some(4000));
    next_disconnected(&mut events).await;

    // A new connection starts with a fresh compression state. If it is readable, the decompression state was recreated too
    let (mut conn, path) = server.accept().await;
    conn.etf = etf;
    assert!(
        path.ends_with(&format!("encoding={encoding_query}&compress={query}")),
        "{path}"
    );
    let mut packer = Packer::new(compression);
    conn.send_packed(
        &mut packer,
        json!({"op":HELLO,"d":{"heartbeat_interval":LONG_INTERVAL_MS}}),
    )
    .await;
    let resume = conn.recv_op(RESUME).await;
    assert_eq!(resume["d"]["seq"], 4);
    assert_eq!(resume["d"]["session_id"], "sess");
    assert_eq!(resume["d"]["token"], TOKEN);
    conn.send_packed(
        &mut packer,
        json!({"op":DISPATCH,"t":"RESUMED","s":5,"d":{}}),
    )
    .await;
    assert!(matches!(next(&mut events).await, GatewayEvent::Resumed));

    stop(&handle, task).await;
}

#[cfg(feature = "zlib-stream")]
#[tokio::test]
async fn receives_zlib_stream_payloads() {
    receives_compressed_payloads(Compression::ZlibStream, "zlib-stream", Encoding::Json).await;
}

#[cfg(feature = "zstd-stream")]
#[tokio::test]
async fn receives_zstd_stream_payloads() {
    receives_compressed_payloads(Compression::ZstdStream, "zstd-stream", Encoding::Json).await;
}

#[cfg(all(feature = "etf", feature = "zlib-stream"))]
#[tokio::test]
async fn receives_etf_over_zlib_stream() {
    receives_compressed_payloads(Compression::ZlibStream, "zlib-stream", Encoding::Etf).await;
}

#[cfg(all(feature = "etf", feature = "zstd-stream"))]
#[tokio::test]
async fn receives_etf_over_zstd_stream() {
    receives_compressed_payloads(Compression::ZstdStream, "zstd-stream", Encoding::Etf).await;
}

#[cfg(feature = "zlib-stream")]
#[tokio::test]
async fn zlib_stream_payload_split_across_messages() {
    let server = FakeGateway::new().await;
    let Gateway {
        handle,
        mut events,
        task,
    } = Gateway::spawn(server.config().compression(Compression::ZlibStream));
    let (mut conn, _) = server.accept().await;
    let mut packer = Packer::new(Compression::ZlibStream);
    conn.send_packed(
        &mut packer,
        json!({"op":HELLO,"d":{"heartbeat_interval":LONG_INTERVAL_MS}}),
    )
    .await;
    conn.recv_op(IDENTIFY).await;

    // Sends one payload split into 3 binary messages. Data is buffered until the end marker arrives
    let data = packer.pack(&conn.encode(&server.ready(1)));
    for part in data.chunks(data.len().div_ceil(3)) {
        conn.ws
            .send(WsMessage::binary(part.to_vec()))
            .await
            .unwrap();
    }
    assert!(matches!(next(&mut events).await, GatewayEvent::Ready(_)));

    stop(&handle, task).await;
}

#[cfg(feature = "zlib-stream")]
#[tokio::test]
async fn reconnects_on_corrupt_compressed_data() {
    let server = FakeGateway::new().await;
    let Gateway {
        handle,
        mut events,
        task,
    } = Gateway::spawn(server.config().compression(Compression::ZlibStream));
    let (mut conn, _) = server.accept().await;
    let mut packer = Packer::new(Compression::ZlibStream);
    conn.send_packed(
        &mut packer,
        json!({"op":HELLO,"d":{"heartbeat_interval":LONG_INTERVAL_MS}}),
    )
    .await;
    conn.recv_op(IDENTIFY).await;
    conn.send_packed(&mut packer, server.ready(1)).await;
    assert!(matches!(next(&mut events).await, GatewayEvent::Ready(_)));

    // Data that cannot be decompressed. The state breaks, so the connection is discarded and reconnected with Resume
    conn.ws
        .send(WsMessage::binary(vec![0xFF, 0xFF, 0x00, 0x00, 0xFF, 0xFF]))
        .await
        .unwrap();
    assert_eq!(
        next_disconnected(&mut events).await,
        GatewayDisconnected {
            code: None,
            resume: true
        }
    );

    let (mut conn, _) = server.accept().await;
    let mut packer = Packer::new(Compression::ZlibStream);
    conn.send_packed(
        &mut packer,
        json!({"op":HELLO,"d":{"heartbeat_interval":LONG_INTERVAL_MS}}),
    )
    .await;
    assert_eq!(conn.recv_op(RESUME).await["d"]["seq"], 1);

    stop(&handle, task).await;
}
