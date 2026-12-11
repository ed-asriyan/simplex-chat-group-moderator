//! `moderator`'s types as `activity`'s: every field and variant moved to
//! the same-named one, so a field the two copies do not share fails to build.

use activity::ports as activity_;
use moderator::ports as moderator_;

fn message_attachment_to_activity(
    value: moderator_::MessageAttachment,
) -> activity_::MessageAttachment {
    match value {
        moderator_::MessageAttachment::Image => activity_::MessageAttachment::Image,
        moderator_::MessageAttachment::Video => activity_::MessageAttachment::Video,
        moderator_::MessageAttachment::Voice => activity_::MessageAttachment::Voice,
        moderator_::MessageAttachment::File => activity_::MessageAttachment::File,
    }
}

fn optional_message_attachment_to_activity(
    value: Option<moderator_::MessageAttachment>,
) -> Option<activity_::MessageAttachment> {
    value.map(message_attachment_to_activity)
}

pub fn recent_group_message_to_activity(
    moderator_::RecentGroupMessage {
        message_id,
        author_id,
        author_name,
        text,
        attachment,
        timestamp,
    }: moderator_::RecentGroupMessage,
) -> activity_::RecentGroupMessage {
    activity_::RecentGroupMessage {
        message_id,
        author_id,
        author_name,
        text,
        attachment: optional_message_attachment_to_activity(attachment),
        timestamp,
    }
}
