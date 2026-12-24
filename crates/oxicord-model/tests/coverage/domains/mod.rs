//! 分野ごとの対応表。分野の分け方は pending/*.txt (公式ドキュメントのものは
//! pending/docs/*.txt) と同じ。

mod application;
mod core;
mod gateway;
mod guild_admin;
mod interaction;
mod message;
mod oauth2;
mod resources;
mod voice;
mod webhook;

use crate::docs_registry::DocsRegistry;
use crate::registry::Registry;

pub fn register(r: &mut Registry) {
    core::register(r);
    message::register(r);
    interaction::register(r);
    application::register(r);
    guild_admin::register(r);
}

/// 公式ドキュメント (spec/discord-docs) の表・イベント・例の対応表。
pub fn register_docs(r: &mut DocsRegistry) {
    gateway::register(r);
    voice::register(r);
    webhook::register(r);
    oauth2::register(r);
    resources::register(r);
}
