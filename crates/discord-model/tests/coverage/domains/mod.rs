//! 分野ごとの対応表。分野の分け方は pending/*.txt と同じ。

mod application;
mod core;
mod guild_admin;
mod interaction;
mod message;

use crate::registry::Registry;

pub fn register(r: &mut Registry) {
    core::register(r);
    message::register(r);
    interaction::register(r);
    application::register(r);
    guild_admin::register(r);
}
