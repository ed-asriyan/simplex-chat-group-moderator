use crate::model::{
    BotDmReceiver, BotMessenger, Err, GroupId, GroupInvitation, GroupOperations, KickAuthor,
    ModerationAction, ModerationNotificationReceiver, ModerationReport, RuleReason,
    SetAuthorObserver, TriggerEvent, UserId,
};
use crate::model::{GroupSummary, Message, MessengerGroup};
use async_trait::async_trait;
use std::sync::Arc;

#[cfg(test)]
mod tests;

fn lz_compress(s: &str) -> String {
    let data: Vec<u16> = s.encode_utf16().collect();
    lz_str::compress_to_encoded_uri_component(&data)
}
fn lz_decompress(s: &str) -> Option<String> {
    let data = lz_str::decompress_from_encoded_uri_component(s)?;
    String::from_utf16(&data).ok()
}

const MAX_MESSAGE_LENGTH: usize = 300;

// Written in SimpleX's Markdown. Once a message holds any block (a heading, a
// list, a quote), a single newline inside a paragraph renders as a space, so
// every line meant to stand on its own is a block or is set off by a blank line.
// Commands stay bare: the app makes a bare `/command` tappable, a code span would
// not be.
const HELP: &str = "\
### How to use this bot

1. Invite me to your group as:
   - **Moderator** — to delete violating messages.
   - **Admin** — to also set violators as observers.
   - **Owner** — to also kick violators out of the group.
2. Once I join, send /groups to list your groups and open the visual editor.
3. I watch the chat and everyone who joins, and act according to your rules.

To stop me moderating a group, just remove me from it.

### Each rule's switches

Every rule has two, set in the same editor (send /groups to get the link):

- **Actions** — on, I carry out its actions; off, I still check it but do nothing in the group.
- **Notifications** — on, I DM you every time it matches, with what I did or would have done; off, I never DM you about it.

### Commands

- /start — show the welcome guide.
- /help — show this guide.
- /groups — list and manage the groups I moderate for you.
- /source — view my source code.
- /issue — report a bug or unexpected moderation.
- /feature — request a new moderation rule type or feature.
";

const ISSUE_URL: &str = "https://github.com/ed-asriyan/simplex-chat-group-moderator/issues/new?template=moderation-rule-bug.yml";

const FEATURE_REQUEST_URL: &str = "https://github.com/ed-asriyan/simplex-chat-group-moderator/issues/new?template=feature-request.yml";

const SOURCE_URL: &str = "https://github.com/ed-asriyan/simplex-chat-group-moderator";

/// The welcome (US-A1). It links the editor's address itself, with no group
/// in it: the editor opens on a demo, so a person can see what they would set
/// up before inviting the bot with a role.
fn welcome(editor_base_url: &str) -> String {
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
{demo}: see exactly what you would set up, without inviting me or giving me any role.

Send /help for the commands. My code is open [on GitHub]({SOURCE_URL}).
",
        demo = demo_link(editor_base_url)
    )
}

fn demo_link(editor_base_url: &str) -> String {
    format!(
        "[Try the editor on a demo group]({})",
        editor_base_url.trim_end_matches('/')
    )
}

pub struct BotDmApplication {
    messenger: Arc<dyn BotMessenger>,
    group_operator: Arc<dyn GroupOperations>,
    webeditor_base_url: String,
}

impl BotDmApplication {
    pub fn new(
        messenger: Arc<dyn BotMessenger>,
        group_operator: Arc<dyn GroupOperations>,
        webeditor_base_url: String,
    ) -> Self {
        Self {
            messenger,
            group_operator,
            webeditor_base_url,
        }
    }
}

enum ParsedDm {
    Start,
    Help,
    SetConfig {
        group_id: GroupId,
        compressed: String,
    },
    GetGroups,
    Source,
    Issue,
    Feature,
    Unknown,
}

