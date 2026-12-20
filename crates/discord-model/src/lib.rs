//! Discord API の型。
//!
//! # 責務
//! - Gateway と REST で共通に使う型 (Snowflake, User, Guild, Channel, Message,
//!   Interaction, `ApplicationCommand`, `VoiceState`, プレゼンスなど) と、その (デ)シリアライズ。
//! - 両方で同じ扱いが要る値 (bot のトークンの整え方と伏せ字)。
//!
//! # 責務でないもの
//! - 通信。この crate は I/O を一切しない。
//! - 状態の保持やキャッシュ。
//! - Gateway のペイロード (op コードなど) のような、特定の通信路だけで使う型。
//!   それは discord-gateway / discord-rest がそれぞれ持つ。
//!
//! # 省かれうる項目の書き方
//! - `Option` には `#[serde(default)]` を付けない。serde は項目がないときも
//!   null のときも None にする。
//! - bool や数値で Discord が項目ごと省くことがあるものには `#[serde(default)]` を
//!   付ける (false / 0 になる)。付けないと、省かれたときにデコードが失敗する。

#[macro_use]
mod macros;

mod gateway;
mod id;
mod presence;
mod ready;
mod token;
mod user;

pub use gateway::{GatewayBot, SessionStartLimit};
pub use id::{ApplicationId, ChannelId, GuildId, Id, MessageId, UserId, marker};
pub use macros::Known;
pub use presence::{Activity, ActivityKind, Status};
pub use ready::{PartialApplication, Ready, UnavailableGuild};
pub use token::Token;
pub use user::User;
