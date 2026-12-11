use chrono::{DateTime, Utc};
use std::time::Duration;

use crate::ports::{Err, MessengerGroupId, UserId};
use crate::sliding_window_counter::SlidingWindowCounter;

/// Hard ceiling: no line record is ever retained in memory longer than 60
/// minutes. Retention is this adapter's policy, not the counter's.
pub const MAX_RETENTION_DURATION: Duration = Duration::from_secs(60 * 60);

/// In-memory implementation of `UserLineActivityRepository`.
///
/// A message weighs as many lines as it took on screen when it arrived, so the
/// counter's total is the number of lines written in the window.
#[derive(Default)]
pub struct InMemoryUserLineActivityRepository {
    counter: SlidingWindowCounter<(MessengerGroupId, UserId)>,
}

impl InMemoryUserLineActivityRepository {
    #[cfg(test)]
    pub fn new() -> Self {
        Self::default()
    }

    /// Explicitly sweep and purge all records older than `now`, removing empty
    /// user entries. Returns the number of user entries removed.
    pub fn purge_expired(&self, now: DateTime<Utc>) -> Result<usize, Err> {
        self.counter.purge_expired(now)
    }

    /// Number of active user keys currently tracked in memory.
    #[cfg(test)]
    pub fn active_key_count(&self) -> usize {
        self.counter.active_key_count().unwrap()
    }
}

impl InMemoryUserLineActivityRepository {
    pub async fn record_lines(
        &self,
        group_id: &MessengerGroupId,
        user_id: &UserId,
        timestamp: DateTime<Utc>,
        line_count: u32,
        ttl: Duration,
    ) -> Result<(), Err> {
        self.counter.add(
            (*group_id, *user_id),
            timestamp,
            line_count,
            ttl.min(MAX_RETENTION_DURATION),
        )
    }

    pub async fn sum_lines_since(
        &self,
        group_id: &MessengerGroupId,
        user_id: &UserId,
        since: DateTime<Utc>,
        now: DateTime<Utc>,
    ) -> Result<u32, Err> {
        self.counter.total(&(*group_id, *user_id), since, now)
    }
}

#[cfg(test)]
mod tests;
