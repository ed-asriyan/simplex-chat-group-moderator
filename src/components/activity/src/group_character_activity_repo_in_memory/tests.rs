//! What `purge_expired` drops, which only the adapter can see: what no
//! longer counts, and the keys left with nothing.

use super::*;

#[tokio::test]
async fn test_purge_expired_removes_inactive_groups() {
    let repo = InMemoryGroupCharacterActivityRepository::new();
    let now = Utc::now();
    let ttl = Duration::from_secs(10);

    repo.record_characters(&1, now, 10, ttl).await.unwrap();
    repo.record_characters(&2, now, 10, ttl).await.unwrap();
    assert_eq!(repo.active_key_count(), 2);

    let removed = repo
        .purge_expired(now + chrono::Duration::seconds(15))
        .unwrap();
    assert_eq!(removed, 2);
    assert_eq!(repo.active_key_count(), 0);
}
