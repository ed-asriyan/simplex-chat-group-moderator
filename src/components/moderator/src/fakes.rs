//! In-memory fakes of what the moderator records about the members and the
//! groups — their activity counters and the groups' latest messages — for the
//! tests of the rules and the use cases. An entry counts while its `ttl` has
//! not run out, as the outbound port promises; a kept message is dropped a
//! day after it was posted.

use async_trait::async_trait;
use chrono::{DateTime, Utc};
use std::collections::{HashMap, VecDeque};
use std::hash::Hash;
use std::sync::Mutex;
use std::time::Duration;

use crate::model::{
    Err, GroupCharacterActivityRepository, GroupLineActivityRepository,
    GroupMessageActivityRepository, GroupMessageHistoryRepository, MessageId, MessengerGroupId,
    RecentGroupMessage, UserCharacterActivityRepository, UserId, UserLineActivityRepository,
    UserMessageActivityRepository, UserModerationActivityRepository,
};

struct Entry {
    at: DateTime<Utc>,
    expires_at: DateTime<Utc>,
    amount: u32,
}

/// Amounts recorded under a key, each counted from `since` until its `ttl`
/// runs out.
pub struct Counter<K> {
    entries: Mutex<HashMap<K, Vec<Entry>>>,
}

impl<K> Default for Counter<K> {
    fn default() -> Self {
        Self {
            entries: Mutex::new(HashMap::new()),
        }
    }
}

impl<K: Eq + Hash> Counter<K> {
    pub fn new() -> Self {
        Self::default()
    }

    fn add(&self, key: K, at: DateTime<Utc>, amount: u32, ttl: Duration) -> Result<(), Err> {
        let expires_at = at + chrono::Duration::from_std(ttl)?;
        self.entries
            .lock()
            .map_err(|e| e.to_string())?
            .entry(key)
            .or_default()
            .push(Entry {
                at,
                expires_at,
                amount,
            });
        Ok(())
    }

    fn total(&self, key: &K, since: DateTime<Utc>, now: DateTime<Utc>) -> Result<u32, Err> {
        Ok(self
            .entries
            .lock()
            .map_err(|e| e.to_string())?
            .get(key)
            .map(|entries| {
                entries
                    .iter()
                    .filter(|entry| entry.at >= since && entry.expires_at > now)
                    .map(|entry| entry.amount)
                    .sum()
            })
            .unwrap_or(0))
    }
}

pub type FakeUserMessageActivity = Counter<(MessengerGroupId, UserId)>;
pub type FakeUserCharacterActivity = Counter<(MessengerGroupId, UserId)>;
pub type FakeUserLineActivity = Counter<(MessengerGroupId, UserId)>;
pub type FakeUserModerationActivity = Counter<(MessengerGroupId, UserId)>;
pub type FakeGroupMessageActivity = Counter<MessengerGroupId>;
pub type FakeGroupCharacterActivity = Counter<MessengerGroupId>;
pub type FakeGroupLineActivity = Counter<MessengerGroupId>;

#[async_trait]
impl UserMessageActivityRepository for Counter<(MessengerGroupId, UserId)> {
    async fn record_message(
        &self,
        group_id: &MessengerGroupId,
        user_id: &UserId,
        timestamp: DateTime<Utc>,
        ttl: Duration,
    ) -> Result<(), Err> {
        self.add((*group_id, *user_id), timestamp, 1, ttl)
    }

    async fn count_messages_since(
        &self,
        group_id: &MessengerGroupId,
        user_id: &UserId,
        since: DateTime<Utc>,
        now: DateTime<Utc>,
    ) -> Result<u32, Err> {
        self.total(&(*group_id, *user_id), since, now)
    }
}

#[async_trait]
impl UserCharacterActivityRepository for Counter<(MessengerGroupId, UserId)> {
    async fn record_characters(
        &self,
        group_id: &MessengerGroupId,
        user_id: &UserId,
        timestamp: DateTime<Utc>,
        character_count: u32,
        ttl: Duration,
    ) -> Result<(), Err> {
        self.add((*group_id, *user_id), timestamp, character_count, ttl)
    }

    async fn sum_characters_since(
        &self,
        group_id: &MessengerGroupId,
        user_id: &UserId,
        since: DateTime<Utc>,
        now: DateTime<Utc>,
    ) -> Result<u32, Err> {
        self.total(&(*group_id, *user_id), since, now)
    }
}

#[async_trait]
impl UserLineActivityRepository for Counter<(MessengerGroupId, UserId)> {
    async fn record_lines(
        &self,
        group_id: &MessengerGroupId,
        user_id: &UserId,
        timestamp: DateTime<Utc>,
        line_count: u32,
        ttl: Duration,
    ) -> Result<(), Err> {
        self.add((*group_id, *user_id), timestamp, line_count, ttl)
    }

    async fn sum_lines_since(
        &self,
        group_id: &MessengerGroupId,
        user_id: &UserId,
        since: DateTime<Utc>,
        now: DateTime<Utc>,
    ) -> Result<u32, Err> {
        self.total(&(*group_id, *user_id), since, now)
    }
}

#[async_trait]
impl UserModerationActivityRepository for Counter<(MessengerGroupId, UserId)> {
    async fn record_moderated_message(
        &self,
        group_id: &MessengerGroupId,
        user_id: &UserId,
        timestamp: DateTime<Utc>,
        ttl: Duration,
    ) -> Result<(), Err> {
        self.add((*group_id, *user_id), timestamp, 1, ttl)
    }

