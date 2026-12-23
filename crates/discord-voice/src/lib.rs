//! Discord の VC (音声) の接続。
//!
//! # 責務
//! - 音声サーバーとの UDP の通信: IP Discovery、RTP のパケットの組み立てと読み取り、
//!   通信の暗号化 (transport encryption: `aead_aes256_gcm_rtpsize` と
//!   `aead_xchacha20_poly1305_rtpsize`)。
//! - 送信のペース (20 ms ごとに 1 フレーム) と、止める前の無音のフレーム。
//! - 受け取った音声のパケットの読み取り。重複・古いパケットは捨てる。
//!
//! Voice Gateway (WebSocket) の接続と E2EE (DAVE) は、このあと足す。
//!
//! # 責務でないもの
//! - Opus と PCM の変換 (audio crate の役目)。ここでは Opus のフレームをそのまま扱う。
//! - メインの Gateway (discord-gateway の役目)。
//! - 映像の送受信 (映像の RTP は読み飛ばす)。
//! - 受け取った音声を並べ替えて待つこと (ジッターバッファ)。必要なら使う側で持つ。
//!
//! # 決まりごと
//! - 送るパケットの sequence と timestamp は、でたらめな値から始める (RTP の決まり)。
//!   nonce は 0 から 1 ずつ増やす。
//! - 鍵はログにも Debug にも出さない。

pub mod crypto;
pub mod ip_discovery;
pub mod pacing;
pub mod packet;
pub mod rtp;

pub use crypto::{Cipher, CryptoError, EncryptionMode, SUPPORTED_MODES, SecretKey, choose_mode};
pub use ip_discovery::{Discovered, IpDiscoveryError, discover};
pub use pacing::{
    FRAME_DURATION, Pacer, SAMPLES_PER_FRAME, SILENCE_FRAME, SILENCE_FRAMES_BEFORE_STOP,
};
pub use packet::{AudioPacket, Incoming, Outgoing, PacketError, SequenceFilter, open};
