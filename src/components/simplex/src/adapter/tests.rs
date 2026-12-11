//! The events are handed out in the order they came, whichever take asks.

use super::*;

fn message(user_id: UserId, text: &str) -> DirectEvent {
    DirectEvent::Message {
        user_id,
        message: Message {
            text: text.to_string(),
            reply_to_message: None,
        },
    }
}

fn removed(group_id: MessengerGroupId) -> GroupEvent {
    GroupEvent::RemovedFromGroup { group_id }
}

fn texts(events: Vec<DirectEvent>) -> Vec<String> {
    events
        .into_iter()
        .map(|event| match event {
            DirectEvent::Message { message, .. } => message.text,
            DirectEvent::GroupInvitation { .. } => "invitation".to_string(),
        })
        .collect()
}

fn groups(events: Vec<GroupEvent>) -> Vec<MessengerGroupId> {
    events
        .into_iter()
        .map(|event| match event {
            GroupEvent::RemovedFromGroup { group_id } => group_id,
            _ => 0,
        })
        .collect()
}

// US-D6: a join that came before the owner's new rules is checked against the
// rules it came under.
#[test]
fn test_a_take_hands_out_only_the_events_of_its_kind_at_the_head() {
    let mut queues = Queues::default();
    queues.group(removed(1));
    queues.direct(message(7, "first"));
    queues.direct(message(7, "second"));
    queues.group(removed(2));

    // The groups' event came first: the direct chats' wait for it.
    assert!(queues.take_direct().unwrap().is_empty());
    assert_eq!(groups(queues.take_group().unwrap()), vec![1]);
    assert!(queues.take_group().unwrap().is_empty());
    assert_eq!(
        texts(queues.take_direct().unwrap()),
        vec!["first", "second"]
    );
    assert_eq!(groups(queues.take_group().unwrap()), vec![2]);
}

#[test]
fn test_a_take_fails_once_simplex_is_gone_and_nothing_is_left() {
    let mut queues = Queues::default();
    queues.group(removed(1));
    queues.ended = true;

    assert!(queues.take_direct().unwrap().is_empty());
    assert_eq!(groups(queues.take_group().unwrap()), vec![1]);
    assert!(queues.take_direct().is_err());
    assert!(queues.take_group().is_err());
}
