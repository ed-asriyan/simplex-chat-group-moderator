//! A member's messages in a group, each weighing one, kept apart by group and member, and counting an hour at most.

use crate::world::*;
use chrono::Utc;
use std::time::Duration;

#[tokio::test]
async fn test_record_and_count() {
    let repo = AuthorMessages::new();
    let group_id = 100;
    let user_id = 200;
    let now = Utc::now();
    let ttl = Duration::from_secs(600);

    repo.record_message(
        &group_id,
        &user_id,
        now - chrono::Duration::seconds(30),
        ttl,
    )
    .await
    .unwrap();
    repo.record_message(
        &group_id,
        &user_id,
        now - chrono::Duration::seconds(10),
        ttl,
    )
    .await
    .unwrap();
    repo.record_message(&group_id, &user_id, now, ttl)
        .await
        .unwrap();

    // Three messages, whatever their length: this port counts occurrences.
    assert_eq!(
        repo.count_messages_since(
            &group_id,
            &user_id,
            now - chrono::Duration::seconds(60),
            now
        )
        .await
        .unwrap(),
        3
    );
    assert_eq!(
        repo.count_messages_since(
            &group_id,
            &user_id,
            now - chrono::Duration::seconds(20),
            now
        )
        .await
        .unwrap(),
        2
    );
}

#[tokio::test]
async fn test_isolation_between_users_and_groups() {
    let repo = AuthorMessages::new();
    let now = Utc::now();
    let ttl = Duration::from_secs(600);
    let since = now - chrono::Duration::seconds(60);

    repo.record_message(&1, &10, now, ttl).await.unwrap();
    repo.record_message(&1, &20, now, ttl).await.unwrap();
    repo.record_message(&1, &20, now, ttl).await.unwrap();
    repo.record_message(&2, &10, now, ttl).await.unwrap();

    assert_eq!(
        repo.count_messages_since(&1, &10, since, now)
            .await
            .unwrap(),
        1
    );
    assert_eq!(
        repo.count_messages_since(&1, &20, since, now)
            .await
            .unwrap(),
        2
    );
    assert_eq!(
        repo.count_messages_since(&2, &10, since, now)
            .await
            .unwrap(),
        1
    );
    assert_eq!(
        repo.count_messages_since(&2, &20, since, now)
            .await
            .unwrap(),
        0
    );
}

/// Retention is this adapter's policy: the counter keeps whatever TTL it is
/// handed, so a caller asking for two hours must still get 60 minutes.
#[tokio::test]
async fn test_ttl_capped_at_max_retention() {
    let repo = AuthorMessages::new();
    let now = Utc::now();
    let msg_time = now - chrono::Duration::minutes(65);

    repo.record_message(&1, &10, msg_time, Duration::from_secs(120 * 60))
        .await
        .unwrap();

    assert_eq!(
        repo.count_messages_since(&1, &10, now - chrono::Duration::minutes(70), now)
            .await
            .unwrap(),
        0
    );
}
