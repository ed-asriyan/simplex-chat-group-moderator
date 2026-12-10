//! What `purge_expired` drops, which only the adapter can see: what no
//! longer counts, and the keys left with nothing.

use super::*;

#[tokio::test]
async fn test_purge_expired_removes_inactive_groups() {
    let repo = InMemoryGroupMessageActivityRepository::new();
    let now = Utc::now();
    let ttl = Duration::from_secs(10);

    repo.record_message(&1, now, ttl).await.unwrap();
    repo.record_message(&2, now, ttl).await.unwrap();
    assert_eq!(repo.active_key_count(), 2);

    let removed = repo
        .purge_expired(now + chrono::Duration::seconds(15))
        .unwrap();
    assert_eq!(removed, 2);
    assert_eq!(repo.active_key_count(), 0);
}
