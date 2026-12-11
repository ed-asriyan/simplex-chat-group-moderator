//! A member's lines in a group, each message weighing its count, kept apart by group and member, and counting an hour at most.

use crate::world::*;
use chrono::Utc;
use std::time::Duration;

#[tokio::test]
async fn test_record_and_sum() {
    let repo = AuthorLines::new();
    let group_id = 100;
    let user_id = 200;
    let now = Utc::now();
    let ttl = Duration::from_secs(600);

    repo.record_lines(
        &group_id,
        &user_id,
        now - chrono::Duration::seconds(30),
        12,
        ttl,
    )
    .await
    .unwrap();
    repo.record_lines(
        &group_id,
        &user_id,
        now - chrono::Duration::seconds(10),
        3,
        ttl,
    )
    .await
    .unwrap();
    repo.record_lines(&group_id, &user_id, now, 1, ttl)
        .await
        .unwrap();

    assert_eq!(
        repo.sum_lines_since(
            &group_id,
            &user_id,
            now - chrono::Duration::seconds(60),
            now
        )
        .await
        .unwrap(),
        16
    );
    assert_eq!(
        repo.sum_lines_since(
            &group_id,
            &user_id,
            now - chrono::Duration::seconds(20),
            now
        )
        .await
        .unwrap(),
        4
    );
}

#[tokio::test]
async fn test_isolation_between_users_and_groups() {
    let repo = AuthorLines::new();
    let now = Utc::now();
    let ttl = Duration::from_secs(600);
    let since = now - chrono::Duration::seconds(60);

    repo.record_lines(&1, &10, now, 7, ttl).await.unwrap();
    repo.record_lines(&1, &20, now, 30, ttl).await.unwrap();
    repo.record_lines(&2, &10, now, 500, ttl).await.unwrap();

    assert_eq!(repo.sum_lines_since(&1, &10, since, now).await.unwrap(), 7);
    assert_eq!(repo.sum_lines_since(&1, &20, since, now).await.unwrap(), 30);
    assert_eq!(
        repo.sum_lines_since(&2, &10, since, now).await.unwrap(),
        500
    );
    assert_eq!(repo.sum_lines_since(&2, &20, since, now).await.unwrap(), 0);
}

/// Retention is this adapter's policy: the counter keeps whatever TTL it is
/// handed, so a caller asking for two hours must still get 60 minutes.
#[tokio::test]
async fn test_ttl_capped_at_max_retention() {
    let repo = AuthorLines::new();
    let now = Utc::now();
    let msg_time = now - chrono::Duration::minutes(65);

    repo.record_lines(&1, &10, msg_time, 40, Duration::from_secs(120 * 60))
        .await
        .unwrap();

    assert_eq!(
        repo.sum_lines_since(&1, &10, now - chrono::Duration::minutes(70), now)
            .await
            .unwrap(),
        0
    );
}