fn parse(message: &Message, base_url: &str) -> ParsedDm {
    let text = message.text.trim();
    let base = base_url.trim_end_matches('/');

    // Find the editor URL anywhere in the message (bare URL or inside a markdown link)
    if let Some(pos) = text.find(base) {
        let rest = &text[pos..];
        let end = rest
            .find(|c: char| c.is_whitespace() || c == ')')
            .unwrap_or(rest.len());
        let url = &rest[..end];
        if let Some(fragment) = url.split_once('#').map(|(_, f)| f) {
            let mut bot_id: Option<GroupId> = None;
            let mut config: Option<String> = None;
            for param in fragment.split('&') {
                if let Some(v) = param.strip_prefix("bot_id=") {
                    bot_id = v.parse().ok();
                } else if let Some(v) = param.strip_prefix("config=") {
                    config = Some(v.to_string());
                }
            }
            if let (Some(group_id), Some(compressed)) = (bot_id, config) {
                return ParsedDm::SetConfig {
                    group_id,
                    compressed,
                };
            }
        }
    }

    if text.is_empty() {
        return ParsedDm::Unknown;
    }
    match text {
        "/start" => ParsedDm::Start,
        "/help" => ParsedDm::Help,
        "/source" => ParsedDm::Source,
        "/issue" => ParsedDm::Issue,
        "/feature" => ParsedDm::Feature,
        "/groups" => ParsedDm::GetGroups,
        _ => ParsedDm::Unknown,
    }
}

fn render_group(group: &GroupSummary, editor_url: &str) -> String {
    format!(
        "**{}**\n[View and Edit Settings]({})",
        group.name, editor_url
    )
}

/// `text` as a Markdown block quote, its line breaks kept: inside a quote a
/// plain newline renders as a space, so every line but the last ends in the two
/// spaces that make it a hard break. A quote's content is parsed inline only, so
/// nothing in `text` can open a block that runs past the quote.
fn quote(text: &str) -> String {
    let lines: Vec<&str> = text.lines().collect();
    lines
        .iter()
        .enumerate()
        .map(|(i, line)| {
            if line.trim().is_empty() {
                ">".to_owned()
            } else if i + 1 < lines.len() {
                format!("> {line}  ")
            } else {
                format!("> {line}")
            }
        })
        .collect::<Vec<_>>()
        .join("\n")
}

/// `encodeURIComponent`: everything but letters, digits and `-_.!~*'()` as `%XX`
/// of its UTF-8 bytes.
fn percent_encode(text: &str) -> String {
    let mut out = String::new();
    for byte in text.bytes() {
        if byte.is_ascii_alphanumeric() || b"-_.!~*'()".contains(&byte) {
            out.push(byte as char);
        } else {
            out.push_str(&format!("%{byte:02X}"));
        }
    }
    out
}

impl BotDmApplication {
    /// The editor link for a group (US-B4): its id, its name as it is now and
    /// its whole configuration, compressed into the hash. The name is
    /// percent-encoded as the editor's `encodeURIComponent` reads it back.
    async fn editor_url(&self, user_id: UserId, group: &GroupSummary) -> Result<String, Err> {
        let json = self
            .group_operator
            .get_config_json(user_id, group.id)
            .await?;
        Ok(format!(
            "{}#bot_id={}&group={}&config={}",
            self.webeditor_base_url.trim_end_matches('/'),
            group.id,
            percent_encode(&group.name),
            lz_compress(&json)
        ))
    }
}

