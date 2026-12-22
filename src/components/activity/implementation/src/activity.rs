//! The component: one store per kind of activity, and the groups' latest
//! messages, behind one `Inbound`.

use std::time::Duration;

use async_trait::async_trait;
use chrono::{DateTime, Utc};

use crate::group_character_activity_repo_in_memory::InMemoryGroupCharacterActivityRepository;
use crate::group_line_activity_repo_in_memory::InMemoryGroupLineActivityRepository;
use crate::group_message_activity_repo_in_memory::InMemoryGroupMessageActivityRepository;
use crate::group_message_history_repo_in_memory::InMemoryGroupMessageHistoryRepository;
use crate::ports::{Err, Inbound, MessageId, MessengerGroupId, RecentGroupMessage, UserId};
use crate::user_character_activity_repo_in_memory::InMemoryUserCharacterActivityRepository;
use crate::user_line_activity_repo_in_memory::InMemoryUserLineActivityRepository;
use crate::user_message_activity_repo_in_memory::InMemoryUserMessageActivityRepository;
use crate::user_moderation_activity_repo_in_memory::InMemoryUserModerationActivityRepository;

#[derive(Default)]
pub struct Activity {
    author_messages: InMemoryUserMessageActivityRepository,
    author_characters: InMemoryUserCharacterActivityRepository,
    author_lines: InMemoryUserLineActivityRepository,
    author_moderations: InMemoryUserModerationActivityRepository,
    group_messages: InMemoryGroupMessageActivityRepository,
    group_characters: InMemoryGroupCharacterActivityRepository,
    group_lines: InMemoryGroupLineActivityRepository,
    history: InMemoryGroupMessageHistoryRepository,
}

#[async_trait]
impl Inbound for Activity {
    async fn record_author_message(
        &self,
        group_id: MessengerGroupId,
        author_id: UserId,
        timestamp: DateTime<Utc>,
        ttl: Duration,
    ) -> Result<(), Err> {
        self.author_messages
            .record_message(&group_id, &author_id, timestamp, ttl)
            .await
    }

    async fn count_author_messages_since(
        &self,
        group_id: MessengerGroupId,
        author_id: UserId,
        since: DateTime<Utc>,
        now: DateTime<Utc>,
    ) -> Result<u32, Err> {
        self.author_messages
            .count_messages_since(&group_id, &author_id, since, now)
            .await
    }

    async fn record_author_characters(
        &self,
        group_id: MessengerGroupId,
        author_id: UserId,
        timestamp: DateTime<Utc>,
        character_count: u32,
        ttl: Duration,
    ) -> Result<(), Err> {
        self.author_characters
            .record_characters(&group_id, &author_id, timestamp, character_count, ttl)
            .await
    }

    async fn sum_author_characters_since(
        &self,
        group_id: MessengerGroupId,
        author_id: UserId,
        since: DateTime<Utc>,
        now: DateTime<Utc>,
    ) -> Result<u32, Err> {
        self.author_characters
            .sum_characters_since(&group_id, &author_id, since, now)
            .await
    }

    async fn record_author_lines(
        &self,
        group_id: MessengerGroupId,
        author_id: UserId,
        timestamp: DateTime<Utc>,
        line_count: u32,
        ttl: Duration,
    ) -> Result<(), Err> {
        self.author_lines
            .record_lines(&group_id, &author_id, timestamp, line_count, ttl)
            .await
    }

    async fn sum_author_lines_since(
        &self,
        group_id: MessengerGroupId,
        author_id: UserId,
        since: DateTime<Utc>,
        now: DateTime<Utc>,
    ) -> Result<u32, Err> {
        self.author_lines
            .sum_lines_since(&group_id, &author_id, since, now)
            .await
    }

    async fn record_author_moderation(
        &self,
        group_id: MessengerGroupId,
        author_id: UserId,
        timestamp: DateTime<Utc>,
        ttl: Duration,
    ) -> Result<(), Err> {
        self.author_moderations
            .record_moderated_message(&group_id, &author_id, timestamp, ttl)
            .await
    }

    async fn count_author_moderations_since(
        &self,
        group_id: MessengerGroupId,
        author_id: UserId,
        since: DateTime<Utc>,
        now: DateTime<Utc>,
    ) -> Result<u32, Err> {
        self.author_moderations
            .count_moderated_messages_since(&group_id, &author_id, since, now)
            .await
    }

    async fn record_group_message(
        &self,
        group_id: MessengerGroupId,
        timestamp: DateTime<Utc>,
        ttl: Duration,
    ) -> Result<(), Err> {
        self.group_messages
            .record_message(&group_id, timestamp, ttl)
            .await
    }

    async fn count_group_messages_since(
        &self,
        group_id: MessengerGroupId,
        since: DateTime<Utc>,
        now: DateTime<Utc>,
    ) -> Result<u32, Err> {
        self.group_messages
            .count_messages_since(&group_id, since, now)
            .await
    }

    async fn record_group_characters(
        &self,
        group_id: MessengerGroupId,
        timestamp: DateTime<Utc>,
        character_count: u32,
        ttl: Duration,
    ) -> Result<(), Err> {
        self.group_characters
            .record_characters(&group_id, timestamp, character_count, ttl)
            .await
    }

    async fn sum_group_characters_since(
        &self,
        group_id: MessengerGroupId,
        since: DateTime<Utc>,
        now: DateTime<Utc>,
    ) -> Result<u32, Err> {
        self.group_characters
            .sum_characters_since(&group_id, since, now)
            .await
    }

    async fn record_group_lines(
        &self,
        group_id: MessengerGroupId,
        timestamp: DateTime<Utc>,
        line_count: u32,
        ttl: Duration,
    ) -> Result<(), Err> {
        self.group_lines
            .record_lines(&group_id, timestamp, line_count, ttl)
            .await
    }

    async fn sum_group_lines_since(
        &self,
        group_id: MessengerGroupId,
        since: DateTime<Utc>,
        now: DateTime<Utc>,
    ) -> Result<u32, Err> {
        self.group_lines
            .sum_lines_since(&group_id, since, now)
            .await
    }

    async fn remember_message(
        &self,
        group_id: MessengerGroupId,
        message: RecentGroupMessage,
        keep: u32,
    ) -> Result<(), Err> {
        self.history.record_message(&group_id, message, keep).await
    }

    async fn remember_edit(
        &self,
        group_id: MessengerGroupId,
        message: RecentGroupMessage,
    ) -> Result<(), Err> {
        self.history.record_edit(&group_id, message).await
    }

    async fn forget_message(
        &self,
        group_id: MessengerGroupId,
        message_id: MessageId,
    ) -> Result<(), Err> {
        self.history.forget_message(&group_id, &message_id).await
    }

    async fn messages_before(
        &self,
        group_id: MessengerGroupId,
        message_id: MessageId,
        count: u32,
        now: DateTime<Utc>,
    ) -> Result<Vec<RecentGroupMessage>, Err> {
        self.history
            .messages_before(&group_id, &message_id, count, now)
            .await
    }

    async fn purge_expired(&self, now: DateTime<Utc>) -> Result<(), Err> {
        self.author_messages.purge_expired(now)?;
        self.author_characters.purge_expired(now)?;
        self.author_lines.purge_expired(now)?;
        self.group_messages.purge_expired(now)?;
        self.group_characters.purge_expired(now)?;
        self.group_lines.purge_expired(now)?;
        self.history.purge_expired(now)?;
        Ok(())
    }
}
