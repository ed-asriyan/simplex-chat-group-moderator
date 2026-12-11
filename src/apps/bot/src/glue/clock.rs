//! What is driven by the clock: at each of its ticks, with the time of the
//! tick, one call, its error logged. Which restores are due is `moderator`'s
//! to decide, and what has expired `activity`'s.

use std::sync::Arc;

use chrono::{DateTime, Utc};

/// `moderator`'s `run_due_restores`, at each tick. [US-F2c]
pub struct RestoreClock<D> {
    pub moderator: Arc<D>,
}

impl<D: moderator::ports::Inbound> RestoreClock<D> {
    pub async fn tick(&self, now: DateTime<Utc>) {
        if let Err(e) = self.moderator.run_due_restores(now).await {
            log::error!("restoring members: {e}");
        }
    }
}

/// `activity`'s `purge_expired`, at each tick.
pub struct PurgeClock<A> {
    pub activity: Arc<A>,
}

impl<A: activity::ports::Inbound> PurgeClock<A> {
    pub async fn tick(&self, now: DateTime<Utc>) {
        if let Err(e) = self.activity.purge_expired(now).await {
            log::error!("dropping expired activity: {e}");
        }
    }
}
