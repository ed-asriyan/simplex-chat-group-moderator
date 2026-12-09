//! `moderator`'s types as `bot_dm`'s: every field and variant moved to
//! the same-named one, so a field the two copies do not share fails to build.

use bot_dm::ports as bot_dm_;
use moderator::ports as moderator_;

pub fn group_summary_list_to_bot_dm(
    values: Vec<moderator_::GroupSummary>,
) -> Vec<bot_dm_::GroupSummary> {
    values.into_iter().map(group_summary_to_bot_dm).collect()
}

pub fn group_summary_to_bot_dm(
    moderator_::GroupSummary { id, name }: moderator_::GroupSummary,
) -> bot_dm_::GroupSummary {
    bot_dm_::GroupSummary { id, name }
}

fn kick_author_to_bot_dm(
    moderator_::KickAuthor {
        delete_all_messages,
    }: moderator_::KickAuthor,
) -> bot_dm_::KickAuthor {
    bot_dm_::KickAuthor {
        delete_all_messages,
    }
}

fn moderate_message_to_bot_dm(
    moderator_::ModerateMessage {}: moderator_::ModerateMessage,
) -> bot_dm_::ModerateMessage {
    bot_dm_::ModerateMessage {}
}

fn moderation_action_list_to_bot_dm(
    values: Vec<moderator_::ModerationAction>,
) -> Vec<bot_dm_::ModerationAction> {
    values
        .into_iter()
        .map(moderation_action_to_bot_dm)
        .collect()
}

fn moderation_action_to_bot_dm(value: moderator_::ModerationAction) -> bot_dm_::ModerationAction {
    match value {
        moderator_::ModerationAction::SendMemberMessage(value) => {
            bot_dm_::ModerationAction::SendMemberMessage(send_member_message_to_bot_dm(value))
        }
        moderator_::ModerationAction::ModerateMessage(value) => {
            bot_dm_::ModerationAction::ModerateMessage(moderate_message_to_bot_dm(value))
        }
        moderator_::ModerationAction::SetAuthorObserver(value) => {
            bot_dm_::ModerationAction::SetAuthorObserver(set_author_observer_to_bot_dm(value))
        }
        moderator_::ModerationAction::KickAuthor(value) => {
            bot_dm_::ModerationAction::KickAuthor(kick_author_to_bot_dm(value))
        }
    }
}

pub fn moderation_report_to_bot_dm(
    moderator_::ModerationReport {
        event,
        member_name,
        performed,
        would_perform,
        reasons,
    }: moderator_::ModerationReport,
) -> bot_dm_::ModerationReport {
    bot_dm_::ModerationReport {
        event: trigger_event_to_bot_dm(event),
        member_name,
        performed: moderation_action_list_to_bot_dm(performed),
        would_perform: moderation_action_list_to_bot_dm(would_perform),
        reasons: rule_reason_list_to_bot_dm(reasons),
    }
}

fn rule_reason_list_to_bot_dm(values: Vec<moderator_::RuleReason>) -> Vec<bot_dm_::RuleReason> {
    values.into_iter().map(rule_reason_to_bot_dm).collect()
}

fn rule_reason_to_bot_dm(
    moderator_::RuleReason {
        rule_name,
        reason,
        actions_on,
    }: moderator_::RuleReason,
) -> bot_dm_::RuleReason {
    bot_dm_::RuleReason {
        rule_name,
        reason,
        actions_on,
    }
}

fn send_member_message_to_bot_dm(
    moderator_::SendMemberMessage { text }: moderator_::SendMemberMessage,
) -> bot_dm_::SendMemberMessage {
    bot_dm_::SendMemberMessage { text }
}

fn set_author_observer_to_bot_dm(
    moderator_::SetAuthorObserver { duration_minutes }: moderator_::SetAuthorObserver,
) -> bot_dm_::SetAuthorObserver {
    bot_dm_::SetAuthorObserver { duration_minutes }
}

fn trigger_event_to_bot_dm(value: moderator_::TriggerEvent) -> bot_dm_::TriggerEvent {
    match value {
        moderator_::TriggerEvent::MessagePosted { message } => {
            bot_dm_::TriggerEvent::MessagePosted { message }
        }
        moderator_::TriggerEvent::MemberJoined => bot_dm_::TriggerEvent::MemberJoined,
    }
}
