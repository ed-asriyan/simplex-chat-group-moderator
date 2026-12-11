//! `simplex`'s types as `moderator`'s: every field and variant moved to
//! the same-named one, so a field the two copies do not share fails to build.

use moderator::ports as moderator_;
use simplex::ports as simplex_;

pub fn group_event_to_moderator(value: simplex_::GroupEvent) -> moderator_::GroupEvent {
    match value {
        simplex_::GroupEvent::MessagePosted(value) => {
            moderator_::GroupEvent::MessagePosted(group_message_to_moderator(value))
        }
        simplex_::GroupEvent::MemberJoined(value) => {
            moderator_::GroupEvent::MemberJoined(member_join_to_moderator(value))
        }
        simplex_::GroupEvent::RemovedFromGroup { group_id } => {
            moderator_::GroupEvent::RemovedFromGroup { group_id }
        }
    }
}

fn group_message_to_moderator(
    simplex_::GroupMessage {
        group,
        message_id,
        author_id,
        author_name,
        author_full_name,
        text,
        attachment,
        timestamp,
        author_joined_at,
        is_edit,
    }: simplex_::GroupMessage,
) -> moderator_::GroupMessage {
    moderator_::GroupMessage {
        group: messenger_group_to_moderator(group),
        message_id,
        author_id,
        author_name,
        author_full_name,
        text,
        attachment: optional_message_attachment_to_moderator(attachment),
        timestamp,
        author_joined_at,
        is_edit,
    }
}

fn member_join_to_moderator(
    simplex_::MemberJoin {
        group,
        member_id,
        display_name,
        full_name,
        timestamp,
    }: simplex_::MemberJoin,
) -> moderator_::MemberJoin {
    moderator_::MemberJoin {
        group: messenger_group_to_moderator(group),
        member_id,
        display_name,
        full_name,
        timestamp,
    }
}

fn message_attachment_to_moderator(
    value: simplex_::MessageAttachment,
) -> moderator_::MessageAttachment {
    match value {
        simplex_::MessageAttachment::Image => moderator_::MessageAttachment::Image,
        simplex_::MessageAttachment::Video => moderator_::MessageAttachment::Video,
        simplex_::MessageAttachment::Voice => moderator_::MessageAttachment::Voice,
        simplex_::MessageAttachment::File => moderator_::MessageAttachment::File,
    }
}

fn messenger_group_to_moderator(
    simplex_::MessengerGroup { id, name }: simplex_::MessengerGroup,
) -> moderator_::MessengerGroup {
    moderator_::MessengerGroup { id, name }
}

fn optional_message_attachment_to_moderator(
    value: Option<simplex_::MessageAttachment>,
) -> Option<moderator_::MessageAttachment> {
    value.map(message_attachment_to_moderator)
}
