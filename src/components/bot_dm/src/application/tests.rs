//! The texts' pure parts: how a notification names what was done, or what
//! would have been, and how it quotes a message. [US-D2, US-D4, US-F2, US-F3]

use super::{describe_actions, quote};
use crate::model::{
    KickAuthor, ModerationAction, SetAuthorObserver,
};
use crate::ports::{ModerateMessage, SendMemberMessage};

const KICK: ModerationAction = ModerationAction::KickAuthor(KickAuthor {
    delete_all_messages: false,
});
const KICK_ALL: ModerationAction = ModerationAction::KickAuthor(KickAuthor {
    delete_all_messages: true,
});
const SEND: ModerationAction = ModerationAction::SendMemberMessage(SendMemberMessage {
    text: String::new(),
});

// US-D2, US-F2, US-F3
#[test]
fn test_describes_a_single_action() {
    assert_eq!(
        describe_actions(
            &[ModerationAction::ModerateMessage(ModerateMessage {})],
            false
        ),
        "🛡 I moderated the message"
    );
    assert_eq!(
        describe_actions(
            &[ModerationAction::SetAuthorObserver(SetAuthorObserver {
                duration_minutes: 0
            })],
            false
        ),
        "🛡 I set the member as observer"
    );
    assert_eq!(describe_actions(&[KICK], false), "🛡 I kicked the member");
    assert_eq!(
        describe_actions(&[KICK_ALL], false),
        "🛡 I kicked the member and deleted all their messages"
    );
}

// US-D2
#[test]
fn test_describes_several_actions_as_one_sentence() {
    assert_eq!(
        describe_actions(
            &[ModerationAction::ModerateMessage(ModerateMessage {}), KICK],
            false
        ),
        "🛡 I moderated the message and kicked the member"
    );
    assert_eq!(
        describe_actions(
            &[
                ModerationAction::SetAuthorObserver(SetAuthorObserver {
                    duration_minutes: 0
                }),
                ModerationAction::ModerateMessage(ModerateMessage {}),
                KICK
            ],
            false
        ),
        "🛡 I set the member as observer, moderated the message and kicked the member"
    );
}

// US-D4
#[test]
fn test_what_would_have_happened_is_told_in_the_conditional() {
    assert_eq!(
        describe_actions(
            &[ModerationAction::ModerateMessage(ModerateMessage {}), KICK],
            true
        ),
        "🛡 I would moderate the message and kick the member"
    );
    assert_eq!(
        describe_actions(&[KICK_ALL], true),
        "🛡 I would kick the member and delete all their messages"
    );
}

// US-D2, US-F2
#[test]
fn test_describes_a_timed_observer_restriction() {
    assert_eq!(
        describe_actions(
            &[ModerationAction::SetAuthorObserver(SetAuthorObserver {
                duration_minutes: 30
            })],
            false
        ),
        "🛡 I set the member as observer for 30 minutes"
    );
    assert_eq!(
        describe_actions(
            &[ModerationAction::SetAuthorObserver(SetAuthorObserver {
                duration_minutes: 1
            })],
            true
        ),
        "🛡 I would set the member as observer for 1 minute"
    );
}

#[test]
fn test_quote_keeps_every_line_inside_the_quote() {
    assert_eq!(quote("one line"), "> one line");
    assert_eq!(
        quote("first\n\n# not a heading\nlast"),
        "> first  \n>\n> # not a heading  \n> last"
    );
}

// US-D2, US-F6: the bot names that it messaged the member privately, in the order it
// carried the actions out: the message to the member first.
#[test]
fn test_names_the_message_to_the_member_as_sent() {
    assert_eq!(
        describe_actions(&[SEND], false),
        "🛡 I messaged the member privately"
    );
    assert_eq!(
        describe_actions(
            &[SEND, ModerationAction::ModerateMessage(ModerateMessage {})],
            false
        ),
        "🛡 I messaged the member privately and moderated the message"
    );
    assert_eq!(
        describe_actions(
            &[
                SEND,
                ModerationAction::SetAuthorObserver(SetAuthorObserver {
                    duration_minutes: 10
                }),
                ModerationAction::ModerateMessage(ModerateMessage {}),
                KICK
            ],
            false
        ),
        "🛡 I messaged the member privately, set the member as observer for 10 minutes, moderated the message and kicked the member"
    );
}

// US-D4: what would have been done is told in the conditional.
#[test]
fn test_names_the_message_to_the_member_in_the_conditional() {
    assert_eq!(
        describe_actions(&[SEND], true),
        "🛡 I would message the member privately"
    );
    assert_eq!(
        describe_actions(&[SEND, KICK_ALL], true),
        "🛡 I would message the member privately and kick the member and delete all their messages"
    );
}
