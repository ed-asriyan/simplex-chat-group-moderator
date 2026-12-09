//! Rules for the tests, as an owner writes them.

use crate::types::{ModerationAction, ModerationCondition, RuleDraft, Trigger};

pub fn message_rule(actions: Vec<ModerationAction>, condition: ModerationCondition) -> RuleDraft {
    RuleDraft {
        name: None,
        trigger: Trigger::MessagePosted,
        enabled: true,
        notify: true,
        condition: Some(condition),
        actions,
    }
}

pub fn join_rule(
    actions: Vec<ModerationAction>,
    condition: Option<ModerationCondition>,
) -> RuleDraft {
    RuleDraft {
        name: None,
        trigger: Trigger::MemberJoined,
        enabled: true,
        notify: true,
        condition,
        actions,
    }
}

pub fn named(mut rule: RuleDraft, name: &str, on: bool) -> RuleDraft {
    rule.name = Some(name.to_string());
    rule.enabled = on;
    rule.notify = on;
    rule
}

pub fn switched(mut rule: RuleDraft, enabled: bool, notify: bool) -> RuleDraft {
    rule.enabled = enabled;
    rule.notify = notify;
    rule
}
