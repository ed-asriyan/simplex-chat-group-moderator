//! `moderator`'s types as `ai`'s: every field and variant moved to
//! the same-named one, so a field the two copies do not share fails to build.

use ai::ports as ai_;
use moderator::ports as moderator_;

pub fn api_retry_to_ai(
    moderator_::ApiRetry {
        max_attempts,
        retry_delay_seconds,
    }: moderator_::ApiRetry,
) -> ai_::ApiRetry {
    ai_::ApiRetry {
        max_attempts,
        retry_delay_seconds,
    }
}

pub fn instruction_context_message_list_to_ai(
    values: Vec<moderator_::InstructionContextMessage>,
) -> Vec<ai_::InstructionContextMessage> {
    values
        .into_iter()
        .map(instruction_context_message_to_ai)
        .collect()
}

fn instruction_context_message_to_ai(
    moderator_::InstructionContextMessage {
        author_name,
        text,
        attachment,
    }: moderator_::InstructionContextMessage,
) -> ai_::InstructionContextMessage {
    ai_::InstructionContextMessage {
        author_name,
        text,
        attachment: optional_message_attachment_to_ai(attachment),
    }
}

fn message_attachment_to_ai(value: moderator_::MessageAttachment) -> ai_::MessageAttachment {
    match value {
        moderator_::MessageAttachment::Image => ai_::MessageAttachment::Image,
        moderator_::MessageAttachment::Video => ai_::MessageAttachment::Video,
        moderator_::MessageAttachment::Voice => ai_::MessageAttachment::Voice,
        moderator_::MessageAttachment::File => ai_::MessageAttachment::File,
    }
}

fn optional_message_attachment_to_ai(
    value: Option<moderator_::MessageAttachment>,
) -> Option<ai_::MessageAttachment> {
    value.map(message_attachment_to_ai)
}
