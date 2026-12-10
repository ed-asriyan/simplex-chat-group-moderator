//! `bot_dm` through its port: what a person writes to the bot and what it
//! answers, the editor link it sends and reads, an invitation to a group, and
//! what it tells an owner about their group's rules. [US-A1, US-A2, US-B1,
//! US-B2, US-B4, US-B5, US-C1, US-D2, US-D4, US-D6, US-F2, US-G13]
#![allow(clippy::unwrap_used)]

use std::sync::{Arc, Mutex};

use async_trait::async_trait;
use bot_dm::ports::{
    Err, Event, GroupId, GroupInvitation, GroupSummary, Inbound, KickAuthor, Message,
    MessengerGroup, ModerateMessage, ModerationAction, ModerationReport, Outbound, RuleReason,
    SendMemberMessage, SetAuthorObserver, TriggerEvent, UserId,
};

type JoinError = Err;

/// The direct chat, as the tests fake it.
#[async_trait]
trait BotMessenger: Send + Sync {
    async fn send_dm(&self, user_id: &UserId, text: &str) -> Result<(), Err>;
}

/// The moderator's side, as the tests fake it.
#[async_trait]
trait GroupOperations: Send + Sync {
    async fn try_join_group(
        &self,
        user_id: UserId,
        group: &MessengerGroup,
    ) -> Result<GroupSummary, JoinError>;
    async fn get_groups(&self, user_id: UserId) -> Result<Vec<GroupSummary>, Err>;
    async fn set_config_json(
        &self,
        user_id: UserId,
        group_id: GroupId,
        json: &str,
    ) -> Result<(), Err>;
    async fn get_config_json(&self, user_id: UserId, group_id: GroupId) -> Result<String, Err>;
}

/// `bot_dm`'s `Outbound`, made of the two fakes.
struct Out {
    messenger: Arc<dyn BotMessenger>,
    groups: Arc<dyn GroupOperations>,
}

#[async_trait]
impl Outbound for Out {
    async fn send_dm(&self, user_id: UserId, text: String) -> Result<(), Err> {
        self.messenger.send_dm(&user_id, &text).await
    }

    async fn try_join_group(
        &self,
        owner_id: UserId,
        group: MessengerGroup,
    ) -> Result<GroupSummary, Err> {
        self.groups.try_join_group(owner_id, &group).await
    }

    async fn get_groups(&self, owner_id: UserId) -> Result<Vec<GroupSummary>, Err> {
        self.groups.get_groups(owner_id).await
    }

    async fn get_config_json(&self, owner_id: UserId, group_id: GroupId) -> Result<String, Err> {
        self.groups.get_config_json(owner_id, group_id).await
    }

    async fn set_config_json(
        &self,
        owner_id: UserId,
        group_id: GroupId,
        json: String,
    ) -> Result<(), Err> {
        self.groups.set_config_json(owner_id, group_id, &json).await
    }
}

/// `bot_dm` made by `bot_dm::new` on the fakes, the editor at `editor`.
struct App(Box<dyn Inbound>);

impl App {
    fn new(
        messenger: Arc<impl BotMessenger + 'static>,
        groups: Arc<impl GroupOperations + 'static>,
        editor: String,
    ) -> Self {
        Self(Box::new(bot_dm::new(Out { messenger, groups }, editor)))
    }

    async fn handle_dm(&self, user_id: UserId, message: Message) -> Result<(), Err> {
        self.0
            .handle_event(Event::Message { user_id, message })
            .await
    }

    async fn handle_group_invitation(
        &self,
        user_id: UserId,
        invitation: GroupInvitation,
    ) -> Result<(), Err> {
        self.0
            .handle_event(Event::GroupInvitation {
                user_id,
                invitation,
            })
            .await
    }

    async fn send_moderation_notification(
        &self,
        owner_id: UserId,
        group: &GroupSummary,
        report: &ModerationReport,
    ) -> Result<(), Err> {
        let group = GroupSummary {
            id: group.id,
            name: group.name.clone(),
        };
        self.0
            .send_moderation_notification(owner_id, group, report.clone())
            .await
    }
}

/// The editor link's compression: lz-string's, for a URI.
fn lz_compress(s: &str) -> String {
    let data: Vec<u16> = s.encode_utf16().collect();
    lz_str::compress_to_encoded_uri_component(&data)
}

