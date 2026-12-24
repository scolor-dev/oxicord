//! The mappings, per domain. The domains are the same as in pending/*.txt (for the official
//! docs, pending/docs/*.txt).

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

/// The mappings for the tables, events and examples of the official docs (spec/discord-docs).
pub fn register_docs(r: &mut DocsRegistry) {
    gateway::register(r);
    voice::register(r);
    webhook::register(r);
    oauth2::register(r);
    resources::register(r);
}
