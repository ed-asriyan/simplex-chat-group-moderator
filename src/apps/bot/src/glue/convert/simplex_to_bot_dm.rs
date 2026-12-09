//! `simplex`'s types as `bot_dm`'s: every field and variant moved to
//! the same-named one, so a field the two copies do not share fails to build.

use bot_dm::ports as bot_dm_;
use simplex::ports as simplex_;

pub fn direct_event_to_bot_dm(value: simplex_::DirectEvent) -> bot_dm_::Event {
    match value {
        simplex_::DirectEvent::Message { user_id, message } => bot_dm_::Event::Message {
            user_id,
            message: message_to_bot_dm(message),
        },
        simplex_::DirectEvent::GroupInvitation {
            user_id,
            invitation,
        } => bot_dm_::Event::GroupInvitation {
            user_id,
            invitation: group_invitation_to_bot_dm(invitation),
        },
    }
}

fn group_invitation_to_bot_dm(
    simplex_::GroupInvitation {
        group_id,
        group_name,
        is_moderator_or_higher,
    }: simplex_::GroupInvitation,
) -> bot_dm_::GroupInvitation {
    bot_dm_::GroupInvitation {
        group_id,
        group_name,
        is_moderator_or_higher,
    }
}

fn message_to_bot_dm(
    simplex_::Message {
        text,
        reply_to_message,
    }: simplex_::Message,
) -> bot_dm_::Message {
    bot_dm_::Message {
        text,
        reply_to_message,
    }
}