    async fn count_moderated_messages_since(
        &self,
        group_id: &MessengerGroupId,
        user_id: &UserId,
        since: DateTime<Utc>,
        now: DateTime<Utc>,
    ) -> Result<u32, Err> {
        self.total(&(*group_id, *user_id), since, now)
    }
}

#[async_trait]
impl GroupMessageActivityRepository for Counter<MessengerGroupId> {
    async fn record_message(
        &self,
        group_id: &MessengerGroupId,
        timestamp: DateTime<Utc>,
        ttl: Duration,
    ) -> Result<(), Err> {
        self.add(*group_id, timestamp, 1, ttl)
    }

    async fn count_messages_since(
        &self,
        group_id: &MessengerGroupId,
        since: DateTime<Utc>,
        now: DateTime<Utc>,
    ) -> Result<u32, Err> {
        self.total(group_id, since, now)
    }
}

#[async_trait]
impl GroupCharacterActivityRepository for Counter<MessengerGroupId> {
    async fn record_characters(
        &self,
        group_id: &MessengerGroupId,
        timestamp: DateTime<Utc>,
        character_count: u32,
        ttl: Duration,
    ) -> Result<(), Err> {
        self.add(*group_id, timestamp, character_count, ttl)
    }

    async fn sum_characters_since(
        &self,
        group_id: &MessengerGroupId,
        since: DateTime<Utc>,
        now: DateTime<Utc>,
    ) -> Result<u32, Err> {
        self.total(group_id, since, now)
    }
}

#[async_trait]
impl GroupLineActivityRepository for Counter<MessengerGroupId> {
    async fn record_lines(
        &self,
        group_id: &MessengerGroupId,
        timestamp: DateTime<Utc>,
        line_count: u32,
        ttl: Duration,
    ) -> Result<(), Err> {
        self.add(*group_id, timestamp, line_count, ttl)
    }

    async fn sum_lines_since(
        &self,
        group_id: &MessengerGroupId,
        since: DateTime<Utc>,
        now: DateTime<Utc>,
    ) -> Result<u32, Err> {
        self.total(group_id, since, now)
    }
}

/// How long a kept message is read as context.
const RETENTION: chrono::Duration = chrono::Duration::hours(24);

fn expired(message: &RecentGroupMessage, now: DateTime<Utc>) -> bool {
    now - message.timestamp >= RETENTION
}

/// Each group's latest messages, at most as many as the last `keep` asked for.
#[derive(Default)]
pub struct FakeGroupMessageHistory {
    groups: Mutex<HashMap<MessengerGroupId, VecDeque<RecentGroupMessage>>>,
}

impl FakeGroupMessageHistory {
    pub fn new() -> Self {
        Self::default()
    }

    /// How many groups have a message kept.
    pub fn active_group_count(&self) -> usize {
        self.groups
            .lock()
            .map(|groups| groups.values().filter(|kept| !kept.is_empty()).count())
            .unwrap_or_default()
    }
}

#[async_trait]
impl GroupMessageHistoryRepository for FakeGroupMessageHistory {
    async fn record_message(
        &self,
        group_id: &MessengerGroupId,
        message: RecentGroupMessage,
        keep: u32,
    ) -> Result<(), Err> {
        let mut groups = self.groups.lock().map_err(|e| e.to_string())?;
        let messages = groups.entry(*group_id).or_default();
        let now = message.timestamp;
        messages.retain(|kept| !expired(kept, now));
        messages.push_back(message);
        while messages.len() > keep as usize {
            messages.pop_front();
        }
        Ok(())
    }

    async fn record_edit(
        &self,
        group_id: &MessengerGroupId,
        message: RecentGroupMessage,
    ) -> Result<(), Err> {
        let mut groups = self.groups.lock().map_err(|e| e.to_string())?;
        if let Some(kept) = groups.get_mut(group_id).and_then(|messages| {
            messages
                .iter_mut()
                .find(|kept| kept.message_id == message.message_id)
        }) {
            *kept = message;
        }
        Ok(())
    }

    async fn forget_message(
        &self,
        group_id: &MessengerGroupId,
        message_id: &MessageId,
    ) -> Result<(), Err> {
        let mut groups = self.groups.lock().map_err(|e| e.to_string())?;
        if let Some(messages) = groups.get_mut(group_id) {
            messages.retain(|kept| kept.message_id != *message_id);
        }
        Ok(())
    }

    async fn messages_before(
        &self,
        group_id: &MessengerGroupId,
        message_id: &MessageId,
        count: u32,
        now: DateTime<Utc>,
    ) -> Result<Vec<RecentGroupMessage>, Err> {
        let groups = self.groups.lock().map_err(|e| e.to_string())?;
        let Some(messages) = groups.get(group_id) else {
            return Ok(Vec::new());
        };
        let end = messages
            .iter()
            .position(|kept| kept.message_id == *message_id)
            .unwrap_or(messages.len());
        let earlier: Vec<&RecentGroupMessage> = messages
            .range(..end)
            .filter(|kept| !expired(kept, now))
            .collect();
        let skip = earlier.len().saturating_sub(count as usize);
        Ok(earlier.into_iter().skip(skip).cloned().collect())
    }
}
