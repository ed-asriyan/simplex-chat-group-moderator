//! `activity` through its port: what the members and the groups did lately,
//! and each group's latest messages, for the moderator's rate limits and its
//! AI rules' context [US-E11, US-E12, US-E16, US-E26].
#![allow(clippy::unwrap_used)]

#[path = "world/tests.rs"]
mod world;

#[path = "author_characters/tests.rs"]
mod author_characters;
#[path = "author_lines/tests.rs"]
mod author_lines;
#[path = "author_messages/tests.rs"]
mod author_messages;
#[path = "author_moderations/tests.rs"]
mod author_moderations;
#[path = "group_characters/tests.rs"]
mod group_characters;
#[path = "group_lines/tests.rs"]
mod group_lines;
#[path = "group_messages/tests.rs"]
mod group_messages;
#[path = "history/tests.rs"]
mod history;

use std::time::Duration;

use activity::ports::{Inbound, RecentGroupMessage};
use chrono::Utc;

/// What still counts survives a purge; only what no longer counts goes.
#[tokio::test]
async fn a_purge_keeps_what_still_counts() {
    let activity = activity::new();
    let now = Utc::now();
    let ttl = Duration::from_secs(600);
    let since = now - chrono::Duration::minutes(5);
    activity
        .record_author_message(1, 10, now, ttl)
        .await
        .unwrap();
    activity
        .record_author_characters(1, 10, now, 7, ttl)
        .await
        .unwrap();
    activity
        .record_author_lines(1, 10, now, 2, ttl)
        .await
        .unwrap();
    activity
        .record_author_moderation(1, 10, now, ttl)
        .await
        .unwrap();
    activity.record_group_message(1, now, ttl).await.unwrap();
    activity
        .record_group_characters(1, now, 7, ttl)
        .await
        .unwrap();
    activity.record_group_lines(1, now, 2, ttl).await.unwrap();
    let message = RecentGroupMessage {
        message_id: 5,
        author_id: 10,
        author_name: "Alice".to_string(),
        text: "hello".to_string(),
        attachment: None,
        timestamp: now,
    };
    activity
        .remember_message(1, message.clone(), 10)
        .await
        .unwrap();

    activity.purge_expired(now).await.unwrap();

    let still = (
        activity
            .count_author_messages_since(1, 10, since, now)
            .await
            .unwrap(),
        activity
            .sum_author_characters_since(1, 10, since, now)
            .await
            .unwrap(),
        activity
            .sum_author_lines_since(1, 10, since, now)
            .await
            .unwrap(),
        activity
            .count_author_moderations_since(1, 10, since, now)
            .await
            .unwrap(),
        activity
            .count_group_messages_since(1, since, now)
            .await
            .unwrap(),
        activity
            .sum_group_characters_since(1, since, now)
            .await
            .unwrap(),
        activity.sum_group_lines_since(1, since, now).await.unwrap(),
    );
    assert_eq!(still, (1, 7, 2, 1, 1, 7, 2));
    assert_eq!(
        activity.messages_before(1, 6, 10, now).await.unwrap(),
        vec![message]
    );
}

/// After the purge, what no longer counted still does not.
#[tokio::test]
async fn a_purge_drops_what_no_longer_counts() {
    let activity = activity::new();
    let now = Utc::now();
    let later = now + chrono::Duration::minutes(20);
    activity
        .record_author_message(1, 10, now, Duration::from_secs(600))
        .await
        .unwrap();
    activity.purge_expired(later).await.unwrap();
    assert_eq!(
        activity
            .count_author_messages_since(1, 10, now - chrono::Duration::minutes(1), later)
            .await
            .unwrap(),
        0
    );
}