const KICK: ModerationAction = ModerationAction::KickAuthor(KickAuthor {
    delete_all_messages: false,
});

const EDITOR: &str = "https://editor.example";
const CONFIG: &str = r#"{"mode":"dry","rules":[]}"#;

#[derive(Default)]
struct RecordingMessenger {
    sent: Mutex<Vec<String>>,
}

impl RecordingMessenger {
    fn sent(&self) -> Vec<String> {
        self.sent.lock().unwrap().clone()
    }
}

#[async_trait]
impl BotMessenger for RecordingMessenger {
    async fn send_dm(&self, _user_id: &UserId, text: &str) -> Result<(), Err> {
        self.sent.lock().unwrap().push(text.to_string());
        Ok(())
    }
}

/// One group, 5, whose configuration is [`CONFIG`]; remembers every
/// configuration it is handed.
#[derive(Default)]
struct OneGroup {
    saved: Mutex<Vec<(GroupId, String)>>,
}

#[async_trait]
impl GroupOperations for OneGroup {
    async fn try_join_group(
        &self,
        _user_id: UserId,
        _group: &MessengerGroup,
    ) -> Result<GroupSummary, JoinError> {
        Err("not in these tests".into())
    }

    async fn get_groups(&self, _user_id: UserId) -> Result<Vec<GroupSummary>, Err> {
        Ok(vec![GroupSummary {
            id: 5,
            name: "Test Group".to_string(),
        }])
    }

    async fn set_config_json(
        &self,
        _user_id: UserId,
        group_id: GroupId,
        json: &str,
    ) -> Result<(), Err> {
        self.saved
            .lock()
            .unwrap()
            .push((group_id, json.to_string()));
        Ok(())
    }

    async fn get_config_json(&self, _user_id: UserId, _group_id: GroupId) -> Result<String, Err> {
        Ok(CONFIG.to_string())
    }
}

async fn send(text: &str) -> (Vec<String>, Vec<(GroupId, String)>) {
    let messenger = Arc::new(RecordingMessenger::default());
    let groups = Arc::new(OneGroup::default());
    let app = App::new(messenger.clone(), groups.clone(), EDITOR.to_string());
    let message = Message {
        text: text.to_string(),
        reply_to_message: None,
    };
    app.handle_dm(1, message).await.unwrap();
    let saved = groups.saved.lock().unwrap().clone();
    (messenger.sent(), saved)
}

/// Counts join attempts; every attempt fails.
#[derive(Default)]
struct CountingJoins {
    attempts: Mutex<u32>,
}

#[async_trait]
impl GroupOperations for CountingJoins {
    async fn try_join_group(
        &self,
        _user_id: UserId,
        _group: &MessengerGroup,
    ) -> Result<GroupSummary, JoinError> {
        *self.attempts.lock().unwrap() += 1;
        Err("refused".into())
    }

    async fn get_groups(&self, _user_id: UserId) -> Result<Vec<GroupSummary>, Err> {
        Ok(vec![])
    }

    async fn set_config_json(&self, _: UserId, _: GroupId, _: &str) -> Result<(), Err> {
        Ok(())
    }

    async fn get_config_json(&self, _: UserId, _: GroupId) -> Result<String, Err> {
        Ok(CONFIG.to_string())
    }
}

async fn invite(is_moderator_or_higher: bool) -> (Vec<String>, u32) {
    let messenger = Arc::new(RecordingMessenger::default());
    let groups = Arc::new(CountingJoins::default());
    let app = App::new(messenger.clone(), groups.clone(), EDITOR.to_string());
    let invitation = GroupInvitation {
        group_id: 5,
        group_name: "Test Group".to_string(),
        is_moderator_or_higher,
    };
    app.handle_group_invitation(1, invitation).await.unwrap();
    let attempts = *groups.attempts.lock().unwrap();
    (messenger.sent(), attempts)
}

/// What the bot answers `text` with when the person owns no group, the editor
/// being at `editor`.
async fn send_without_groups(text: &str, editor: &str) -> Vec<String> {
    let messenger = Arc::new(RecordingMessenger::default());
    let app = App::new(
        messenger.clone(),
        Arc::new(CountingJoins::default()),
        editor.to_string(),
    );
    let message = Message {
        text: text.to_string(),
        reply_to_message: None,
    };
    app.handle_dm(1, message).await.unwrap();
    messenger.sent()
}

