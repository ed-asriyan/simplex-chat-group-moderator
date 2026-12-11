//! `activity`'s types as `moderator`'s: every field and variant moved to
//! the same-named one, so a field the two copies do not share fails to build.

use activity::ports as activity_;
use moderator::ports as moderator_;

fn message_attachment_to_moderator(
    value: activity_::MessageAttachment,
) -> moderator_::MessageAttachment {
    match value {
        activity_::MessageAttachment::Image => moderator_::MessageAttachment::Image,
        activity_::MessageAttachment::Video => moderator_::MessageAttachment::Video,
        activity_::MessageAttachment::Voice => moderator_::MessageAttachment::Voice,
        activity_::MessageAttachment::File => moderator_::MessageAttachment::File,
    }
}

fn optional_message_attachment_to_moderator(
    value: Option<activity_::MessageAttachment>,
) -> Option<moderator_::MessageAttachment> {
    value.map(message_attachment_to_moderator)
}

pub fn recent_group_message_list_to_moderator(
    values: Vec<activity_::RecentGroupMessage>,
) -> Vec<moderator_::RecentGroupMessage> {
    values
        .into_iter()
        .map(recent_group_message_to_moderator)
        .collect()
}

fn recent_group_message_to_moderator(
    activity_::RecentGroupMessage {
        message_id,
        author_id,
        author_name,
        text,
        attachment,
        timestamp,
    }: activity_::RecentGroupMessage,
) -> moderator_::RecentGroupMessage {
    moderator_::RecentGroupMessage {
        message_id,
        author_id,
        author_name,
        text,
        attachment: optional_message_attachment_to_moderator(attachment),
        timestamp,
    }
}
