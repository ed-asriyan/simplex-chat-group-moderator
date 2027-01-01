# User stories

The requirements baseline for the bot and its web editor. The design, the ports, the schema and the code are derived from this file; when they disagree, fix this file first and then the code.

This is a living document: it always describes the current intended behaviour, and stories are rewritten or removed as that changes. Story ids (`US-<epic><n>`) are what the code and its tests cite, so a change here that renumbers stories updates the references there in the same commit.

## Overview
A group owner adds the bot to their [SimpleX Chat](https://simplex.chat) group with the moderator role or higher. The bot then checks every message a member posts, and everyone who joins, against the group's **rules**, which the owner sets up in a visual **web editor** reached through a link the bot sends. A rule has a **name**, a **trigger** — *someone sends a message* or *someone joins* —, a **condition** (a message contains a listed word, a link outside a list, the author posts too fast, the person's name advertises a website, …, or any combination of them) and the **actions** to take when it matches (delete the message, make the member an observer, send them a private message, kick them). Each rule has two switches: *Actions*, whether the bot carries out its actions or only checks it, and *Notifications*, whether it tells the owner when the rule matches — so a rule can be tried out, telling the owner what it would do, before it acts, and turned off without being deleted.

## Roles
- **Person** — anyone who connects to the bot. A person who invites it to a group with the moderator role or higher is that group's owner.
- **Owner** — the person who invited the bot to a group. They configure it, and only they get its notifications. The owner of the group in the bot's sense need not be the group's owner in SimpleX.
- **Member** — anyone in the group whose SimpleX role is *member*. Only a member's messages in the group itself are checked, never what they write in its *chat with admins*, and only someone who joins as a member or an observer; a moderator's, an admin's and an owner's messages and joining never are, and an observer cannot write.

## Conventions
- The owner talks to the bot in a direct chat, in English. The bot writes in standard Markdown, as SimpleX renders it (`**bold**`, `_italic_`, never a single `*` for bold); a bare `/command` in its text is tappable.
- The examples use the owner Alice, her group **Crypto Chat** (the bot's id for it: 7), and the member Bob. The editor's address is `https://ed-asriyan.github.io/simplex-chat-group-moderator`; a link to it carries the group's id, name and settings after `#`, shown here as `#bot_id=7&group=Crypto%20Chat&config=…`.

## A. Talking to the bot
What anyone who connects to the bot gets from it in the direct chat.

### The welcome and the commands
- **US-A1.** As a person, when I connect to the bot, it sends me the welcome:

  ```text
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
  [Try the editor on a demo group](https://ed-asriyan.github.io/simplex-chat-group-moderator): see exactly what you would set up, without inviting me or giving me any role.

  Send /help for the commands. My code is open [on GitHub](https://github.com/ed-asriyan/simplex-chat-group-moderator).
  ```
- **US-A2.** As a person, when I send `/start`, I get the welcome of US-A1.
- **US-A3.** As a person, when I send `/help`, I get:

  ```text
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
  ```
- **US-A4.** As a person, when I send `/source`, I get `My source code is [on GitHub](https://github.com/ed-asriyan/simplex-chat-group-moderator).`
- **US-A5.** As a person, when I send `/issue`, I get `🐞 Please report bugs and unexpected moderation [on GitHub](https://github.com/ed-asriyan/simplex-chat-group-moderator/issues/new?template=moderation-rule-bug.yml).`, a form that asks which condition and action the report is about.
- **US-A6.** As a person, when I send `/feature`, I get `💡 Please request new moderation rule types and features [on GitHub](https://github.com/ed-asriyan/simplex-chat-group-moderator/issues/new?template=feature-request.yml).`
- **US-A7.** As a person, when I send anything else — another command, plain text, an empty message — I get `Unknown command. Send /help to see what I can do.`

## B. Groups
Adding the bot to a group, the groups it moderates for me, and removing it.

### Inviting the bot
- **US-B1.** As an owner, when I invite the bot to Crypto Chat with the moderator role or higher, it joins and I get two messages, `✅ I joined the group. Open the editor below to set up its rules.`, then the group's editor link (US-B4).

  I am the group's owner for the bot from then on. A new group has no rules.
- **US-B2.** As a person, when I invite the bot to a group with a role below moderator, it does not join, and I get `❌ I can't join this group: I need the **moderator** role or higher to delete messages. Invite me again with that role.`
- **US-B3.** As a person, when the bot cannot join a group I invited it to (the invitation expired, or the group is the bot's already), I get `❌ I couldn't join the group. Check that the invitation is still valid and send it again.`
### My groups
- **US-B4.** As an owner, when I send `/groups`, I get one message per group I own:

  ```text
  **Crypto Chat**
  [View and Edit Settings](https://ed-asriyan.github.io/simplex-chat-group-moderator#bot_id=7&group=Crypto%20Chat&config=…)
  ```

  The link carries the group's name and its whole current configuration — its rules with their switches, those turned off included —, so the editor opens on exactly what the bot has. The group's name is its current one: the bot takes it from every message posted there.
- **US-B5.** As a person who owns no group, when I send `/groups`, I get `You don't have any groups yet. Invite me to your group as **moderator** or higher to get started — /help explains how. Want to look around first? [Try the editor on a demo group](https://ed-asriyan.github.io/simplex-chat-group-moderator).`
- **US-B6.** As an owner, when I remove the bot from Crypto Chat, it forgets the group and its rules: the group is no longer in `/groups`.

## C. Saving a group's configuration
Sending the bot the link the editor copied, and what it saves or refuses.

### A configuration saved
- **US-C1.** As an owner, when I send the bot the link the editor copied (US-G8), alone or anywhere in a message, the group's whole configuration — all its rules with their switches — replaces the old one, and I get `✅ Group settings updated.` The bot moderates by the new configuration from the next message or join on.
### A configuration refused
- **US-C2.** As an owner, when the configuration I send is not valid, nothing of it is saved, the old one stays, and I get the reason quoted:

  ```text
  ❌ **Failed to update group settings:**

  > A rule has no actions. Add at least one action to it, or remove the rule.
  ```

  This is the reason of a rule with no action. The other reasons are the stories below.
- **US-C2b.** As an owner, when the configuration I send has a rule for when someone sends a message with no condition, nothing of it is saved, the old one stays, and the reason is `A rule for when someone sends a message has no condition. Add one, or remove the rule.`
- **US-C2c.** As an owner, when the configuration I send has a rule with a condition or an action its trigger does not take, nothing of it is saved, the old one stays, and the reason is `'Moderate the message' does not work in a rule for when someone joins.`
- **US-C2d.** As an owner, when the configuration I send has a rule whose name is longer than 60 characters, nothing of it is saved, the old one stays, and the reason is `A rule's name is longer than 60 characters.`
- **US-C2e.** As an owner, when the configuration I send has a private message to the member that is empty, nothing of it is saved, the old one stays, and the reason is `A private message to the member is empty. Write it, or remove the action.`
- **US-C2f.** As an owner, when the configuration I send has a private message to the member longer than 1000 characters, nothing of it is saved, the old one stays, and the reason is `A private message to the member is longer than 1000 characters.`
- **US-C2g.** As an owner, when the configuration I send has a composite condition that is empty, nothing of it is saved, the old one stays, and I get the reason quoted as in US-C2.
- **US-C2h.** As an owner, when the configuration I send has a condition tree deeper than 8 levels or with more than 64 conditions, nothing of it is saved, the old one stays, and I get the reason quoted as in US-C2.
- **US-C2i.** As an owner, when the configuration I send has a regex pattern that does not compile, nothing of it is saved, the old one stays, and I get the reason quoted as in US-C2.
- **US-C2j.** As an owner, when the configuration I send has a number outside its range, nothing of it is saved, the old one stays, and I get the reason quoted as in US-C2.
- **US-C2k.** As an owner, when the configuration I send has *Author Hits Moderation Rate Limit* under a *Not*, nothing of it is saved, the old one stays, and the reason is `'Author Hits Moderation Rate Limit' cannot be placed under a 'Not' condition, because it already depends on what the other rules do with this message.`
- **US-C2l.** As an owner, when I send a link the bot cannot decompress, nothing is saved, the old configuration stays, and the reason is `Could not decompress the settings from the URL. Open the editor link again, make your changes, and send back the updated URL.`
- **US-C3.** As a person, when I send a link for a group I do not own, nothing is saved and I get the refusal of US-C2 with the reason `User <my id> is not the owner of group 7`.
### What the bot checks first
- **US-C4.** As an owner, when the configuration I send has a *💬 Flagged by OpenRouter Instruction* condition (US-E26), the bot first checks its API key with OpenRouter, and saves nothing if it does not work, giving the provider's verdict as the reason, e.g. `OpenRouter rejected the API key …a1b2. Check that it was copied whole and has not been deleted or disabled at openrouter.ai/settings/keys.` A key is only ever shown by its last characters.
- **US-C5.** As an owner, when I send a link to the editor without its settings (no `bot_id` or no `config` after `#`), the bot does not read it as settings, and I get the answer of US-A7.

## D. Moderation
What the bot checks in a moderated group, and what it tells the owner of what it did.

### A member's message
- **US-D1.** As an owner, when a member posts in Crypto Chat, the bot checks the message against the group's rules for *💬 When someone sends a message*, in order, merges the actions of the rules that match (US-F4), carries out those of the rules that are on, and tells me according to each rule's *Notifications* (US-D2–US-D4).

  A rule with *Actions* on contributes actions the bot carries out; a rule with *Actions* off and *Notifications* on, actions it only tells me it would carry out (US-D4); a rule with both off is not checked. A rule whose every action is already covered is not checked: a rule that is on, by the rules that are on and matched before it; a rule that is off, by every rule that matched before it. So with two rules that are on and both moderate the message, only the first one that matches counts, and a rule that is off covers nothing for the rules that are on.
- **US-D2.** As an owner, when a member's message matches a rule with *Actions* and *Notifications* on, the bot carries out the actions and tells me:

  ```text
  🛡 I set the member as observer for 60 minutes and moderated the message in **Crypto Chat**.

  **The member:** Bob

  **The message:**
  > Buy cheap followers at https://spam.example

  **Reason:**
  - **Links from newcomers**: spam.example

  If it's a false positive, please [file an issue](https://github.com/ed-asriyan/simplex-chat-group-moderator/issues/new?template=moderation-rule-bug.yml).
  ```

  The actions are named in the order they were carried out — the private message to the member first, then the observer, then the message, then the kick (`messaged the member privately`, `set the member as observer`, `… for 1 minute`, `… for 60 minutes`, `moderated the message`, `kicked the member`, `kicked the member and deleted all their messages`, `kicked the member and blocked them from rejoining for 1 hour`, `… for 24 hours`, `kicked the member, deleted all their messages and blocked them from rejoining for 24 hours`, with `forever` in the place of `for 24 hours` for a block forever) — the last joined by `and`. Each matched rule gives one reason line, in the order of the rules: its name in bold, then what matched; a rule without a name gives what matched alone (`- spam.example`). A rule that is not checked because the rules before it already cover its actions (US-D1) gives none, except as US-E20 says. The notification names the actions of the matched rules with *Notifications* on, merged, and gives their reason lines alone: a rule with *Notifications* off that matched the same message still has its actions carried out, but it is not named. The member is the message's author, by their display name. The message is quoted with its line breaks, cut after 300 characters with `...`, and a message without text shows as `_(no text)_`. `messaged the member privately` is named whether the message reached the member or not (US-F6).
- **US-D3.** As an owner, when a member's message matches only rules with *Notifications* off, the bot carries out the actions of those with *Actions* on and does not tell me.
- **US-D4.** As an owner, when a member's message matches a rule with *Actions* off and *Notifications* on, the bot does nothing for it in the group and tells me what it would have done, in the form of US-D2 with `🛡 I would moderate the message in **Crypto Chat**.`, and the reason line of the rule marked after its name: `- **Flood** _(off)_: author sent 12 messages in 1 min`.

  The actions read `would … message the member privately`, `would … kick the member`, `would … kick the member and delete all their messages`, `would … kick the member and block them from rejoining for 24 hours`, `would … kick the member, delete all their messages and block them from rejoining for 24 hours`, and `forever` in the place of `for 24 hours` for a block forever; `set the member as observer` reads the same. A rule without a name gives `- _(off)_ author sent 12 messages in 1 min`.
- **US-D4b.** As an owner, when a member's message matches a rule with both switches on and a rule with *Actions* off and *Notifications* on, I get one notification, what was done first and then what would have been: `🛡 I moderated the message in **Crypto Chat**, and would also kick the member.`

  It has the reason lines of both rules in the order of the rules. An action the bot would carry out that one it carried out already covers (US-F4) is not named.
### Who is never checked
- **US-D5.** As an owner, when a moderator, an admin or an owner posts in my group, the bot never checks the message, whatever the rules say.
- **US-D5b.** As an owner, when a moderator, an admin or an owner joins my group, the bot never checks them, whatever the rules say.
### Someone joining
- **US-D6.** As an owner, when someone joins Crypto Chat as a member or an observer — by the group's link, or added by another member —, the bot checks them against the group's rules for *🚪 When someone joins*, in order, skipping the rules with both switches off and those whose every action is already covered, as in US-D1, merges the actions of every rule that matches (US-F4), carries out those of the rules with *Actions* on, and tells me as for a message (US-D2–US-D4).
- **US-D6b.** As an owner, when Bob joins Crypto Chat with the display name `Free Casino Bonus` and a rule *Spam names* with both switches on matches, I get:

  ```text
  🛡 I kicked the member when they joined **Crypto Chat**.

  **The member:** Free Casino Bonus

  **Reason:**
  - **Spam names**: name contains word: 'casino'

  If it's a false positive, please [file an issue](https://github.com/ed-asriyan/simplex-chat-group-moderator/issues/new?template=moderation-rule-bug.yml).
  ```

  The actions are named as in US-D2 (`set the member as observer for 60 minutes`, `kicked the member`, `kicked the member and deleted all their messages`, `kicked the member and blocked them from rejoining for 24 hours`, `kicked the member, deleted all their messages and blocked them from rejoining for 24 hours`, or `forever`), and the reason lines too; a rule with no condition gives `everyone who joins` (`- **Quarantine newcomers**: everyone who joins`).
- **US-D6c.** As an owner, when Bob joins Crypto Chat and the rule *Spam names* that matches has *Notifications* off, the bot acts and does not tell me.
- **US-D6d.** As an owner, when Bob joins Crypto Chat and the rule *Spam names* that matches has *Actions* off and *Notifications* on, the bot does nothing in the group and tells me `🛡 I would kick the member when they joined **Crypto Chat**.`, with the reason line `- **Spam names** _(off)_: name contains word: 'casino'`.
### The chat with admins
- **US-D7.** As a member of Crypto Chat, when I write to the bot in Crypto Chat's *chat with admins* — where its private messages reach me (US-F6) —, e.g. `cheap spam here`, or edit a message there into it, the bot ignores it whatever the rules say: it does not answer me, my message stays, Alice is not told, and it counts toward no rate limit, neither mine nor the group's.
### An edited message
- **US-D8.** As an owner, when a member edits a message in Crypto Chat, the bot checks it again, as it is after the edit, as for a new message (US-D1).

## E. Conditions
A rule's condition is one of the conditions below, or a combination of them (US-E27–US-E30). The conditions work in rules for *💬 When someone sends a message*, and the editor offers no other there; those of *The member's name* (US-E31, US-E32) and the combinations work in rules for *🚪 When someone joins* too, and are the only ones offered there. Each condition's first story is what I see when I add it in the editor: its title, and its fields as the editor labels them, with their defaults and limits; the stories after it are the condition at work. A matched condition gives the reason line of my notification (US-D2, US-D6), shown here after it.

### Text
- **US-E1.** As an owner, when I add **💬 Message Contains Any of These Words**, I see *Words / Phrases*, a list of up to 10000 entries of up to 100 characters each.
- **US-E1b.** As an owner, when a member's message contains `spam` or `blow job` as a whole word or phrase and a rule has them in **💬 Message Contains Any of These Words**, the rule matches, and its reason line is `contains word: 'spam'`.

  A word is never found as a substring (`ass` does not match `classic`), however it is disguised: capitals, leet-speak (`b@dw0rd`), Latin/Cyrillic look-alikes (`sраm`, with a Cyrillic `р` and `а`), styled or full-width letters, upside-down text, spaced-out letters (`s.p.a.m`), flooded letters (`spaaaam`), `@mentions`, English plurals and endings (`spams`), and, for a word of five letters or more, written split or joined (`blowjob`).
- **US-E2.** As an owner, when I add **💬 Message Exactly Matches Any of These Texts**, I see *Texts*, a list of up to 10000 entries of up to 1000 characters each, and *Case sensitive*, off.
- **US-E2b.** As an owner, when a member posts `Buy Now ` and a rule has `buy now` in **💬 Message Exactly Matches Any of These Texts** with *Case sensitive* off, the rule matches, and its reason line is the text it matched, `buy now`.

  A message matches when its whole text, without leading and trailing spaces, is one of the texts: `buy now please` does not.
- **US-E2c.** As an owner, when a rule has `buy now` in **💬 Message Exactly Matches Any of These Texts** with *Case sensitive* on, a member's message `Buy Now` does not match it, and `buy now` does.
- **US-E3.** As an owner, when I add **💬 Message Matches Any of These Regex Patterns**, I see *Regex Patterns*, a list of up to 100 patterns of up to 200 characters each.
- **US-E3b.** As an owner, when a member posts `call 5551234` and a rule has `\d{4,}` in **💬 Message Matches Any of These Regex Patterns**, the rule matches, and its reason line is `matches regex pattern: '\d{4,}'`.

  A message matches when its raw text matches one of the patterns, in Rust `regex` syntax; nothing is undone for it as for words.
- **US-E4.** As an owner, when I add **💬 Message Contains Repeated Sequence**, I see *Minimum Repeats in a Row*, 5 (at least 2), and *Minimum Sequence Length*, 1 (1 to 50 characters).
- **US-E4b.** As an owner, when a member's message has a sequence of at least that length repeating back-to-back that many times (`aaaaa`, `!!!!!`, `hahahahaha`), letter case aside, a rule with **💬 Message Contains Repeated Sequence** matches, and its reason line is `"ha" repeated 5 times in a row`.

### Links
Each link condition sees through disguised links (`spam [dot] com`, `hxxp://`); a link with no `http://` or `www.` counts only when it ends in a common domain ending (`.com`, `.ru`, `.io`, `.me`, `.chat`, `.xyz`, …). A listed website covers its subdomains. The reason is the link's domain (`spam.example`).

- **US-E5.** As an owner, when I add **🔗 Message Contains a Link to Any of These Websites**, I see *Websites*, a list of up to 10000 domains of up to 100 characters each.
- **US-E5b.** As an owner, when a member's message links to `spam.example` or `www.spam.example` and a rule has `spam.example` in **🔗 Message Contains a Link to Any of These Websites**, the rule matches.
- **US-E6.** As an owner, when I add **🔗 Message Contains a Link to a Website Outside This List**, I see *Websites*.
- **US-E6b.** As an owner, when a member's message links to a website other than `simplex.chat` and a rule has `simplex.chat` in **🔗 Message Contains a Link to a Website Outside This List**, the rule matches; `https://simplex.chat/blog` does not match.
- **US-E6c.** As an owner, when a rule has an empty list in **🔗 Message Contains a Link to a Website Outside This List**, any link in a member's message matches.
- **US-E7.** As an owner, when I add **🔗 Message Contains a Link Outside Top 100 Websites**, I see *Extra Websites Added to Top 100*.
- **US-E7b.** As an owner, when a member's message links to a website neither among the top 100 (Google, GitHub, Wikipedia, YouTube, Reddit, …) nor in the rule's *Extra Websites Added to Top 100*, a rule with **🔗 Message Contains a Link Outside Top 100 Websites** matches: `https://github.com/simplex-chat` does not match, `https://spam.example` does.

### Shape and size
- **US-E8.** As an owner, when I add **📏 Message Is Empty or Blank**, I see no field.
- **US-E8b.** As an owner, when a member's message is only whitespace, line breaks or invisible characters, a rule with **📏 Message Is Empty or Blank** matches, and its reason line is `empty message`.

  It never matches a message that carries an attachment.
- **US-E9.** As an owner, when I add **📏 Message Contains Invisible Characters**, I see no field.
- **US-E9b.** As an owner, when a member's message has even one zero-width, Braille-blank, bidi or variation character, emoji joined into one aside, a rule with **📏 Message Contains Invisible Characters** matches, and its reason line is `invisible characters`.
- **US-E10.** As an owner, when I add **📏 Message Exceeds Max Characters**, I see *Max Characters*, 1000 (at least 1).
- **US-E10b.** As an owner, when a member's message of 1203 characters is checked by a rule with **📏 Message Exceeds Max Characters**, the rule matches, and its reason line is `1203 characters`.
- **US-E11.** As an owner, when I add **📏 Message Exceeds Max Words**, I see *Max Words*, 150 (at least 1).
- **US-E11b.** As an owner, when a member's message of 152 words is checked by a rule with **📏 Message Exceeds Max Words**, the rule matches, and its reason line is `152 words`.
- **US-E12.** As an owner, when I add **📏 Message Exceeds Max Lines**, I see *Max Lines*, 10 (at least 1), and *Characters per Line (Screen Wrap)*, 40 (0 or more).
- **US-E12b.** As an owner, when a member's message of 12 lines is checked by a rule with **📏 Message Exceeds Max Lines**, the rule matches, and its reason line is `12 lines`.

  A line longer than 40 characters counts as several, as it wraps on a phone; with 0, only line breaks count.

### Attachments
A caption is the message's text for every other condition.

- **US-E13.** As an owner, when I add **📎 Message Contains an Image**, I see no field.
- **US-E13b.** As an owner, when a member's message carries an image, a rule with **📎 Message Contains an Image** matches, and its reason line is `contains an image`.
- **US-E14.** As an owner, when I add **📎 Message Contains a Video**, I see no field.
- **US-E14b.** As an owner, when a member's message carries a video, a rule with **📎 Message Contains a Video** matches, and its reason line is `contains a video`.
- **US-E15.** As an owner, when I add **📎 Message Contains a Voice Message**, I see no field.
- **US-E15b.** As an owner, when a member posts a voice message, a rule with **📎 Message Contains a Voice Message** matches, and its reason line is `contains a voice message`.
- **US-E16.** As an owner, when I add **📎 Message Contains a File**, I see no field.
- **US-E16b.** As an owner, when a member's message carries any other attachment, a rule with **📎 Message Contains a File** matches, and its reason line is `contains a file`.

### The author
Every rate limit counts the message being checked, over a *Time Window (Minutes)* of 1 to 60.

- **US-E17.** As an owner, when I add **👤 Author Hits Message Rate Limit**, I see *Number of Messages*, 5 (at least 1), and *Time Window (Minutes)*, 1.
- **US-E17b.** As an owner, when a member posts a fifth message within a minute, a rule with **👤 Author Hits Message Rate Limit** matches, and its reason line is `author sent 5 messages in 1 min`.
- **US-E18.** As an owner, when I add **👤 Author Hits Character Rate Limit**, I see *Number of Characters*, 2000 (at least 1), and *Time Window (Minutes)*, 1.
- **US-E18b.** As an owner, when a member's message brings their characters within the window to 2000 or more, a rule with **👤 Author Hits Character Rate Limit** matches, and its reason line is `author sent 2140 characters in 1 min`.
- **US-E19.** As an owner, when I add **👤 Author Hits Line Rate Limit**, I see *Number of Lines*, 30 (at least 1), *Time Window (Minutes)*, 1, and *Characters per Line (Screen Wrap)*, 40, lines counted as in US-E12.
- **US-E19b.** As an owner, when a member's message brings their lines within the window to 30 or more, a rule with **👤 Author Hits Line Rate Limit** matches, and its reason line is `author sent 31 lines in 1 min`.
- **US-E20.** As an owner, when I add **👤 Author Hits Moderation Rate Limit**, I see *Number of Moderated Messages*, 3 (at least 1), and *Time Window (Minutes)*, 60.

  It cannot sit under a *Not* (US-C2).
- **US-E20b.** As an owner, when that many of a member's messages were moderated in the window, a rule with **👤 Author Hits Moderation Rate Limit** matches, and its reason line is `author had 3 messages moderated in 60 min`.

  The message being checked is included when another rule that is on moderates it — a message a rule that is off would moderate does not count —, and the rule then matches the author's next messages too until the window has room.
- **US-E20c.** As an owner, when a member's message matches a rule with **👤 Author Hits Moderation Rate Limit**, the notification names the first rule that matched the message, after the other reasons, even when that rule was not checked because the rules before it already cover its actions (US-D1): with this limit first and *Contains Any of These Words* `spam` second, both moderating, the third `spam` lists `author had 3 messages moderated in 60 min`, then `contains word: 'spam'`.
- **US-E21.** As an owner, when I add **👤 Author Joined Recently**, I see *Joined Less Than (Minutes) Ago*, 60 (at least 1).
- **US-E21b.** As an owner, when a member who joined less than that long ago posts, a rule with **👤 Author Joined Recently** matches, and its reason line is `author joined 12 min ago (less than 60 min)`.

  A member who was in the group before the bot joined never matches.

### The member's name
A name is the display name and the full name of the person's SimpleX profile. In a rule for *💬 When someone sends a message*, these conditions read the name of the message's author; in a rule for *🚪 When someone joins*, the name of the person who joins.

- **US-E31.** As an owner, when I add **👤 Member's Name Contains Any of These Words**, I see *Words / Phrases*, a list of up to 10000 entries of up to 100 characters each.
- **US-E31b.** As an owner, when Bob joins as `Free Casino Bonus` and a rule for *🚪 When someone joins* has `casino` in **👤 Member's Name Contains Any of These Words**, the rule matches, and its reason line is `name contains word: 'casino'`.

  A word is found as in US-E1: as a whole word or phrase, however it is disguised.
- **US-E31c.** As an owner, when Bob, whose name is `Free Casino Bonus`, posts a message and a rule for *💬 When someone sends a message* has `casino` in **👤 Member's Name Contains Any of These Words**, the rule matches, and its reason line is `name contains word: 'casino'`.
- **US-E32.** As an owner, when I add **👤 Member's Name Contains a Link Outside This List**, I see *Websites*, a list of up to 10000 domains of up to 100 characters each.
- **US-E32b.** As an owner, when a name holds a link to a website not in the rule's *Websites*, seen through disguises as in *Links* (`Bob | spam [dot] example`), a rule with **👤 Member's Name Contains a Link Outside This List** matches, and its reason line is `name links to spam.example`.

  With `simplex.chat`, `Bob (simplex.chat)` does not match.
- **US-E32c.** As an owner, when a rule has an empty list in **👤 Member's Name Contains a Link Outside This List**, any link in a name matches.

### The group
The group's limits count every member's messages together, so they catch a raid by accounts that each stay under the author's limits. An edit does not count.

- **US-E22.** As an owner, when I add **👥 Group Hits Message Rate Limit**, I see *Number of Messages*, 30 (at least 1), and *Time Window (Minutes)*, 1.
- **US-E22b.** As an owner, when the group's 30th message within a minute is posted, a rule with **👥 Group Hits Message Rate Limit** matches, and its reason line is `group received 30 messages in 1 min`.
- **US-E23.** As an owner, when I add **👥 Group Hits Character Rate Limit**, I see *Number of Characters*, 10000 (at least 1), and *Time Window (Minutes)*, 1.
- **US-E23b.** As an owner, when the group's messages within the window reach the rule's *Number of Characters*, a rule with **👥 Group Hits Character Rate Limit** matches, and its reason line is `group received 10400 characters in 1 min`.
- **US-E24.** As an owner, when I add **👥 Group Hits Line Rate Limit**, I see *Number of Lines*, 150 (at least 1), *Time Window (Minutes)*, 1, and *Characters per Line (Screen Wrap)*, 40, lines counted as in US-E12.
- **US-E24b.** As an owner, when the group's messages within the window reach the rule's *Number of Lines*, a rule with **👥 Group Hits Line Rate Limit** matches, and its reason line is `group received 152 lines in 1 min`.

### AI
*Flagged by OpenRouter Instruction* uses my own API key, shown masked with a button to show it, checked when I save (US-C4); *Flagged by OpenAI Omni* needs no key from me, as the bot uses the one its operator has set up. A call that fails is tried up to 3 times, 5 seconds apart, and I see no field for either; when the provider cannot be reached, the condition does not match. Only a message with text is checked.

- **US-E25.** As an owner, when I add **💬 Flagged by OpenAI Omni**, I see one field per category — *Sexual*, *Sexual (minors)*, *Harassment*, *Harassment (threatening)*, *Hate*, *Hate (threatening)*, *Illicit*, *Illicit (violent)*, *Self-harm*, *Self-harm (intent)*, *Self-harm (instructions)*, *Violence*, *Violence (graphic)* — each *OpenAI decides*, or *Off*, or a minimum score from 1 to 100 percent.
- **US-E25b.** As an owner, when OpenAI's Moderation API, which gets each message with the key of the bot's operator, which I never enter or see, puts a member's message past the trigger of a category, a rule with **💬 Flagged by OpenAI Omni** matches, and its reason line is `flagged by OpenAI Omni: harassment (OpenAI), hate 87% ≥ 80%`.
- **US-E25c.** As an owner, when the operator has set up no OpenAI key for the bot, a rule with **💬 Flagged by OpenAI Omni** never matches, and nothing tells me.
- **US-E26.** As an owner, when I add **💬 Flagged by OpenRouter Instruction**, I see *OpenRouter API Key*; *Model*, `google/gemini-2.5-flash-lite`, out of `google/gemini-2.5-flash-lite`, `mistralai/mistral-small-3.2-24b-instruct`, `meta-llama/llama-3.3-70b-instruct`, `meta-llama/llama-4-maverick`, `openai/gpt-4.1-nano`, `openai/gpt-4o-mini`, `openai/gpt-4.1-mini`, `anthropic/claude-haiku-4.5`, `openai/gpt-4o` and `openai/gpt-4.1`; *Instruction*, several lines of up to 4000 characters; *Context*, 0 (up to 10), the earlier messages sent as context.
- **US-E26b.** As an owner, when a rule with **💬 Flagged by OpenRouter Instruction** has the instruction "Match advertising: crypto promotions, casinos, unsolicited offers. Do not match normal conversation." and the model answers yes to a member's message with a reason, the rule matches, and its reason line is the model's one-sentence reason after its name, `google/gemini-2.5-flash-lite: Promotes a crypto investment scheme.`

  Each message goes to the model with the instruction. Only providers that do not keep the text to train on are used.
- **US-E26c.** As an owner, when the model answers yes to a member's message without a reason, a rule with **💬 Flagged by OpenRouter Instruction** matches, and its reason line is `google/gemini-2.5-flash-lite says it matches the instruction`.
- **US-E26d.** As an owner, when the model gives no clear answer to a member's message, a rule with **💬 Flagged by OpenRouter Instruction** does not match it.
- **US-E26e.** As an owner, when a rule with **💬 Flagged by OpenRouter Instruction** has a *Context* above 0 and checks a member's message, the model gets that many earlier messages of the group as context, each with its author's display name, the checked message with its author's too.

  Messages the bot deleted are left out, and the bot keeps the earlier messages in memory only, for 24 hours at most, so there are fewer or none right after saving or a restart.

### Combining conditions
- **US-E27.** As an owner, when I add **🧩 All of These Conditions Match (AND)**, I see *Conditions (all must match)*.
- **US-E27b.** As an owner, when every condition inside a **🧩 All of These Conditions Match (AND)** matches a member's message, the rule matches.

  The AI conditions inside it (US-E25, US-E26) are asked only when the others match.
- **US-E28.** As an owner, when I add **🔀 Any of These Conditions Match (OR)**, I see *Conditions (any may match)*.
- **US-E28b.** As an owner, when one condition inside a **🔀 Any of These Conditions Match (OR)** matches a member's message, the rule matches.
- **US-E29.** As an owner, when I choose *Wrap in NOT* in a condition's ⋯ menu, I see the condition inside a **✖️ This Condition Does Not Match (NOT)**.

  A NOT picked from the type list starts empty, with nothing to add to it, and an empty one is refused when I save it (US-C2).
- **US-E29b.** As an owner, when the condition inside a **✖️ This Condition Does Not Match (NOT)** does not match a member's message, the rule matches, and its reason line is `does not match: has more than 1000 characters`.
- **US-E30.** As an owner, when I nest combinations past 8 levels or 64 conditions in a rule, the editor warns me (US-G5), and the bot refuses the rule when I save it (US-C2).

## F. Actions
What a rule that matches does to the member: each action, as the owner adds it in the editor and at work.

### Moderate the message
- **US-F1.** As an owner, when I add **🗑 Moderate the message** to a rule for *💬 When someone sends a message*, I see no field.

  A rule for *🚪 When someone joins* does not offer it.
- **US-F1b.** As an owner, when a rule with **🗑 Moderate the message** matches a member's message, the bot marks the message as moderated in the group.

  It needs the moderator role or higher.
### Set the member as observer
- **US-F2.** As an owner, when I add **👁 Set the member as observer** to a rule, I see *Restore them to member after (minutes)*, 0 (up to 43200, 30 days).
- **US-F2b.** As an owner, when a rule with **👁 Set the member as observer** matches, the member — the message's author, or the person who joined — becomes an observer who can read but not write.

  A message stays unless the rule also moderates it. It needs the admin role or higher.
- **US-F2c.** As an owner, when a rule with **👁 Set the member as observer** and a duration matches, the bot makes the member a member again when the duration is up, within a minute.

  A restore that keeps failing for a day is given up.
- **US-F2d.** As an owner, when a rule with **👁 Set the member as observer** and 0 minutes matches, the member stays an observer until I change their role.
### Kick the member
- **US-F3.** As an owner, when I add **🚪 Kick the member** to a rule, I see *Also delete every message the member has ever sent in this group*, off, and *Block them from rejoining by the group's link*, *No*, out of *No*, *For a time (hours)* and *Forever*.

  A configuration that says nothing of the block reads as *No*.
- **US-F3b.** As an owner, when a rule with **🚪 Kick the member** matches, the member — the message's author, or the person who joined — is removed from the group.

  Without *Also delete every message the member has ever sent in this group* a message stays unless the rule also moderates it. With *Block them from rejoining by the group's link* on *No*, the member can join again by the group's link at once. It needs the owner role.
- **US-F3c.** As an owner, when a rule with **🚪 Kick the member** and *Also delete every message the member has ever sent in this group* on matches, every message the member has sent in the group goes too, the checked one included.
- **US-F3d.** As an owner, when I choose *For a time (hours)* in *Block them from rejoining by the group's link*, a number shows beside it, 24 (1 to 87600, 10 years).

  With *No* and *Forever* there is no number.
- **US-F3e.** As a member of Crypto Chat, when a rule with **🚪 Kick the member** and *Block them from rejoining by the group's link* for 24 hours matches me, I am removed from the group, and my app does not tell me so.

  A block forever is as silent. The others in the group see no event of it either, unless their SimpleX app is older than 7.2: that one shows the removal.
- **US-F3f.** As a person kicked from Crypto Chat at 10:20 on 1 January 2027 with a block of 24 hours, when I open, an hour later, the group's link I had joined by, my app does not join and shows *Not allowed*, with `Blocked by the admins of this group until 2 Jan 2027, 11:00.`

  The block ends on a whole hour, the first one at or after its time, and my app writes the date the way my device does. My own app keeps it, for that link only: another link to the group, an invitation from a member, or SimpleX on another device still lets me in.
- **US-F3g.** As a person kicked from Crypto Chat with a block of 24 hours, when I open the group's link after the block is over, I join the group again.
- **US-F3h.** As an owner, when a rule with **🚪 Kick the member** and *Block them from rejoining by the group's link* for 24 hours matches a member whose SimpleX app is older than 7.2, which cannot be blocked, the bot kicks them without the block, and the notification names only what was done: `kicked the member`.

  The same goes for a block forever.
- **US-F3i.** As a person kicked from Crypto Chat by a rule with *Block them from rejoining by the group's link* on *Forever*, when I open the group's link I had joined by, however much later, my app does not join and shows *Not allowed*, with `Blocked by the admins of this group.`

  The bot cannot lift a block. It holds for that link in that app only, as in US-F3f.
- **US-F3j.** As a member who joined Crypto Chat by another member's invitation, not by a link, when a rule with **🚪 Kick the member** and *Block them from rejoining by the group's link* for 24 hours matches me, I am removed from the group, and nothing is blocked: the group's link still lets me in.

  The bot cannot tell how I had joined, so the owner's notification names the block all the same: `kicked the member and blocked them from rejoining for 24 hours`.
### Actions that overlap
- **US-F4.** As an owner, when several matched rules, or one rule, call for actions that overlap, the bot does each thing once, dropping an action another one already covers and running the rest in the order private message to the member, observer, moderate, kick.

  A kick that deletes every message covers *Moderate the message*; several kicks are one, which deletes every message if any of them does and blocks for the longest of their times, *Forever* being longer than any, so a kick covers another one that neither deletes more nor blocks for longer; a longer observer time covers a shorter one; a private message to the member covers another one, so the member gets only the first matched rule's message. The private message goes first, while the member can still get it.
- **US-F4b.** As an owner, when I save a configuration whose rules call for actions that overlap, the bot merges them the same way (US-F4).
### Send the member a private message
- **US-F5.** As an owner, when I add **✉️ Send the member a private message** to a rule for *💬 When someone sends a message*, I see *Message*, several lines of up to 1000 characters, empty.

  It is required: the editor holds back a rule with it empty (US-G20), and the bot refuses one (US-C2). The text is sent in SimpleX Markdown exactly as I wrote it. A rule for *🚪 When someone joins* does not offer it.
- **US-F6.** As a member of Crypto Chat, when I post `cheap spam here` and it matches a rule with *Actions* on — *Banned words*: *💬 Message Contains Any of These Words* `spam`, then *✉️ Send the member a private message* with `Your message was removed: no spam here. Please read the pinned rules.` and *🗑 Moderate the message* —, my message is moderated and I get, in Crypto Chat's *chat with admins*, which only I and the group's admins see:

  ```text
  Your message was removed: no spam here. Please read the pinned rules.
  ```

  Nobody else in the group sees it. When my message matches several such rules, I get one message, the first matched rule's (US-F4). I get it before anything else is done to me, so I get it even when the rule also makes me an observer or kicks me. When it cannot reach me, the rule's other actions are carried out all the same. When the rule's *Actions* is off, I get nothing.

## G. The web editor
The editor has three kinds of page: the group's overview, a rule's page and the *New rule* page. The bar at the top of a page holds what that page can do: the overview has *Undo*, *Redo* (US-G6), the ⋯ menu and *Apply changes* (US-G7), which apply to the whole configuration; a rule's page and *New rule* have only `‹ Back to rules`, and a rule's page *Undo* and *Redo* for what I changed on that page alone.

### Opening the editor
- **US-G1.** As an owner, when I open Crypto Chat's link (US-B4), the editor opens on the group's overview: the group's name, **Crypto Chat**, with `Moderation settings · Moderator Bot` under it, and below it the rules in two sections, *💬 When someone sends a message* and *🚪 When someone joins*, each under `Checked top to bottom.` and with its own *+ Add rule* (US-G14).
  - Each rule is one line: its name — or, without one, what it does (`IF contains one of 2 words THEN 🗑 moderate`) —, under a name what it does in short (`👁 observer · 🗑 moderate`), its switch — its *Actions* (US-G13) — and its ⋯ menu (US-G12); a tap on the name opens its page (US-G3).
  - Beside its name, a rule with *Actions* off reads `Notify only`, or `Off` when *Notifications* is off too; one with *Actions* on and *Notifications* off reads `Silent` (US-G19); one that is not finished, `Incomplete` (US-G14).
  - An empty section reads `No rules yet. Nothing is moderated until you add one.` under *💬 When someone sends a message*, and `No rules yet. Nobody is checked when they join.` under *🚪 When someone joins*.
  - The overview's ⋯ menu holds *Edit all with AI* (US-G9), *Import JSON* and *Export JSON* (US-G11).
  - A link with no `bot_id` opens the demo (US-G18); a group's own link opens no demo.
- **US-G1b.** As an owner, when I open a link without `group`, the editor shows `Group 7` as the title.
- **US-G1c.** As an owner, when I open a link whose settings cannot be read, the editor shows `The settings in this link could not be read. Starting from scratch.` and opens empty.
### Opening a rule
- **US-G3.** As an owner, when I tap *Links from newcomers* on the overview, its page opens, with `‹ Back to rules` to go back to the overview, as the browser's Back does, and from top to bottom:
  - *Name*, up to 60 characters. Left empty, it shows what the rule does as its placeholder, and the overview shows that in its place.
  - *Actions* (US-G13), and *Notifications* under it (US-G19).
  - *When*: `💬 Someone sends a message` or `🚪 Someone joins` (US-G21).
  - *If*: the condition. Each condition is a row titled by its type, with its fields under it; each field shows its default and limits (*👤 Author Hits Message Rate Limit* starts at 5 messages in 1 minute) and, under it, what it is for in its first sentence, always in view, with *More* for the rest (US-G30). *ⓘ* opens the type's full description (US-G31); the row's ⋯ menu holds *Change type…* (US-G4), *Wrap in NOT* (US-E29), *Wrap in AND*, *Unwrap* (US-G4b) and *Delete*. A folded condition shows its settings in one line (`spam, casino`). *+ Add condition* (US-G22) adds one. In a rule for *🚪 When someone joins*, *If* can stay empty: the rule then matches everyone who joins, and reads `Everyone who joins`.
  - *Then*: the actions, in the order the bot carries them out, under `The bot runs them in this order.`; each is a row titled by its type, with its fields under it and a ⋯ menu holding *Change type…* and *Delete*. *+ Add action* (US-G23) adds one.
  - *✨ Edit with AI* (US-G17), and a ⋯ menu with *Duplicate* (US-G24) and *Delete* (US-G25).

  A rule's page has no way to move the rule: its place is set on the overview (US-G12).
### Conditions and actions in a rule
- **US-G4.** As an owner, when I change a condition's or an action's type with *Change type…* in its ⋯ menu, the list offers the types the rule's trigger takes, and every field the new type also has keeps its value, so *All* becomes *Any* with its whole subtree, and *🔗 Message Contains a Link to Any of These Websites* becomes *🔗 Message Contains a Link to a Website Outside This List* with its domains.
- **US-G4b.** As an owner, when I choose *Unwrap* in the ⋯ menu of a composite inside another, its conditions move up into the parent.
- **US-G5.** As an owner, when a rule's tree passes 8 levels or 64 conditions, the rule's page shows `This rule has 70 conditions nested 9 levels deep. The bot accepts at most 64 conditions and 8 levels, so simplify it before applying — otherwise the rules will be rejected.`
- **US-G5b.** As an owner, when an action of a rule is already covered by another one of the same rule (*🗑 Moderate the message* beside *🚪 Kick the member* with *Also delete every message the member has ever sent in this group*), the rule's page marks it with the badge *covered*, with `A stronger action on this rule already covers it, so the bot skips this one.` written under it.
### Undo and redo
- **US-G6.** As an owner, when I press *Undo* or *Redo* (or use Ctrl/Cmd+Z, Ctrl/Cmd+Shift+Z, Ctrl+Y outside a text field) on the overview, the change is undone or redone, through every change of the configuration, up to 20 steps.

  A button with nothing to do is hidden. Nothing asks me to confirm a change, since every change can be undone.
- **US-G6b.** As an owner, when I press *Undo* or *Redo* on a rule's page, they go only through what I changed on that page since I opened it, so a change to a rule that is not on the screen is never undone from there.
### Applying changes
- **US-G7.** As an owner, when I press *Apply changes*, which counts my changes (`Apply 3 changes`), I see *Changes before you send them*, with the number of rules before and after (`2 → 3 rules`): every change since I opened the link, under its section, each rule as its name and its `IF … THEN …` line, marked *changed*, *added*, *removed*, *moved* (`was 2nd`), *renamed* (`was “Links”`), *actions turned off*, *actions turned on*, *notifications turned off* or *notifications turned on*, then `Unchanged: Banned words, Flood`.

  A list that lost entries is shown in red. A reorder inside *All* or *Any* is not a change.
- **US-G7b.** As an owner, when I press *Apply changes* after changing a rule's *When*, the rule shows under its new section, marked *changed* (`was 💬 When someone sends a message`).
- **US-G7c.** As an owner, when I press *Apply changes* with no change at all, I see `Nothing has changed since you opened this page. You can still copy the link and send it again.`
- **US-G7d.** As an owner, when I press *Apply changes* while a rule is incomplete (US-G14, US-G20), the dialog shows `“New rule” has no condition yet. Finish it or delete it before sending.` (`… has no action yet. …`) in the place of *Copy the link*.
- **US-G7e.** As an owner, when I press *Apply changes* and the link is past 70% of what one SimpleX message carries (15000 bytes), I see `This link is 11,200 bytes, 75% of what a single chat message can carry. Once it passes 15,000, the bot will no longer be able to read it.`
- **US-G7f.** As an owner, when I press *Apply changes* and the link is past all of what one SimpleX message carries, I see `This link is 16,400 bytes — past the 15,000 a single chat message can carry. The bot will not be able to read it. Shorten a long list before sending.`
- **US-G8.** As an owner, when I confirm with *Copy the link*, the editor copies `[Settings for Crypto Chat](https://ed-asriyan.github.io/simplex-chat-group-moderator#bot_id=7&group=Crypto%20Chat&config=…)` and shows `Link copied. Paste it into your chat with the bot and send it — that is what applies the changes.` with *Close*.

  I send it to the bot (US-C1). From then on, the changes are counted from what I copied.
- **US-G8b.** As an owner, when I confirm with *Copy the link* in a link I opened without `group`, the editor copies `[Settings for group 7](…)`.
- **US-G8c.** As an owner, when I confirm with *Copy the link* and the browser does not let the editor copy, it shows `Could not reach the clipboard. Copy the whole address from the address bar and send that to the bot.`
### Editing everything with AI
- **US-G9.** As an owner, when I choose *Edit all with AI* in the overview's ⋯ menu, I see *Edit your settings with AI* with two steps and, in its footer, *Cancel* and *Load into the editor*.
  1. *Copy the question*.
  2. *Paste what it answers*.

  There is no *Close*.
- **US-G9b.** As an owner, when I press *Copy the prompt* in *Edit your settings with AI*, it copies a request describing every trigger, condition, action and setting the editor knows, with my configuration, and I see `Prompt copied. Paste it into your AI chat.`
- **US-G9c.** As an owner, when I paste the AI's whole reply, a valid configuration, and press *Load into the editor*, in the panel's footer, beside *Cancel*, it loads as a change I can undo, and I see `Loaded 3 rules — 1 changed, 1 added. Press Apply changes when you are ready; you will see exactly what changed before anything is sent.`

  It is sent only through *Apply changes*.
- **US-G9d.** As an owner, when I press *Load into the editor* with a reply that is no configuration, I see `No settings found in that text. Copy the AI's whole reply, or just its code block.`
- **US-G9e.** As an owner, when I press *Load into the editor* with a reply with mistakes, I see `Not loaded — the AI's settings have problems:` and the list of them.
- **US-G9f.** As an owner, when I press *Load into the editor* with nothing pasted, I see `Paste the AI's reply first.`
- **US-G9g.** As an owner, when I press *Undo the load*, the editor goes back to what I had before pasting, and I see `Reverted to the settings and rules you had before pasting.`
- **US-G9h.** As an owner, when I press *Undo the load* after a later edit, it refuses with `You have edited the settings since. Use Undo in the header to step back.`
- **US-G10.** As an owner, when I copy an AI prompt (US-G9, US-G16, US-G17) with a list longer than 100 entries, the list goes in as a marker (`<<KEEP LIST 1: 347 ENTRIES>>`) unless I unfold `1 long list sent as a placeholder` (`2 long lists sent as a placeholder` with two) under *Copy the question* and tick it there, and it comes back as it was.
- **US-G10b.** As an owner, when the AI's answer changes a marker's count, it is refused (`the AI wrote 340 where your list has 347 entries — it looks like it edited the list blind`).
- **US-G10c.** As an owner, when I copy an AI prompt (US-G9, US-G16, US-G17) with an API key, the key is replaced by `<<KEEP SECRET 1>>`, and never goes into the prompt.
- **US-G10d.** As an owner, when the AI's answer writes a key of its own, it is refused (`the AI wrote its own value into the secret field “api_key”. Secrets never go through the AI`).
### Import and export
- **US-G11.** As an owner, when I choose *Import JSON* in the overview's ⋯ menu, I see *Import settings from JSON*, where I paste a configuration or press *Choose JSON file*, then *Load settings*.
- **US-G11b.** As an owner, when I press *Load settings* with a valid configuration, it is checked as an AI answer is, and loads as a change I can undo: `Loaded the settings and 3 rules. Press Apply changes to send.`
- **US-G11c.** As an owner, when I press *Load settings* with something that is not JSON, I see `That is not valid JSON.`
- **US-G11d.** As an owner, when I press *Load settings* with JSON without rules, I see `The rules list is missing.`
- **US-G11e.** As an owner, when I press *Load settings* with nothing, I see `Paste the JSON or choose a file first.`
- **US-G11f.** As an owner, when I choose *Export JSON* in the overview's ⋯ menu, I see *Export settings as JSON*, with *Copy JSON*, *Download JSON* and *Clear secret values (API keys)*.
- **US-G11g.** As an owner, when I press *Copy JSON*, the configuration is copied, and I see `Settings copied as JSON.`

  API keys are emptied unless I untick *Clear secret values (API keys)*.
- **US-G11h.** As an owner, when I press *Download JSON*, the configuration is downloaded as `moderation-settings.json`, and I see `Settings exported.`

  API keys are emptied unless I untick *Clear secret values (API keys)*.
### Rules on the overview
- **US-G12.** As an owner, when I drag a rule by its handle ⠿ on the overview, it moves within its section.

  The order is the one the bot checks the rules in (US-D1, US-D6). A rule leaves its section only by its *When* (US-G21).
- **US-G12b.** As an owner, when I choose *Move up* or *Move down* in a rule's ⋯ menu on the overview, the rule moves within its section.

  The first rule has no *Move up*, the last no *Move down*. The same menu holds *Disable* (*Enable* when the rule is off, US-G13) and *Delete* (US-G12c). A menu opens below its button, or above it when the screen ends first — on a phone, where its bar is, too —, and never goes past the screen.
- **US-G12c.** As an owner, when I choose *Delete* in a rule's ⋯ menu on the overview, the rule is removed, as a change I can undo.
### Turning actions off
- **US-G13.** As an owner, when I open a rule's page, I see *Actions*, a choice of *On* and *Off*, with *Notifications* under it (US-G19), and under both one line that says what the rule does as they stand.

  With *Notifications* on, *On* reads `When the rule triggers, I notify you and execute actions`, *Off* `When the rule triggers, I notify you but do not execute actions`. A new rule — built myself, from a template or with AI (US-G14–US-G16) — is on.
- **US-G13b.** As an owner, when I pick *Off* for *Actions* on a rule's page, *Then* reads `⚠ Not carried out: Actions is Off` beside its title, and its actions show dimmed; I can still change them.
- **US-G13c.** As an owner, when I turn a rule's actions off, with its switch on the overview, with *Disable* in its ⋯ menu or by picking *Off* on its page, its line on the overview dims and reads `Notify only` (`Off` when *Notifications* is off too, US-G19).

  The rule keeps its place and its settings.
- **US-G13d.** As an owner, when I send the change that turned a rule's actions off (US-G7, *actions turned off*), the bot carries out none of its actions (US-D1, US-D4, US-D6) but keeps the rule, so the next link from `/groups` still has it, off.
- **US-G13e.** As an owner, when I turn a rule's actions back on, by picking *On*, with the switch or with *Enable* in its ⋯ menu, the rule is on again.
### A new rule
- **US-G14.** As an owner, when I press *+ Add rule* under *💬 When someone sends a message*, the *New rule* page opens, with `‹ Back to rules`, `When someone sends a message`, and three ways to start: *Start from a template* (US-G15), *Create with AI* (US-G16) and *Build it myself* (US-G14b).

  Nothing is added until I pick one, and going back leaves no rule behind. Under *🚪 When someone joins*, the page reads `When someone joins`.
- **US-G14b.** As an owner, when I press *Build it myself* on the *New rule* page, a rule with no name, condition or action is added at the end of the section and its page opens with the condition types listed to pick from.

  Until it has a condition and an action, its page shows `Pick a condition and at least one action — the bot takes no rule without them.`, the overview shows it as `New rule` marked `Incomplete`, and it cannot be sent (US-G7).
- **US-G14c.** As an owner, when I press *Build it myself* under *🚪 When someone joins*, the rule's page shows `Pick at least one action — the bot takes no rule without one.`, as a rule there needs only an action.
- **US-G15.** As an owner, when I press *Start from a template* on the *New rule* page, a sheet *Start from a template* opens over the page, with the templates for the section's trigger, each with its name and what it does in one `IF … THEN …` line, and *Cancel*.

  For *💬 When someone sends a message*:
  - *👻 Delete blank and invisible messages*: *📏 Message Is Empty or Blank* and *📏 Message Contains Invisible Characters* under *🔀 Any of These Conditions Match (OR)*, then *✉️ Send the member a private message* with `Your message was deleted because it was empty or contained invisible characters.` and *🗑 Moderate the message*.
  - *🔁 Delete messages with repeated text*: *💬 Message Contains Repeated Sequence* (a sequence of 5 characters repeated 4 times), then *🗑 Moderate the message*.
  - *🤬 Delete messages with bad words*: *💬 Message Contains Any of These Words* with a ready-made list of English profanity, sexual and hateful words, which I can edit, then *✉️ Send the member a private message* with `Your message was deleted because it contained language that is not allowed in this chat.` and *🗑 Moderate the message*; its page opens on the list.
  - *🔗 Delete links to unknown websites*: *🔗 Message Contains a Link Outside Top 100 Websites* with no website of my own added, then *✉️ Send the member a private message* with `Your message was deleted because it contained a link to a website that is not allowed in this chat.` and *🗑 Moderate the message*; its page opens on the list, where I can add the websites I also allow.
  - *🔗 Delete links from newcomers*: *👤 Author Joined Recently* (60 minutes) and *🔗 Message Contains a Link Outside Top 100 Websites* under *🧩 All of These Conditions Match (AND)*, then *🗑 Moderate the message*.
  - *📏 Delete walls of text*: *📏 Message Exceeds Max Lines* (10 lines, 40 characters per line), then *🗑 Moderate the message*.
  - *🌊 Kick members who flood*: *👤 Author Hits Message Rate Limit* (12 messages in 1 minute), then *🚪 Kick the member* with *Also delete every message the member has ever sent in this group* on.
  - *🚨 Kick newcomers who spam*: *👤 Author Joined Recently* (2880 minutes) and, under *🔀 Any of These Conditions Match (OR)*, *👤 Author Hits Moderation Rate Limit* (4 moderated messages in 60 minutes) and *👤 Author Hits Message Rate Limit* (6 messages in 1 minute), all under *🧩 All of These Conditions Match (AND)*, then *🚪 Kick the member* with *Also delete every message the member has ever sent in this group* on.
  - *🌪 Silence senders while the group floods*: *👥 Group Hits Message Rate Limit* (12 messages in 1 minute), then *👁 Set the member as observer* for 30 minutes. The observer is the author of each message sent while the group is over the limit, not everyone in the group.

  For *🚪 When someone joins*:
  - *👁 Quarantine newcomers*: no condition, then *👁 Set the member as observer* for 60 minutes.
- **US-G15b.** As an owner, when I pick a template in the sheet *Start from a template* (US-G15), the sheet closes, the rule is added at the end of the section, named after the template — with a number when a rule already has that name (`Banned words 2`) —, as a change I can undo, and its page opens.

  The texts a template sends the member are in the *Message* field, which I can change.
- **US-G16.** As an owner, when I press *Create with AI* on the *New rule* page, I see *Create a rule with AI* with three steps and, in its footer, *Cancel* and *Add the rule*.
  1. *What should the rule do?*: I write it, e.g. `Kick anyone whose name advertises a casino`.
  2. *Copy the question*.
  3. *Paste what it answers*.
- **US-G16b.** As an owner, when I press *Copy the prompt* in *Create a rule with AI*, it copies a request with what I wrote and the conditions and actions the section's trigger takes, asking for one rule with a name, and I see `Prompt copied. Paste it into your AI chat.`
- **US-G16c.** As an owner, when I press *Copy the prompt* in *Create a rule with AI* with nothing written, I get `Describe the rule first.`
- **US-G16d.** As an owner, when I paste the AI's whole reply, a valid rule, and press *Add the rule*, beside *Cancel*, the rule is added at the end of the section, with the section's trigger, as a change I can undo, and its page opens with `Added “Casino names”. Press Apply changes when you are ready.`
- **US-G16e.** As an owner, when I press *Add the rule* with a reply with no rule, I get `No rule found in that text. Copy the AI's whole reply, or just its code block.`
- **US-G16f.** As an owner, when I press *Add the rule* with a reply with mistakes, I get `Not added — the AI's rule has problems:` and the list of them.
- **US-G16g.** As an owner, when I press *Add the rule* with a reply with several rules, I get `The answer has 3 rules — ask the AI for one.`
- **US-G16h.** As an owner, when I press *Add the rule* with nothing pasted, I get `Paste the AI's reply first.`
### Editing a rule with AI
- **US-G17.** As an owner, when I press *✨ Edit with AI* on the page of *Links from newcomers*, I see *Edit “Links from newcomers” with AI* with two steps and, in its footer, *Cancel* and *Load into the rule*.
  1. *Copy the question*.
  2. *Paste what it answers*.
- **US-G17b.** As an owner, when I press *Copy the prompt* in *Edit “Links from newcomers” with AI*, it copies a request with this rule alone and the conditions and actions its trigger takes, and I see `Prompt copied. Paste it into your AI chat.`

  Nothing else of my configuration goes into it.
- **US-G17c.** As an owner, when I paste the AI's whole reply, a valid rule, and press *Load into the rule*, beside *Cancel*, it replaces this rule, and nothing else, as a change I can undo: `Updated “Links from newcomers”. Press Apply changes when you are ready.`
- **US-G17d.** As an owner, when I press *Load into the rule* with a reply with several rules, or a whole configuration, I get `The answer has 3 rules — ask the AI for this one rule only.`
- **US-G17e.** As an owner, when I press *Load into the rule* with a reply with no rule, I get `No rule found in that text. Copy the AI's whole reply, or just its code block.`
- **US-G17f.** As an owner, when I press *Load into the rule* with a reply with mistakes, I get `Not loaded — the AI's rule has problems:` and the list of them.
- **US-G17g.** As an owner, when I press *Load into the rule* with nothing pasted, I get `Paste the AI's reply first.`
- **US-G17h.** As an owner, when I press *Undo the load* after loading a rule, the editor goes back to the rule I had before pasting, and I see `Reverted to the rule you had before pasting.`
- **US-G17i.** As an owner, when I press *Undo the load* after a later edit, it refuses with `You have edited the settings since. Use Undo in the header to step back.`
### The demo
- **US-G18.** As a person who has not invited the bot, when I open the link of the welcome (US-A1), `https://ed-asriyan.github.io/simplex-chat-group-moderator`, the editor opens on the overview of a demo group, titled **Demo group**, with `Moderation settings · Moderator Bot` under it.

  The demo group has one rule for each template of US-G15 — all with *Actions* and *Notifications* on, named after their template, in the order US-G15 lists them, each under its section — so I see what a group's rules look like. Everything of US-G1–US-G17 works on it, *Apply changes* included (US-G18c, US-G18d).
- **US-G18b.** As a person who has not invited the bot, when I open any page of the demo, I read above it `🧪 This is a demo. Everything works as it will for your own group: add rules, change them, try the AI. Nothing here reaches any group. To moderate yours, invite the bot to it as moderator or higher, and the link it sends you opens this editor on your group's rules.`
- **US-G18c.** As a person who has not invited the bot, when I press *Apply changes* in the demo after changing it, its dialog shows my changes as US-G7 says, but in the place of *Copy the link* it reads `This is a demo, so there is nothing to send. Invite the bot to your group, and the link it sends you opens this editor on your group's rules.`

  A rule that is not finished is refused as for a group (US-G7).
- **US-G18d.** As a person who has not invited the bot, when I press *Apply changes* in the demo with no change at all, its dialog reads `Nothing has changed since you opened this page.`
- **US-G18e.** As a person who has not invited the bot, when I open a link with settings but no `bot_id`, the editor opens the same demo on those settings.
### Notifications
- **US-G19.** As an owner, when I open a rule's page, I see, under *Actions*, *Notifications*, a choice of *On* and *Off*, and the one line under both switches says what the rule does by both choices, and changes as soon as I change either:
  - *Actions* on, *Notifications* on: `When the rule triggers, I notify you and execute actions`
  - *Actions* off, *Notifications* on: `When the rule triggers, I notify you but do not execute actions`
  - *Actions* on, *Notifications* off: `When the rule triggers, I execute actions but do not notify you`
  - *Actions* off, *Notifications* off: `When the rule triggers, I do nothing`

  A new rule — built myself, from a template or with AI (US-G14–US-G16) — has *Notifications* on.
- **US-G19b.** As an owner, when I pick *Off* for *Notifications*, the rule's line on the overview reads `Silent` (`Off` when *Actions* is off too).
- **US-G19c.** As an owner, when I send the change that turned a rule's notifications off (US-G7, *notifications turned off*), the bot no longer tells me about the rule (US-D2–US-D4, US-D6) and keeps the choice, so the next link from `/groups` still has it.
### An unfinished private message
- **US-G20.** As an owner, when the *Message* of a rule's *✉️ Send the member a private message* is empty — the action just added, or its text cleared —, the rule is not finished: its page shows `Write the private message to the member — the bot takes no rule with it empty.`, and the overview marks it `Incomplete`.
- **US-G20b.** As an owner, when I press *Apply changes* while the *Message* of a rule's *✉️ Send the member a private message* is empty, the dialog shows `“Warn about casinos” has no private message to the member yet. Finish it or delete it before sending.` in the place of *Copy the link* (US-G7), with *Open “Warn about casinos”*.
- **US-G20c.** As an owner, when I press *Open “Warn about casinos”* in the dialog of *Apply changes*, the rule's page opens.
- **US-G20d.** As an owner, when I write the *Message* of the rule, the rule is finished and can be sent.
### Changing a rule on its page
- **US-G21.** As an owner, when I change a rule's *When* on its page, the rule moves to the end of the other section, and a condition or action that does not work there stays where it is, marked `Doesn't work with this trigger`, until I change or remove it.
- **US-G22.** As an owner, when I press *+ Add condition* on a rule's page, a list opens of the types the rule's trigger takes, with a search and the tabs *All* — every type, grouped by subject —, *Message text*, *Links*, *Shape and size*, *Attachments*, *Member*, *Group* and *Combine*, each showing its own subject.
- **US-G23.** As an owner, when I press *+ Add action* on a rule's page, it lists the actions the rule's trigger takes.
- **US-G24.** As an owner, when I choose *Duplicate* in a rule's ⋯ menu on its page, `Links from newcomers (copy)` is added right below the rule, and its page opens.
- **US-G25.** As an owner, when I choose *Delete* in a rule's ⋯ menu on its page, the rule is deleted and I am back on the overview.
### Lists
- **US-G26.** As an owner, when I type an entry in a list and press Enter, the entry is added, and the list shows its entries one by one, each with × to remove it.

  An empty list shows its input alone.
- **US-G26b.** As an owner, when I add an entry that is already in a list, it is refused with `That entry is already in the list.`
- **US-G27.** As an owner, when I type in the filter (`filter 150 entries`) of a list longer than 20 entries, the list shows only the entries containing what I type.
- **US-G28.** As an owner, when I press *bulk edit* on a list, it turns into text, one entry per line (`One per line; applied when you click away — this is how a long list gets pasted in, or replaced wholesale. Up to 10000 entries, 100 characters each.`).
- **US-G28b.** As an owner, when I press *chips* on a list that is text, it turns back into entries.
### Types and their descriptions
- **US-G29.** As an owner, when I open a rule with a condition or action of a type this editor does not know, it shows its type as `FutureType (unknown)`, under ❓ and with no fields, and its *ⓘ* reads `This type is not in this editor's schema. It is kept as it is — leave it alone unless you mean to replace it.`

  It is sent back as it was.
- **US-G30.** As an owner, when I press *More* under a field's description, the rest of it shows, and *Less* folds it back.
- **US-G31.** As an owner, when I press *ⓘ* on a condition's or an action's row, the type's full description opens.
