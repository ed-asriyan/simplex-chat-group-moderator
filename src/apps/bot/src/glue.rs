//! The glue: each component's outbound port, made of the inbound ports of the
//! components that provide it, and the drivers: SimpleX's events on to
//! `bot_dm` and `moderator`, and the clock's ticks. A method is one call of one
//! provider's function, its arguments and result passed through converters; a
//! converter only moves fields and variants to the same-named ones of the
//! other component's type; a driver is a loop over one call, each item passed
//! on by one call, or one call at a tick of the schedule, its error logged. It
//! names the components' ports and nothing else of them. The architecture
//! check (`src/architecture-test/`) keeps it so: nothing here decides anything.

mod bot_dm;
mod clock;
mod convert;
mod events;
mod late;
mod moderator;

pub use bot_dm::BotDmOut;
pub use clock::{PurgeClock, RestoreClock};
pub use events::{DirectEvents, GroupEvents};
pub use late::Late;
pub use moderator::ModeratorOut;
