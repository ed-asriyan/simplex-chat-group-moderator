//! What `purge_expired` drops, which only the adapter can see: what no
//! longer counts, and the keys left with nothing.

use super::*;
use chrono::Duration;

fn message(message_id: MessageId, at: DateTime<Utc>) -> RecentGroupMessage {
    RecentGroupMessage {
        message_id,
        author_id: 1,
        author_name: "Alice".to_string(),
        text: format!("message {message_id}"),
        attachment: None,
        timestamp: at,
    }
}

fn ids(messages: &[RecentGroupMessage]) -> Vec<MessageId> {
    messages.iter().map(|m| m.message_id).collect()
}

#[tokio::test]
async fn test_messages_past_retention_are_not_returned_and_are_purged() {
    let repo = InMemoryGroupMessageHistoryRepository::new();
    let now = Utc::now();
    repo.record_message(
        &1,
        message(1, now - MAX_RETENTION - Duration::minutes(1)),
        10,
    )
    .await
    .unwrap();
    repo.record_message(&2, message(2, now - Duration::hours(1)), 10)
        .await
        .unwrap();

    assert!(
        repo.messages_before(&1, &0, 10, now)
            .await
            .unwrap()
            .is_empty()
    );
    assert_eq!(repo.active_group_count(), 2);

    assert_eq!(repo.purge_expired(now).unwrap(), 1);
    assert_eq!(repo.active_group_count(), 1);
    assert_eq!(
        ids(&repo.messages_before(&2, &0, 10, now).await.unwrap()),
        vec![2]
    );
}
