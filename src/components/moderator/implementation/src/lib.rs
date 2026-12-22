//! The moderator: the groups the bot is in, their owners and their rules,
//! and what the rules call for when a member posts or joins. Knows nothing of
//! the messenger, the database or the AI providers: they are its `Outbound`.

mod application;
#[cfg(test)]
mod fakes;
mod model;
mod moderator;
mod out;
mod rules;

pub use moderator_ports as ports;

/// The moderator, on what `out` provides.
pub fn new<O: ports::Outbound + 'static>(out: O) -> impl ports::Inbound {
    moderator::Moderator::new(out)
}
