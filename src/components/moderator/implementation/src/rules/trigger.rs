//! What makes the bot check a rule, and what each trigger takes.
//!
//! A trigger is not a leaf: each one is driven by its own event (a method of
//! `ModerationEngine`), checks its own subject and is told to the owner in its
//! own words, so adding one is never a module and a registry line. What it
//! owns here is its module: the subject its rules are checked on, and the
//! lists of the conditions and actions it takes, from the leaves in
//! `moderation_condition/` and `moderation_action/`. A leaf belongs to no
//! trigger and to as many as list it; one a trigger lists must be checkable on
//! that trigger's subject, or the code does not compile.

pub use crate::ports::Trigger;

#[cfg(test)]
mod tests;

use crate::model::Err;

pub mod member_joined;
pub mod message_posted;

#[cfg(test)]
pub(crate) trait TriggerRules: Sized {
    /// The name used in the group's JSON and in the database.
    fn name(self) -> &'static str;

    /// The trigger whose [`Self::name`] is `name`, if any.
    fn from_name(name: &str) -> Option<Self>;
}

#[cfg(test)]
impl TriggerRules for Trigger {
    fn name(self) -> &'static str {
        match self {
            Self::MessagePosted => "message_posted",
            Self::MemberJoined => "member_joined",
        }
    }

    fn from_name(name: &str) -> Option<Self> {
        [Self::MessagePosted, Self::MemberJoined]
            .into_iter()
            .find(|trigger| trigger.name() == name)
    }
}

/// The refusal for a condition or an action, by its `title` as the editor
/// shows it, in a rule whose `trigger` does not take it (US-C2): `'Moderate the
/// message' does not work in a rule for when someone joins.`
pub(in crate::rules) fn not_taken(title: &str, trigger: Trigger) -> Err {
    let when = match trigger {
        Trigger::MessagePosted => "sends a message",
        Trigger::MemberJoined => "joins",
    };
    format!("'{title}' does not work in a rule for when someone {when}.").into()
}