#[async_trait]
impl BotDmReceiver for BotDmApplication {
    async fn handle_dm(&self, user_id: UserId, message: &Message) -> Result<(), Err> {
        match parse(message, &self.webeditor_base_url) {
            ParsedDm::Start => {
                self.messenger
                    .send_dm(&user_id, &welcome(&self.webeditor_base_url))
                    .await?;
            }
            ParsedDm::Help => {
                self.messenger.send_dm(&user_id, HELP).await?;
            }
            ParsedDm::SetConfig {
                group_id,
                compressed,
            } => {
                let result = match lz_decompress(&compressed) {
                    Some(json) => {
                        self.group_operator
                            .set_config_json(user_id, group_id, &json)
                            .await
                    }
                    None => Err("Could not decompress the settings from the URL. \
                        Open the editor link again, make your changes, \
                        and send back the updated URL."
                        .into()),
                };
                match result {
                    Ok(()) => {
                        self.messenger
                            .send_dm(&user_id, "✅ Group settings updated.")
                            .await?;
                    }
                    Err(e) => {
                        let text = format!(
                            "❌ **Failed to update group settings:**\n\n{}",
                            quote(&e.to_string())
                        );
                        self.messenger.send_dm(&user_id, &text).await?;
                    }
                }
            }

            ParsedDm::GetGroups => {
                let groups = self.group_operator.get_groups(user_id).await?;
                if groups.is_empty() {
                    let text = format!(
                        "You don't have any groups yet. Invite me to your group as **moderator** \
                        or higher to get started — /help explains how. \
                        Want to look around first? {}.",
                        demo_link(&self.webeditor_base_url)
                    );
                    self.messenger.send_dm(&user_id, &text).await?;
                } else {
                    for group in &groups {
                        let editor_url = self.editor_url(user_id, group).await?;
                        self.messenger
                            .send_dm(&user_id, &render_group(group, &editor_url))
                            .await?;
                    }
                }
            }
            ParsedDm::Source => {
                let message = format!("My source code is [on GitHub]({SOURCE_URL}).");
                self.messenger.send_dm(&user_id, &message).await?;
            }
            ParsedDm::Issue => {
                let message = format!(
                    "🐞 Please report bugs and unexpected moderation [on GitHub]({}).",
                    ISSUE_URL
                );
                self.messenger.send_dm(&user_id, &message).await?;
            }
            ParsedDm::Feature => {
                let message = format!(
                    "💡 Please request new moderation rule types and features [on GitHub]({}).",
                    FEATURE_REQUEST_URL
                );
                self.messenger.send_dm(&user_id, &message).await?;
            }
            ParsedDm::Unknown => {
                self.messenger
                    .send_dm(
                        &user_id,
                        "Unknown command. Send /help to see what I can do.",
                    )
                    .await?;
            }
        }
        Ok(())
    }

    async fn handle_group_invitation(
        &self,
        user_id: UserId,
        invitation: &GroupInvitation,
    ) -> Result<(), Err> {
        if !invitation.is_moderator_or_higher {
            self.messenger
                .send_dm(
                    &user_id,
                    "❌ I can't join this group: I need the **moderator** role or higher to delete \
                    messages. Invite me again with that role.",
                )
                .await?;
            return Ok(());
        }
        match self
            .group_operator
            .try_join_group(
                user_id,
                &MessengerGroup {
                    id: invitation.group_id,
                    name: invitation.group_name.clone(),
                },
            )
            .await
        {
            Ok(group) => {
                self.messenger
                    .send_dm(
                        &user_id,
                        "✅ I joined the group. Open the editor below to set up its rules.",
                    )
                    .await?;
                let editor_url = self.editor_url(user_id, &group).await?;
                self.messenger
                    .send_dm(&user_id, &render_group(&group, &editor_url))
                    .await?;
            }
            Err(_) => {
                self.messenger
                    .send_dm(
                        &user_id,
                        "❌ I couldn't join the group. Check that the invitation is still valid and send it again.",
                    )
                    .await?;
            }
        }
        Ok(())
    }
}

/// Renders the actions the moderator performed (or, with `dry_mode`, would
/// have performed) as one sentence, e.g. "🛡 I moderated the message and kicked
/// the author".
///
/// The actions arrive already merged and in execution order, so the phrases are
/// joined in the order they are given. `dry_mode` only switches the tense.
fn describe_actions(actions: &[ModerationAction], dry_mode: bool) -> String {
    let joined = action_phrases(actions, dry_mode);
    if dry_mode {
        format!("🛡 I would {joined}")
    } else {
        format!("🛡 I {joined}")
    }
}

