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
//!   省かれたら true とみなすもの (絵文字の `available` など) は
//!   `#[serde(default = "crate::default_true")]` にする。
//! - 配列で Discord が省くことがあるものは `#[serde(default)]` で空にする。
//! - 送るときにも使う型 (リクエストの本文) は、`Option` に
//!   `skip_serializing_if = "Option::is_none"` を付けて、入れなかった項目を送らない。
//!   「触らない (送らない)」と「消す (null)」を区別する項目は [`Nullable`] にする。

#[macro_use]
mod macros;

mod gateway;
mod id;
mod nullable;
mod presence;
mod ready;
mod timestamp;
mod token;
mod user;

pub use gateway::{GatewayBot, SessionStartLimit};
pub use id::*;
pub use macros::Known;
pub use nullable::Nullable;
pub use presence::{Activity, ActivityKind, Status};
pub use ready::{PartialApplication, Ready, UnavailableGuild};
pub use timestamp::Timestamp;
pub use token::Token;
pub use user::User;
