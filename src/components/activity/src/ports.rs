//! `activity`'s boundary: what the members and the groups did lately — how
//! many messages, characters, lines and moderated messages, within a window —
//! and each group's latest messages. All of it is kept in memory: it is
//! needed for minutes, or a day at most, and a restart forgets it.

use std::error::Error;
use std::time::Duration;

use async_trait::async_trait;
use chrono::{DateTime, Utc};

pub type Err = Box<dyn Error + Send + Sync>;
pub type MessengerGroupId = i64;
pub type UserId = i64;
pub type MessageId = i64;

/// What a message carries besides its text.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MessageAttachment {
    Image,
    Video,
    Voice,
    File,
}

/// One of a group's latest messages. `timestamp` is when it was posted, or
/// last edited.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RecentGroupMessage {
    pub message_id: MessageId,
    pub author_id: UserId,
    pub author_name: String,
    pub text: String,
    pub attachment: Option<MessageAttachment>,
    pub timestamp: DateTime<Utc>,
}

/// An amount recorded with a `ttl` counts until the `ttl` runs out, an hour
/// at most; a `*_since` call sums what was recorded from `since` and still
/// counts at `now`.
#[async_trait]
pub trait Inbound: Send + Sync {
    // ---- one member of one group ----

    async fn record_author_message(
        &self,
        group_id: MessengerGroupId,
        author_id: UserId,
        timestamp: DateTime<Utc>,
        ttl: Duration,
    ) -> Result<(), Err>;
    async fn count_author_messages_since(
        &self,
        group_id: MessengerGroupId,
        author_id: UserId,
        since: DateTime<Utc>,
        now: DateTime<Utc>,
    ) -> Result<u32, Err>;
    async fn record_author_characters(
        &self,
        group_id: MessengerGroupId,
        author_id: UserId,
        timestamp: DateTime<Utc>,
        character_count: u32,
        ttl: Duration,
    ) -> Result<(), Err>;
    async fn sum_author_characters_since(
        &self,
        group_id: MessengerGroupId,
        author_id: UserId,
        since: DateTime<Utc>,
        now: DateTime<Utc>,
    ) -> Result<u32, Err>;
    async fn record_author_lines(
        &self,
        group_id: MessengerGroupId,
        author_id: UserId,
        timestamp: DateTime<Utc>,
        line_count: u32,
        ttl: Duration,
    ) -> Result<(), Err>;
    async fn sum_author_lines_since(
        &self,
        group_id: MessengerGroupId,
        author_id: UserId,
        since: DateTime<Utc>,
        now: DateTime<Utc>,
    ) -> Result<u32, Err>;
    /// A message of the member's that the bot moderated.
    async fn record_author_moderation(
        &self,
        group_id: MessengerGroupId,
        author_id: UserId,
        timestamp: DateTime<Utc>,
        ttl: Duration,
    ) -> Result<(), Err>;
    async fn count_author_moderations_since(
        &self,
        group_id: MessengerGroupId,
        author_id: UserId,
        since: DateTime<Utc>,
        now: DateTime<Utc>,
    ) -> Result<u32, Err>;

    // ---- a whole group ----

    async fn record_group_message(
        &self,
        group_id: MessengerGroupId,
        timestamp: DateTime<Utc>,
        ttl: Duration,
    ) -> Result<(), Err>;
    async fn count_group_messages_since(
        &self,
        group_id: MessengerGroupId,
        since: DateTime<Utc>,
        now: DateTime<Utc>,
    ) -> Result<u32, Err>;
    async fn record_group_characters(
        &self,
        group_id: MessengerGroupId,
        timestamp: DateTime<Utc>,
        character_count: u32,
        ttl: Duration,
    ) -> Result<(), Err>;
    async fn sum_group_characters_since(
        &self,
        group_id: MessengerGroupId,
        since: DateTime<Utc>,
        now: DateTime<Utc>,
    ) -> Result<u32, Err>;
    async fn record_group_lines(
        &self,
        group_id: MessengerGroupId,
        timestamp: DateTime<Utc>,
        line_count: u32,
        ttl: Duration,
    ) -> Result<(), Err>;
    async fn sum_group_lines_since(
        &self,
        group_id: MessengerGroupId,
        since: DateTime<Utc>,
        now: DateTime<Utc>,
    ) -> Result<u32, Err>;

    // ---- a group's latest messages: at most 50, each for a day ----

    /// Keeps `message`, and at most `keep` of the group's latest messages.
    async fn remember_message(
        &self,
        group_id: MessengerGroupId,
        message: RecentGroupMessage,
        keep: u32,
    ) -> Result<(), Err>;
    /// Replaces the kept message of the same id, if it is still kept.
    async fn remember_edit(
        &self,
        group_id: MessengerGroupId,
        message: RecentGroupMessage,
    ) -> Result<(), Err>;
    async fn forget_message(
        &self,
        group_id: MessengerGroupId,
        message_id: MessageId,
    ) -> Result<(), Err>;
    /// Up to `count` of the messages kept before `message_id`, oldest first.
    async fn messages_before(
        &self,
        group_id: MessengerGroupId,
        message_id: MessageId,
        count: u32,
        now: DateTime<Utc>,
    ) -> Result<Vec<RecentGroupMessage>, Err>;

    /// Drops what no longer counts, for the groups that have gone quiet: a
    /// group still talking drops its own as it goes.
    async fn purge_expired(&self, now: DateTime<Utc>) -> Result<(), Err>;
}
