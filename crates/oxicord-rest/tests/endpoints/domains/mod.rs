//! Registration per area. The areas are the same as `pending/<area>.txt`.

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
