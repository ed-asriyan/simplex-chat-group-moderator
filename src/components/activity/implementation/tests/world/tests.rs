//! `activity` made by `activity::new()`, seen as the parts the moderator's
//! rules count with: each part calls the `Inbound` functions of its own
//! amount, so the tests of one read as that amount's.

use std::sync::Arc;
use std::time::Duration;

use activity::ports::{Err, Inbound, MessageId, MessengerGroupId, RecentGroupMessage, UserId};
use chrono::{DateTime, Utc};

/// How many of a group's latest messages are kept at most.
pub const HISTORY_KEPT_PER_GROUP: u32 = 50;

fn activity() -> Arc<dyn Inbound> {
    Arc::new(activity::new())
}

macro_rules! author_amount {
    ($name:ident, $record:ident, $total:ident, $port_record:ident, $port_total:ident) => {
        pub struct $name(Arc<dyn Inbound>);

        impl $name {
            pub fn new() -> Self {
                Self(activity())
            }

            pub async fn $record(
                &self,
                group_id: &MessengerGroupId,
                user_id: &UserId,
                timestamp: DateTime<Utc>,
                amount: u32,
                ttl: Duration,
            ) -> Result<(), Err> {
                self.0
                    .$port_record(*group_id, *user_id, timestamp, amount, ttl)
                    .await
            }

            pub async fn $total(
                &self,
                group_id: &MessengerGroupId,
                user_id: &UserId,
                since: DateTime<Utc>,
                now: DateTime<Utc>,
            ) -> Result<u32, Err> {
                self.0.$port_total(*group_id, *user_id, since, now).await
            }
        }
    };
}

macro_rules! author_count {
    ($name:ident, $record:ident, $total:ident, $port_record:ident, $port_total:ident) => {
        pub struct $name(Arc<dyn Inbound>);

        impl $name {
            pub fn new() -> Self {
                Self(activity())
            }

            pub async fn $record(
                &self,
                group_id: &MessengerGroupId,
                user_id: &UserId,
                timestamp: DateTime<Utc>,
                ttl: Duration,
            ) -> Result<(), Err> {
                self.0
                    .$port_record(*group_id, *user_id, timestamp, ttl)
                    .await
            }

            pub async fn $total(
                &self,
                group_id: &MessengerGroupId,
                user_id: &UserId,
                since: DateTime<Utc>,
                now: DateTime<Utc>,
            ) -> Result<u32, Err> {
                self.0.$port_total(*group_id, *user_id, since, now).await
            }
        }
    };
}

macro_rules! group_amount {
    ($name:ident, $record:ident, $total:ident, $port_record:ident, $port_total:ident) => {
        pub struct $name(Arc<dyn Inbound>);

        impl $name {
            pub fn new() -> Self {
                Self(activity())
            }

            pub async fn $record(
                &self,
                group_id: &MessengerGroupId,
                timestamp: DateTime<Utc>,
                amount: u32,
                ttl: Duration,
            ) -> Result<(), Err> {
                self.0.$port_record(*group_id, timestamp, amount, ttl).await
            }

            pub async fn $total(
                &self,
                group_id: &MessengerGroupId,
                since: DateTime<Utc>,
                now: DateTime<Utc>,
            ) -> Result<u32, Err> {
                self.0.$port_total(*group_id, since, now).await
            }
        }
    };
}

author_count!(
    AuthorMessages,
    record_message,
    count_messages_since,
    record_author_message,
    count_author_messages_since
);
author_amount!(
    AuthorCharacters,
    record_characters,
    sum_characters_since,
    record_author_characters,
    sum_author_characters_since
);
author_amount!(
    AuthorLines,
    record_lines,
    sum_lines_since,
    record_author_lines,
    sum_author_lines_since
);
author_count!(
    AuthorModerations,
    record_moderated_message,
    count_moderated_messages_since,
    record_author_moderation,
    count_author_moderations_since
);
group_amount!(
    GroupCharacters,
    record_characters,
    sum_characters_since,
    record_group_characters,
    sum_group_characters_since
);
group_amount!(
    GroupLines,
    record_lines,
    sum_lines_since,
    record_group_lines,
    sum_group_lines_since
);

/// A group's messages, each weighing one.
pub struct GroupMessages(Arc<dyn Inbound>);

impl GroupMessages {
    pub fn new() -> Self {
        Self(activity())
    }

    pub async fn record_message(
        &self,
        group_id: &MessengerGroupId,
        timestamp: DateTime<Utc>,
        ttl: Duration,
    ) -> Result<(), Err> {
        self.0.record_group_message(*group_id, timestamp, ttl).await
    }

    pub async fn count_messages_since(
        &self,
        group_id: &MessengerGroupId,
        since: DateTime<Utc>,
        now: DateTime<Utc>,
    ) -> Result<u32, Err> {
        self.0
            .count_group_messages_since(*group_id, since, now)
            .await
    }
}

/// A group's latest messages.
pub struct History(Arc<dyn Inbound>);

impl History {
    pub fn new() -> Self {
        Self(activity())
    }

    pub async fn record_message(
        &self,
        group_id: &MessengerGroupId,
        message: RecentGroupMessage,
        keep: u32,
    ) -> Result<(), Err> {
        self.0.remember_message(*group_id, message, keep).await
    }

    pub async fn record_edit(
        &self,
        group_id: &MessengerGroupId,
        message: RecentGroupMessage,
    ) -> Result<(), Err> {
        self.0.remember_edit(*group_id, message).await
    }

    pub async fn forget_message(
        &self,
        group_id: &MessengerGroupId,
        message_id: &MessageId,
    ) -> Result<(), Err> {
        self.0.forget_message(*group_id, *message_id).await
    }

    pub async fn messages_before(
        &self,
        group_id: &MessengerGroupId,
        message_id: &MessageId,
        count: u32,
        now: DateTime<Utc>,
    ) -> Result<Vec<RecentGroupMessage>, Err> {
        self.0
            .messages_before(*group_id, *message_id, count, now)
            .await
    }
}
