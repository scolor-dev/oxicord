//! 分野ごとの登録。分野は `pending/<分野>.txt` と同じ。

mod application;
mod core;
mod guild_admin;
mod guild_event;
mod interaction;
mod message;

use crate::registry::Registry;

pub fn register(r: &mut Registry) {
    core::register(r);
    message::register(r);
    interaction::register(r);
    application::register(r);
    guild_admin::register(r);
    guild_event::register(r);
}
