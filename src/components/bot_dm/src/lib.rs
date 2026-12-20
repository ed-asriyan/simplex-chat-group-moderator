//! The bot's direct chats: what a person writes to it — commands, the editor
//! link, an invitation to a group — and what it tells an owner about their
//! groups. It writes every text the bot sends in a direct chat, and builds and
//! reads the editor link; the groups and their rules are the moderator's,
//! reached through `Outbound`.

mod application;
mod bot_dm;
mod model;
mod out;

pub use bot_dm_ports as ports;

/// The direct chats, on what `out` provides; the editor links it sends start
/// with `webeditor_base_url`.
pub fn new<O: ports::Outbound + 'static>(
    out: O,
    webeditor_base_url: String,
) -> impl ports::Inbound {
    bot_dm::BotDm::new(out, webeditor_base_url)
}
