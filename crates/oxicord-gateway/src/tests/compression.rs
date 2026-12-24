//! 通信の圧縮 (transport compression)。

use super::*;
use crate::payload::opcode::{HELLO, RESUME};

/// 圧縮するときの Discord の役。1 つの接続で 1 つの圧縮の状態を使い続ける。
enum Packer {
    #[cfg(feature = "zlib-stream")]
    Zlib(crate::compression::testing::ZlibCompressor),
    #[cfg(feature = "zstd-stream")]
    Zstd(crate::compression::testing::ZstdCompressor),
}

impl Packer {
    /// 新しい接続のための、まっさらな圧縮の状態。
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
    /// 圧縮して 1 つの binary メッセージで送る。
    async fn send_packed(&mut self, packer: &mut Packer, v: Value) {
        let data = packer.pack(&self.encode(&v));
        self.ws.send(WsMessage::binary(data)).await.unwrap();
    }
}

/// 圧縮した接続で、Hello から Dispatch まで受け取り、繋ぎ直すと新しい状態で読む。
/// ETF のときは、Discord の役も ETF で送り、こちらから届くものも ETF で読む。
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
    // こちらから送るものは圧縮しない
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

    // 新しい接続は、新しい圧縮の状態で始まる。読めるなら、展開の状態も作り直している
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

    // 1 つのペイロードを 3 つの binary メッセージに分けて送る。末尾の印が来るまでためる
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

    // 展開できないデータ。状態が壊れるので、接続を捨てて Resume で繋ぎ直す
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