/// The actions as phrases joined by commas and a last `and`, in the past tense
/// or, with `dry_mode`, in the infinitive.
fn action_phrases(actions: &[ModerationAction], dry_mode: bool) -> String {
    let phrases: Vec<String> = actions
        .iter()
        .map(|action| match (action, dry_mode) {
            (ModerationAction::SendMemberMessage(_), false) => {
                "messaged the member privately".to_owned()
            }
            (ModerationAction::SendMemberMessage(_), true) => {
                "message the member privately".to_owned()
            }
            (ModerationAction::ModerateMessage(_), false) => "moderated the message".to_owned(),
            (ModerationAction::ModerateMessage(_), true) => "moderate the message".to_owned(),
            // "set" reads the same in both tenses.
            (
                ModerationAction::SetAuthorObserver(SetAuthorObserver {
                    duration_minutes: 0,
                }),
                _,
            ) => "set the member as observer".to_owned(),
            (
                ModerationAction::SetAuthorObserver(SetAuthorObserver {
                    duration_minutes: 1,
                }),
                _,
            ) => "set the member as observer for 1 minute".to_owned(),
            (ModerationAction::SetAuthorObserver(SetAuthorObserver { duration_minutes }), _) => {
                format!("set the member as observer for {duration_minutes} minutes")
            }
            (
                ModerationAction::KickAuthor(KickAuthor {
                    delete_all_messages: false,
                }),
                false,
            ) => "kicked the member".to_owned(),
            (
                ModerationAction::KickAuthor(KickAuthor {
                    delete_all_messages: false,
                }),
                true,
            ) => "kick the member".to_owned(),
            (
                ModerationAction::KickAuthor(KickAuthor {
                    delete_all_messages: true,
                }),
                false,
            ) => "kicked the member and deleted all their messages".to_owned(),
            (
                ModerationAction::KickAuthor(KickAuthor {
                    delete_all_messages: true,
                }),
                true,
            ) => "kick the member and delete all their messages".to_owned(),
        })
        .collect();

    // A match always carries at least one action, but saying so plainly beats
    // claiming something that did not happen if one ever arrives empty.
    match phrases.split_last() {
        None if dry_mode => "take no action".to_owned(),
        None => "took no action".to_owned(),
        Some((last, [])) => last.clone(),
        Some((last, rest)) => format!("{} and {}", rest.join(", "), last),
    }
}

/// The reason line of one matched rule: its name in bold, then what matched,
/// with the mark `_(off)_` after the name — or leading the line of a rule with
/// no name — when the rule's actions are off (US-D2, US-D4).
fn reason_line(reason: &RuleReason) -> String {
    match (&reason.rule_name, reason.actions_on) {
        (Some(name), true) => format!("- **{}**: {}", name, reason.reason),
        (Some(name), false) => format!("- **{}** _(off)_: {}", name, reason.reason),
        (None, true) => format!("- {}", reason.reason),
        (None, false) => format!("- _(off)_ {}", reason.reason),
    }
}

#[async_trait]
impl ModerationNotificationReceiver for BotDmApplication {
    async fn send_moderation_notification(
        &self,
        user_id: UserId,
        group: &GroupSummary,
        notification: &ModerationReport,
    ) -> Result<(), Err> {
        // What was carried out comes first; when something would also be done,
        // it follows after the place (US-D4): "🛡 I moderated the message in
        // **Crypto Chat**, and would also kick the member." With nothing carried
        // out the sentence is the conditional alone.
        let (actions_text, also) = if notification.performed.is_empty() {
            (
                describe_actions(&notification.would_perform, true),
                String::new(),
            )
        } else if notification.would_perform.is_empty() {
            (
                describe_actions(&notification.performed, false),
                String::new(),
            )
        } else {
            (
                describe_actions(&notification.performed, false),
                format!(
                    ", and would also {}",
                    action_phrases(&notification.would_perform, true)
                ),
            )
        };
        let reasons = notification
            .reasons
            .iter()
            .map(reason_line)
            .collect::<Vec<_>>()
            .join("\n");
        let text = match &notification.event {
            TriggerEvent::MessagePosted { message } => {
                let message = if message.chars().count() > MAX_MESSAGE_LENGTH {
                    format!(
                        "{}...",
                        message.chars().take(MAX_MESSAGE_LENGTH).collect::<String>()
                    )
                } else {
                    message.to_owned()
                };
                // Quoted, so the member's own text can neither pass for the
                // bot's nor break out of its place in the message.
                let message = if message.trim().is_empty() {
                    "_(no text)_".to_owned()
                } else {
                    quote(&message)
                };
                format!(
                    "{} in **{}**{}.\n\n**The member:** {}\n\n**The message:**\n{}\n\n**Reason:**\n{}\n\nIf it's a false positive, please [file an issue]({}).",
                    actions_text,
                    group.name,
                    also,
                    notification.member_name,
                    message,
                    reasons,
                    ISSUE_URL,
                )
            }
            TriggerEvent::MemberJoined => format!(
                "{} when they joined **{}**{}.\n\n**The member:** {}\n\n**Reason:**\n{}\n\nIf it's a false positive, please [file an issue]({}).",
                actions_text, group.name, also, notification.member_name, reasons, ISSUE_URL,
            ),
        };
        self.messenger.send_dm(&user_id, &text).await
    }
}
