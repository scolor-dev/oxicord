//! Discord API の型。
//!
//! # 責務
//! - Gateway と REST で共通に使う型 (Snowflake, User, Guild, Channel, Message,
//!   Interaction, ApplicationCommand, VoiceState など) と、その (デ)シリアライズ。
//!
//! # 責務でないもの
//! - 通信。この crate は I/O を一切しない。
//! - 状態の保持やキャッシュ。
//! - Gateway のペイロード (op コードなど) のような、特定の通信路だけで使う型。
//!   それは discord-gateway / discord-rest がそれぞれ持つ。

mod gateway;
mod id;
mod ready;
mod user;

pub use gateway::{GatewayBot, SessionStartLimit};
pub use id::Id;
pub use ready::{PartialApplication, Ready, UnavailableGuild};
pub use user::User;