fn welcome(editor: &str) -> String {
    format!(
        "\
Hi! 👋 I'm a **moderation bot** for SimpleX groups. You set the rules, and I catch:

- 🚫 **Banned words**, even disguised like b@d_w0rd
- 🔗 **Links** to websites you don't allow
- 🌊 **Floods**: too many messages, walls of text
- 🚪 **Spammers joining**, by names that advertise
- 🤖 **Anything you can describe**, checked by AI with your own key

Then I 🗑 delete the message, 👁 make the member an observer, or 🚪 kick them.

### 🚀 Get started
Invite me to your group as **Moderator** to delete messages, **Admin** to also make members observers, or **Owner** to also kick them. Then send /groups to set up the rules.

### 👀 Not ready to invite me?
[Try the editor on a demo group]({editor}): see exactly what you would set up, without inviting me or giving me any role.

Send /help for the commands. My code is open [on GitHub](https://github.com/ed-asriyan/simplex-chat-group-moderator).
"
    )
}

/// A notification about a member's message the bot moderated, with unnamed
/// rules' reasons.
fn message_notification(performed: bool, message: &str, reasons: &[&str]) -> ModerationReport {
    ModerationReport {
        event: TriggerEvent::MessagePosted {
            message: message.to_string(),
        },
        member_name: "Bob".to_string(),
        performed: if performed {
            vec![ModerationAction::ModerateMessage(ModerateMessage {})]
        } else {
            vec![]
        },
        would_perform: if performed {
            vec![]
        } else {
            vec![ModerationAction::ModerateMessage(ModerateMessage {})]
        },
        reasons: reasons
            .iter()
            .map(|reason| RuleReason {
                rule_name: None,
                reason: reason.to_string(),
                actions_on: performed,
            })
            .collect(),
    }
}

// ---- the names of rules, and a join (US-D2, US-D6) ----

const ISSUE: &str = "https://github.com/ed-asriyan/simplex-chat-group-moderator/issues/new?template=moderation-rule-bug.yml";

async fn notified(notification: ModerationReport) -> String {
    let messenger = Arc::new(RecordingMessenger::default());
    let app = App::new(
        messenger.clone(),
        Arc::new(OneGroup::default()),
        EDITOR.to_string(),
    );
    let group = GroupSummary {
        id: 5,
        name: "Crypto Chat".to_string(),
    };
    app.send_moderation_notification(1, &group, &notification)
        .await
        .unwrap();
    let sent = messenger.sent();
    assert_eq!(sent.len(), 1);
    sent[0].clone()
}

fn reason(rule_name: Option<&str>, reason: &str) -> RuleReason {
    RuleReason {
        rule_name: rule_name.map(str::to_string),
        reason: reason.to_string(),
        actions_on: true,
    }
}

/// The reason of a rule whose actions are off.
fn reason_off(rule_name: Option<&str>, reason: &str) -> RuleReason {
    RuleReason {
        actions_on: false,
        ..self::reason(rule_name, reason)
    }
}

fn join_notification(
    performed: bool,
    actions: Vec<ModerationAction>,
    reasons: Vec<RuleReason>,
) -> ModerationReport {
    ModerationReport {
        event: TriggerEvent::MemberJoined,
        member_name: "Free Casino Bonus".to_string(),
        performed: if performed { actions.clone() } else { vec![] },
        would_perform: if performed { vec![] } else { actions },
        reasons,
    }
}

// ---- a message to the member (US-D2, US-D4, US-F6) ----

const SEND: ModerationAction = ModerationAction::SendMemberMessage(SendMemberMessage {
    text: String::new(),
});

#[tokio::test]
async fn test_a_sent_editor_link_saves_the_whole_config() {
    let link = format!(
        "[Settings]({EDITOR}#bot_id=5&config={})",
        lz_compress(CONFIG)
    );

    let (sent, saved) = send(&link).await;

    assert_eq!(saved, vec![(5, CONFIG.to_string())]);
    assert_eq!(sent, vec!["✅ Group settings updated."]);
}

#[tokio::test]
async fn test_a_link_without_a_config_saves_nothing() {
    let link = format!("{EDITOR}#bot_id=5&rules={}", lz_compress("[]"));

    let (sent, saved) = send(&link).await;

    assert!(saved.is_empty());
    assert_eq!(
        sent,
        vec!["Unknown command. Send /help to see what I can do."]
    );
}

#[tokio::test]
async fn test_the_mode_is_no_longer_a_command() {
    for command in ["/dry_on_5", "/dry_off_5", "/notify_on_5", "/notify_off_5"] {
        let (sent, saved) = send(command).await;

        assert!(saved.is_empty(), "{command}");
        assert_eq!(
            sent,
            vec!["Unknown command. Send /help to see what I can do."],
            "{command}"
        );
    }
}

// US-B4: the link carries the group's name and its whole configuration.
#[tokio::test]
async fn test_groups_links_the_whole_config() {
    let (sent, _) = send("/groups").await;

    assert_eq!(sent.len(), 1);
    let link = format!(
        "{EDITOR}#bot_id=5&group=Test%20Group&config={}",
        lz_compress(CONFIG)
    );
    assert!(sent[0].contains(&link), "{}", sent[0]);
}

// US-B4
#[tokio::test]
async fn test_groups_names_the_group_in_bold() {
    let (sent, _) = send("/groups").await;

    assert_eq!(sent.len(), 1);
    assert!(
        sent[0].starts_with("**Test Group**\n[View and Edit Settings]("),
        "{}",
        sent[0]
    );
}

#[tokio::test]
async fn test_an_invitation_below_moderator_is_not_joined() {
    let (sent, attempts) = invite(false).await;

    assert_eq!(attempts, 0);
    assert_eq!(sent.len(), 1);
    assert!(sent[0].contains("moderator"));
}

#[tokio::test]
async fn test_an_invitation_as_moderator_is_joined() {
    let (_, attempts) = invite(true).await;

    assert_eq!(attempts, 1);
}

// US-A1, US-A2: the welcome, its link opening the editor on a demo group.
#[tokio::test]
async fn test_start_sends_the_welcome_with_the_link_to_the_demo() {
    let sent = send_without_groups("/start", EDITOR).await;

    assert_eq!(sent, vec![welcome(EDITOR)]);
}

// US-A1: the demo link is the editor's address, however it is configured.
#[tokio::test]
async fn test_the_welcome_links_the_editor_address_without_a_trailing_slash() {
    let sent = send_without_groups("/start", "https://editor.example/").await;

    assert_eq!(sent, vec![welcome(EDITOR)]);
}

// US-A1: the welcome is the same to someone who owns a group.
#[tokio::test]
async fn test_start_sends_the_same_welcome_to_an_owner() {
    let (sent, _) = send("/start").await;

    assert_eq!(sent, vec![welcome(EDITOR)]);
}

// US-B5
#[tokio::test]
async fn test_groups_without_a_group_says_how_to_start_and_links_the_demo() {
    let sent = send_without_groups("/groups", EDITOR).await;

    assert_eq!(
        sent,
        vec![format!(
            "You don't have any groups yet. Invite me to your group as **moderator** or higher \
             to get started — /help explains how. Want to look around first? \
             [Try the editor on a demo group]({EDITOR})."
        )]
    );
}

// US-B5: the demo link has no trailing slash either.
#[tokio::test]
async fn test_groups_without_a_group_links_the_editor_address_without_a_trailing_slash() {
    let sent = send_without_groups("/groups", "https://editor.example/").await;

    assert!(sent[0].ends_with("[Try the editor on a demo group](https://editor.example)."));
}

// US-D2
#[tokio::test]
async fn test_a_notification_quotes_the_message_and_lists_the_reasons() {
    let messenger = Arc::new(RecordingMessenger::default());
    let app = App::new(
        messenger.clone(),
        Arc::new(OneGroup::default()),
        EDITOR.to_string(),
    );
    let group = GroupSummary {
        id: 5,
        name: "Test Group".to_string(),
    };

    app.send_moderation_notification(
        1,
        &group,
        &message_notification(
            true,
            "buy now\n- cheap",
            &["contains word: 'buy'", "has more than 1 lines"],
        ),
    )
    .await
    .unwrap();

    let sent = messenger.sent();
    assert_eq!(sent.len(), 1);
    assert!(
        sent[0].starts_with("🛡 I moderated the message in **Test Group**."),
        "{}",
        sent[0]
    );
    assert!(
        sent[0].contains("**The member:** Bob\n\n**The message:**\n> buy now  \n> - cheap\n\n"),
        "{}",
        sent[0]
    );
    assert!(
        sent[0].contains("**Reason:**\n- contains word: 'buy'\n- has more than 1 lines\n\n"),
        "{}",
        sent[0]
    );
}

// US-D2
#[tokio::test]
async fn test_a_notification_about_a_message_without_text_says_so() {
    let messenger = Arc::new(RecordingMessenger::default());
    let app = App::new(
        messenger.clone(),
        Arc::new(OneGroup::default()),
        EDITOR.to_string(),
    );
    let group = GroupSummary {
        id: 5,
        name: "Test Group".to_string(),
    };

    app.send_moderation_notification(
        1,
        &group,
        &message_notification(false, "", &["contains an image"]),
    )
    .await
    .unwrap();

    assert!(messenger.sent()[0].contains("**The message:**\n_(no text)_\n\n"));
}

// US-D2: a matched rule's name is in bold before what matched; a rule without a
// name gives what matched alone.
#[tokio::test]
async fn test_a_notification_names_the_rules_that_matched() {
    let text = notified(ModerationReport {
        event: TriggerEvent::MessagePosted {
            message: "Buy cheap followers at https://spam.example".to_string(),
        },
        member_name: "Bob".to_string(),
        performed: vec![
            ModerationAction::SetAuthorObserver(SetAuthorObserver {
                duration_minutes: 60,
            }),
            ModerationAction::ModerateMessage(ModerateMessage {}),
        ],
        would_perform: vec![],
        reasons: vec![
            reason(Some("Links from newcomers"), "spam.example"),
            reason(None, "contains word: 'buy'"),
        ],
    })
    .await;
    assert_eq!(
        text,
        format!(
            "🛡 I set the member as observer for 60 minutes and moderated the message in **Crypto Chat**.\n\n**The member:** Bob\n\n**The message:**\n> Buy cheap followers at https://spam.example\n\n**Reason:**\n- **Links from newcomers**: spam.example\n- contains word: 'buy'\n\nIf it's a false positive, please [file an issue]({ISSUE})."
        )
    );
}

// US-D2
#[tokio::test]
async fn test_a_message_notification_names_the_author_by_their_display_name() {
    let text = notified(ModerationReport {
        member_name: "Free Casino Bonus".to_string(),
        ..message_notification(true, "hi", &["contains word: 'hi'"])
    })
    .await;
    assert!(
        text.contains(
            "in **Crypto Chat**.\n\n**The member:** Free Casino Bonus\n\n**The message:**\n> hi\n\n"
        ),
        "{text}"
    );
}

// US-D2
#[tokio::test]
async fn test_the_member_comes_before_a_message_without_text() {
    let text = notified(message_notification(false, "", &["contains an image"])).await;
    assert!(
        text.contains("**The member:** Bob\n\n**The message:**\n_(no text)_\n\n"),
        "{text}"
    );
}

// US-D6
#[tokio::test]
async fn test_a_join_notification_says_who_joined_and_why() {
    let text = notified(join_notification(
        true,
        vec![ModerationAction::KickAuthor(KickAuthor {
            delete_all_messages: false,
        })],
        vec![reason(Some("Spam names"), "name contains word: 'casino'")],
    ))
    .await;
    assert_eq!(
        text,
        format!(
            "🛡 I kicked the member when they joined **Crypto Chat**.\n\n**The member:** Free Casino Bonus\n\n**Reason:**\n- **Spam names**: name contains word: 'casino'\n\nIf it's a false positive, please [file an issue]({ISSUE})."
        )
    );
}

// US-D6, US-D4: what a rule with its actions off would have done.
#[tokio::test]
async fn test_a_dry_join_notification_says_what_it_would_have_done() {
    let text = notified(join_notification(
        false,
        vec![ModerationAction::KickAuthor(KickAuthor {
            delete_all_messages: false,
        })],
        vec![reason(Some("Spam names"), "name contains word: 'casino'")],
    ))
    .await;
    assert!(
        text.starts_with("🛡 I would kick the member when they joined **Crypto Chat**.\n\n**The member:** Free Casino Bonus\n"),
        "{text}"
    );
}

// US-D6: the actions are named as in a message's notification.
#[tokio::test]
async fn test_a_join_notification_names_the_actions_as_a_messages_does() {
    let observer = notified(join_notification(
        true,
        vec![ModerationAction::SetAuthorObserver(SetAuthorObserver {
            duration_minutes: 60,
        })],
        vec![reason(Some("Quarantine newcomers"), "everyone who joins")],
    ))
    .await;
    assert!(
        observer.starts_with(
            "🛡 I set the member as observer for 60 minutes when they joined **Crypto Chat**."
        ),
        "{observer}"
    );
    assert!(
        observer.contains("- **Quarantine newcomers**: everyone who joins\n"),
        "{observer}"
    );

    let kick_all = notified(join_notification(
        true,
        vec![ModerationAction::KickAuthor(KickAuthor {
            delete_all_messages: true,
        })],
        vec![reason(None, "name links to spam.example")],
    ))
    .await;
    assert!(
        kick_all.starts_with(
            "🛡 I kicked the member and deleted all their messages when they joined **Crypto Chat**."
        ),
        "{kick_all}"
    );
    assert!(
        kick_all.contains("**Reason:**\n- name links to spam.example\n\n"),
        "{kick_all}"
    );
}

// US-D4: the reason line of a rule whose actions are off is marked after its
// name, or leads the line when the rule has none.
#[tokio::test]
async fn test_a_rule_whose_actions_are_off_is_marked_in_its_reason_line() {
    let text = notified(ModerationReport {
        event: TriggerEvent::MessagePosted {
            message: "spam".to_string(),
        },
        member_name: "Bob".to_string(),
        performed: vec![],
        would_perform: vec![ModerationAction::ModerateMessage(ModerateMessage {})],
        reasons: vec![
            reason_off(Some("Flood"), "author sent 12 messages in 1 min"),
            reason_off(None, "contains word: 'spam'"),
        ],
    })
    .await;
    assert_eq!(
        text,
        format!(
            "🛡 I would moderate the message in **Crypto Chat**.\n\n**The member:** Bob\n\n**The message:**\n> spam\n\n**Reason:**\n- **Flood** _(off)_: author sent 12 messages in 1 min\n- _(off)_ contains word: 'spam'\n\nIf it's a false positive, please [file an issue]({ISSUE})."
        )
    );
}

// US-D4, US-D4b: what was carried out is told first, then what rules with their
// actions off would also have carried out; the reasons of both are in the order
// of the rules.
#[tokio::test]
async fn test_a_message_that_rules_act_on_and_rules_only_tell_about_is_one_notification() {
    let text = notified(ModerationReport {
        event: TriggerEvent::MessagePosted {
            message: "spam".to_string(),
        },
        member_name: "Bob".to_string(),
        performed: vec![ModerationAction::ModerateMessage(ModerateMessage {})],
        would_perform: vec![KICK],
        reasons: vec![
            reason(Some("Banned words"), "contains word: 'spam'"),
            reason_off(Some("Trial kick"), "contains word: 'spam'"),
        ],
    })
    .await;
    assert_eq!(
        text,
        format!(
            "🛡 I moderated the message in **Crypto Chat**, and would also kick the member.\n\n**The member:** Bob\n\n**The message:**\n> spam\n\n**Reason:**\n- **Banned words**: contains word: 'spam'\n- **Trial kick** _(off)_: contains word: 'spam'\n\nIf it's a false positive, please [file an issue]({ISSUE})."
        )
    );
}

// US-D4, US-D6: a join told only about what would have been done marks the
// reason line of its rule too.
#[tokio::test]
async fn test_a_join_rule_whose_actions_are_off_is_marked_in_its_reason_line() {
    let text = notified(ModerationReport {
        event: TriggerEvent::MemberJoined,
        member_name: "Free Casino Bonus".to_string(),
        performed: vec![],
        would_perform: vec![KICK],
        reasons: vec![reason_off(
            Some("Spam names"),
            "name contains word: 'casino'",
        )],
    })
    .await;
    assert_eq!(
        text,
        format!(
            "🛡 I would kick the member when they joined **Crypto Chat**.\n\n**The member:** Free Casino Bonus\n\n**Reason:**\n- **Spam names** _(off)_: name contains word: 'casino'\n\nIf it's a false positive, please [file an issue]({ISSUE})."
        )
    );
}

// US-A3: /help explains the two switches every rule has, and has no mode of a group.
#[tokio::test]
async fn test_help_explains_each_rules_two_switches() {
    let sent = send_without_groups("/help", EDITOR).await;

    assert_eq!(sent.len(), 1);
    let help = &sent[0];
    assert!(
        help.contains(
            "### Each rule's switches\n\nEvery rule has two, set in the same editor (send /groups to get the link):\n\n- **Actions** — on, I carry out its actions; off, I still check it but do nothing in the group.\n- **Notifications** — on, I DM you every time it matches, with what I did or would have done; off, I never DM you about it.\n\n### Commands"
        ),
        "{help}"
    );
    assert!(!help.contains("### Modes"), "{help}");
    assert!(!help.contains("Dry"), "{help}");
}

// US-D2, US-F6: the owner is told that the member was sent a message, beside the
// rest, and the reason line names the rule.
#[tokio::test]
async fn test_a_notification_names_the_message_sent_to_the_member() {
    let text = notified(ModerationReport {
        event: TriggerEvent::MessagePosted {
            message: "cheap spam here".to_string(),
        },
        member_name: "Bob".to_string(),
        performed: vec![SEND, ModerationAction::ModerateMessage(ModerateMessage {})],
        would_perform: vec![],
        reasons: vec![reason(Some("Banned words"), "contains word: 'spam'")],
    })
    .await;
    assert_eq!(
        text,
        format!(
            "🛡 I messaged the member privately and moderated the message in **Crypto Chat**.\n\n**The member:** Bob\n\n**The message:**\n> cheap spam here\n\n**Reason:**\n- **Banned words**: contains word: 'spam'\n\nIf it's a false positive, please [file an issue]({ISSUE})."
        )
    );
}

// US-D4: a rule with its actions off tells what it would have sent.
#[tokio::test]
async fn test_a_notification_says_the_bot_would_send_the_member_a_message() {
    let text = notified(ModerationReport {
        event: TriggerEvent::MessagePosted {
            message: "spam".to_string(),
        },
        member_name: "Bob".to_string(),
        performed: vec![],
        would_perform: vec![SEND, ModerationAction::ModerateMessage(ModerateMessage {})],
        reasons: vec![reason_off(Some("Trial"), "contains word: 'spam'")],
    })
    .await;
    assert_eq!(
        text,
        format!(
            "🛡 I would message the member privately and moderate the message in **Crypto Chat**.\n\n**The member:** Bob\n\n**The message:**\n> spam\n\n**Reason:**\n- **Trial** _(off)_: contains word: 'spam'\n\nIf it's a false positive, please [file an issue]({ISSUE})."
        )
    );
}

// US-D4, US-D4b: what was done, then what would also have been: a message the bot would
// send reads like any other action it would carry out.
#[tokio::test]
async fn test_a_message_the_bot_would_also_send_follows_what_it_did() {
    let text = notified(ModerationReport {
        event: TriggerEvent::MessagePosted {
            message: "spam".to_string(),
        },
        member_name: "Bob".to_string(),
        performed: vec![ModerationAction::ModerateMessage(ModerateMessage {})],
        would_perform: vec![SEND],
        reasons: vec![
            reason(Some("Banned words"), "contains word: 'spam'"),
            reason_off(Some("Warn"), "contains word: 'spam'"),
        ],
    })
    .await;
    assert_eq!(
        text,
        format!(
            "🛡 I moderated the message in **Crypto Chat**, and would also message the member privately.\n\n**The member:** Bob\n\n**The message:**\n> spam\n\n**Reason:**\n- **Banned words**: contains word: 'spam'\n- **Warn** _(off)_: contains word: 'spam'\n\nIf it's a false positive, please [file an issue]({ISSUE})."
        )
    );
}
