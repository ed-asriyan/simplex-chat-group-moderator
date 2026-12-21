//! When the glue's drivers run, and the time the clock is given: no component
//! reads a clock, so the time of a tick is read here. They run one at a time,
//! in one loop, so a message is never checked against a group halfway through
//! being forgotten or a member halfway through being restored.

use std::error::Error;
use std::time::Duration;

use chrono::Utc;
use log::info;
use tokio::time::Instant;

use crate::glue::{DirectEvents, GroupEvents, PurgeClock, RestoreClock};

/// How often SimpleX's events are taken: what a reply waits at most.
const EVENTS_EVERY: Duration = Duration::from_millis(100);

/// How often the bot looks for members whose observer time is up. Restores are
/// coarse by nature — a minute of slack is not worth a tighter loop. [US-F2c]
const RESTORES_EVERY: Duration = Duration::from_secs(60);

/// How often what the members and the groups did, and the messages kept, are
/// dropped once past their time, in the groups that have gone quiet: a group
/// still talking drops its own on every message.
const PURGE_EVERY: Duration = Duration::from_secs(60 * 60);

/// The clocks at start-up and on their schedules after, and in between the
/// direct chats' events, then the groups': each take hands out only the events
/// of its kind at the head of SimpleX's, so they are handled in the order they
/// came, a switch between the kinds waiting for the next tick; until Ctrl-C, or until SimpleX's
/// events fail, which they do once SimpleX is gone: the process then ends, and
/// its supervisor starts it again.
pub async fn run<M, B, D, A>(
    direct: DirectEvents<M, B>,
    groups: GroupEvents<M, D>,
    restores: RestoreClock<D>,
    purge: PurgeClock<A>,
) -> Result<(), Box<dyn Error + Send + Sync>>
where
    M: simplex::ports::Inbound,
    B: bot_dm::ports::Inbound,
    D: moderator::ports::Inbound,
    A: activity::ports::Inbound,
{
    let ticks = async {
        let mut restored: Option<Instant> = None;
        let mut purged: Option<Instant> = None;
        loop {
            if restored.is_none_or(|at| at.elapsed() >= RESTORES_EVERY) {
                restored = Some(Instant::now());
                restores.tick(Utc::now()).await;
            }
            if purged.is_none_or(|at| at.elapsed() >= PURGE_EVERY) {
                purged = Some(Instant::now());
                purge.tick(Utc::now()).await;
            }
            direct.tick().await?;
            groups.tick().await?;
            tokio::time::sleep(EVENTS_EVERY).await;
        }
    };
    tokio::select! {
        result = ticks => result,
        _ = tokio::signal::ctrl_c() => {
            info!("Shutdown signal received.");
            Ok(())
        }
    }
}
