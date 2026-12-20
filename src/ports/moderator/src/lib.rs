//! `moderator`'s ports: `Inbound`, what it does for the groups it is in and
//! their owners, and `Outbound`, what it needs from outside, with the value
//! types they exchange. A group is named two ways: by the messenger's id
//! (`MessengerGroupId`), which the messenger and the events use, and by the
//! bot's own (`GroupId`), which an owner's editor link carries.

use std::collections::{BTreeMap, BTreeSet};
use std::error::Error;
use std::time::Duration;

use async_trait::async_trait;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Deserializer, Serialize};

/// What happened in a group the bot is in.
#[derive(Clone, Debug)]
pub enum GroupEvent {
    /// A member posted a message, or edited one. [US-D1, US-D8]
    MessagePosted(GroupMessage),
    /// A member joined. [US-D6]
    MemberJoined(MemberJoin),
    /// The bot was removed from the group, or the group was deleted: what the
    /// bot keeps about it is dropped. [US-B6]
    RemovedFromGroup { group_id: MessengerGroupId },
}

/// A group as its owner knows it: the bot's id for it, and its name.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GroupSummary {
    pub id: GroupId,
    pub name: String,
}

#[async_trait]
pub trait Inbound: Send + Sync {
    /// Checks a message or a join against the group's rules and carries out
    /// what they call for, or forgets a group the bot was removed from.
    async fn handle_group_event(&self, event: GroupEvent) -> Result<(), Err>;

    /// Makes the members whose observer time is up members again. [US-F2c]
    async fn run_due_restores(&self, now: DateTime<Utc>) -> Result<(), Err>;

    /// Joins a group its owner invited the bot to, and registers it to them.
    /// [US-B1, US-B3]
    async fn try_join_group(
        &self,
        owner_id: UserId,
        group: MessengerGroup,
    ) -> Result<GroupSummary, Err>;

    /// The groups `owner_id` owns. [US-B4]
    async fn get_groups(&self, owner_id: UserId) -> Result<Vec<GroupSummary>, Err>;

    /// The group's configuration, as the editor link carries it: the rules
    /// JSON. Refused to anyone but the group's owner. [US-B4]
    async fn get_config_json(&self, owner_id: UserId, group_id: GroupId) -> Result<String, Err>;

    /// Checks the rules JSON an owner sent and saves it, or refuses it with
    /// what is wrong, in the owner's words; refused to anyone but the group's
    /// owner. [US-C1, US-C2, US-C3, US-C4]
    async fn set_config_json(
        &self,
        owner_id: UserId,
        group_id: GroupId,
        json: String,
    ) -> Result<(), Err>;
}

#[async_trait]
pub trait Outbound: Send + Sync {
    // ---- the owner [US-D2] ----

    async fn notify_moderation(
        &self,
        owner_id: UserId,
        group: GroupSummary,
        report: ModerationReport,
    ) -> Result<(), Err>;

    // ---- the group, in the messenger ----

    async fn delete_message(
        &self,
        group_id: MessengerGroupId,
        message_id: MessageId,
    ) -> Result<(), Err>;
    async fn kick_member(
        &self,
        group_id: MessengerGroupId,
        member_id: UserId,
        delete_all_messages: bool,
    ) -> Result<(), Err>;
    /// A message in the member's support chat with the group's moderators.
    async fn send_member_message(
        &self,
        group_id: MessengerGroupId,
        member_id: UserId,
        text: String,
    ) -> Result<(), Err>;
    async fn set_member_role(
        &self,
        group_id: MessengerGroupId,
        member_id: UserId,
        role: GroupMemberRole,
    ) -> Result<(), Err>;
    async fn join_group(&self, group_id: MessengerGroupId) -> Result<MessengerGroupId, Err>;

    // ---- the groups, their owners and their rules ----

    /// Registers the group to its owner, or names it anew; the group's own id.
    async fn save_owner(
        &self,
        messenger_group_id: MessengerGroupId,
        name: String,
        owner_id: UserId,
    ) -> Result<GroupId, Err>;
    async fn get_owner_by_messenger_id(
        &self,
        messenger_group_id: MessengerGroupId,
    ) -> Result<Option<UserId>, Err>;
    async fn get_groups_by_owner_id(&self, owner_id: UserId) -> Result<Vec<Group>, Err>;
    async fn get_owner_by_id(&self, group_id: GroupId) -> Result<Option<UserId>, Err>;
    async fn set_group_name(
        &self,
        messenger_group_id: MessengerGroupId,
        name: String,
    ) -> Result<(), Err>;
    async fn get_group_by_messenger_id(
        &self,
        messenger_group_id: MessengerGroupId,
    ) -> Result<Option<Group>, Err>;
    /// The group's rules, as they were saved, in their order.
    async fn get_group_rules(&self, group_id: GroupId) -> Result<Vec<RuleDraft>, Err>;
    async fn get_group_rules_by_messenger_id(
        &self,
        messenger_group_id: MessengerGroupId,
    ) -> Result<Vec<RuleDraft>, Err>;
    /// Replaces the group's rules with `rules`, in their order.
    async fn set_group_rules(&self, group_id: GroupId, rules: Vec<RuleDraft>) -> Result<(), Err>;
    async fn delete_group_data(&self, messenger_group_id: MessengerGroupId) -> Result<(), Err>;

    // ---- the members the bot owes a restore to [US-F2c] ----

    async fn save_restore(
        &self,
        messenger_group_id: MessengerGroupId,
        member_id: UserId,
        execute_at: DateTime<Utc>,
    ) -> Result<(), Err>;
    async fn delete_restores_for_member(
        &self,
        messenger_group_id: MessengerGroupId,
        member_id: UserId,
    ) -> Result<(), Err>;
    async fn list_due_restores(
        &self,
        now: DateTime<Utc>,
    ) -> Result<Vec<ScheduledMemberRestore>, Err>;
    /// Drops a restore, unless it was rescheduled past `execute_at` meanwhile.
    async fn delete_restore(&self, id: i64, execute_at: DateTime<Utc>) -> Result<(), Err>;

    // ---- what the members and the groups did lately, each kept for `ttl` ----

    async fn record_author_message(
        &self,
        group_id: MessengerGroupId,
        author_id: UserId,
        timestamp: DateTime<Utc>,
        ttl: Duration,
    ) -> Result<(), Err>;
    async fn count_author_messages_since(
        &self,
        group_id: MessengerGroupId,
        author_id: UserId,
        since: DateTime<Utc>,
        now: DateTime<Utc>,
    ) -> Result<u32, Err>;
    async fn record_author_characters(
        &self,
        group_id: MessengerGroupId,
        author_id: UserId,
        timestamp: DateTime<Utc>,
        character_count: u32,
        ttl: Duration,
    ) -> Result<(), Err>;
    async fn sum_author_characters_since(
        &self,
        group_id: MessengerGroupId,
        author_id: UserId,
        since: DateTime<Utc>,
        now: DateTime<Utc>,
    ) -> Result<u32, Err>;
    async fn record_author_lines(
        &self,
        group_id: MessengerGroupId,
        author_id: UserId,
        timestamp: DateTime<Utc>,
        line_count: u32,
        ttl: Duration,
    ) -> Result<(), Err>;
    async fn sum_author_lines_since(
        &self,
        group_id: MessengerGroupId,
        author_id: UserId,
        since: DateTime<Utc>,
        now: DateTime<Utc>,
    ) -> Result<u32, Err>;
    async fn record_author_moderation(
        &self,
        group_id: MessengerGroupId,
        author_id: UserId,
        timestamp: DateTime<Utc>,
        ttl: Duration,
    ) -> Result<(), Err>;
    async fn count_author_moderations_since(
        &self,
        group_id: MessengerGroupId,
        author_id: UserId,
        since: DateTime<Utc>,
        now: DateTime<Utc>,
    ) -> Result<u32, Err>;
    async fn record_group_message(
        &self,
        group_id: MessengerGroupId,
        timestamp: DateTime<Utc>,
        ttl: Duration,
    ) -> Result<(), Err>;
    async fn count_group_messages_since(
        &self,
        group_id: MessengerGroupId,
        since: DateTime<Utc>,
        now: DateTime<Utc>,
    ) -> Result<u32, Err>;
    async fn record_group_characters(
        &self,
        group_id: MessengerGroupId,
        timestamp: DateTime<Utc>,
        character_count: u32,
        ttl: Duration,
    ) -> Result<(), Err>;
    async fn sum_group_characters_since(
        &self,
        group_id: MessengerGroupId,
        since: DateTime<Utc>,
        now: DateTime<Utc>,
    ) -> Result<u32, Err>;
    async fn record_group_lines(
        &self,
        group_id: MessengerGroupId,
        timestamp: DateTime<Utc>,
        line_count: u32,
        ttl: Duration,
    ) -> Result<(), Err>;
    async fn sum_group_lines_since(
        &self,
        group_id: MessengerGroupId,
        since: DateTime<Utc>,
        now: DateTime<Utc>,
    ) -> Result<u32, Err>;

    // ---- the group's latest messages, for an instruction to read [US-E26e] ----

    /// Keeps `message`, and at most `keep` of the group's latest messages.
    async fn remember_message(
        &self,
        group_id: MessengerGroupId,
        message: RecentGroupMessage,
        keep: u32,
    ) -> Result<(), Err>;
    async fn remember_edit(
        &self,
        group_id: MessengerGroupId,
        message: RecentGroupMessage,
    ) -> Result<(), Err>;
    async fn forget_message(
        &self,
        group_id: MessengerGroupId,
        message_id: MessageId,
    ) -> Result<(), Err>;
    /// Up to `count` of the messages posted before `message_id`, oldest first.
    async fn messages_before(
        &self,
        group_id: MessengerGroupId,
        message_id: MessageId,
        count: u32,
        now: DateTime<Utc>,
    ) -> Result<Vec<RecentGroupMessage>, Err>;

    // ---- the AI providers, with the owner's own keys [US-E25b, US-E26b, US-C4] ----

    async fn classify(
        &self,
        api_key: String,
        text: String,
        retry: ApiRetry,
    ) -> Result<OpenAiModerationResult, Err>;
    async fn verify_openai_key(&self, api_key: String) -> KeyCheck;
    #[allow(clippy::too_many_arguments)]
    async fn matches_instruction(
        &self,
        api_key: String,
        model: String,
        instruction: String,
        author_name: String,
        text: String,
        context: Vec<InstructionContextMessage>,
        retry: ApiRetry,
    ) -> Result<OpenRouterInstructionVerdict, Err>;
    async fn verify_openrouter_model(&self, api_key: String, model: String) -> KeyCheck;
}

pub type MessengerGroupId = i64;

pub type GroupId = i64;

pub type MessageId = i64;

pub type UserId = i64;

pub type Err = Box<dyn Error + Send + Sync>;

#[derive(Clone, Debug)]
pub struct Group {
    pub id: GroupId,
    pub owner_id: UserId,
    pub name: String,
}

#[derive(Clone, Debug, Default)]
pub struct MessengerGroup {
    pub id: MessengerGroupId,
    pub name: String,
}

/// What a message carries besides its text. The messenger sends one attachment
/// per message, with the caption as the message text, so this is one kind and
/// not a list.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MessageAttachment {
    Image,
    Video,
    Voice,
    File,
}

#[derive(Clone, Debug, Default)]
pub struct GroupMessage {
    pub group: MessengerGroup,
    pub message_id: MessageId,
    pub author_id: UserId,
    /// The name the author chose for themselves, as other members see it. Not
    /// unique and not stable: it identifies nobody, `author_id` does.
    pub author_name: String,
    /// The full name of the author's profile, empty when they set none. With
    /// `author_name` it is what the name conditions read (US-E31, US-E32).
    pub author_full_name: String,
    pub text: String,
    /// What the message carries besides its text; `None` for a plain text
    /// message. An attachment's caption is the `text` above, so a picture with
    /// no caption is a message with an attachment and blank text.
    pub attachment: Option<MessageAttachment>,
    pub timestamp: DateTime<Utc>,
    /// When the author joined the group, if known. Only members who joined
    /// after the bot have a known join time; for everyone who was already there
    /// when the bot joined this is `None`.
    pub author_joined_at: Option<DateTime<Utc>>,
    /// An edit of a message already posted, rather than a new message. It is
    /// moderated like any other message — an edit into a banned word is still
    /// caught — but it is not new traffic, so it feeds no rate limit counter.
    /// `timestamp` is then when the edit was made.
    pub is_edit: bool,
}

/// Someone who joined a group the bot moderates, as a member or an observer
/// (US-D6).
#[derive(Clone, Debug, Default)]
pub struct MemberJoin {
    pub group: MessengerGroup,
    /// The member, as the group knows them: the id a kick or a role change
    /// takes, the same one their messages carry as `GroupMessage::author_id`.
    pub member_id: UserId,
    /// The name the member chose for themselves, as other members see it.
    pub display_name: String,
    /// The full name of their profile, empty when they set none. With
    /// `display_name` it is what the name conditions read (US-E31, US-E32).
    pub full_name: String,
    /// When they joined: the time the rules are checked at, and the one a
    /// timed observer restriction runs from (US-F2).
    pub timestamp: DateTime<Utc>,
}

/// What made the bot check a group's rules, with what the owner is shown of
/// it: the message, or nothing more than that someone joined.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TriggerEvent {
    /// A member's message, quoted from `message` (US-D2).
    MessagePosted { message: String },
    /// Someone joined (US-D6).
    MemberJoined,
}

/// What the matched rules with *Notifications* on called for about one message
/// or one join, for the owner (US-D2, US-D4, US-D6). Only those rules are in
/// it: a matched rule with *Notifications* off is neither named nor are its
/// actions, though they were carried out.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ModerationReport {
    pub event: TriggerEvent,
    /// The display name of the message's author, or of the person who joined.
    pub member_name: String,
    /// What was carried out for the rules with *Actions* on, merged (US-F4),
    /// in the order it was carried out.
    pub performed: Vec<ModerationAction>,
    /// What the rules with *Actions* off would have carried out, merged and in
    /// that order, less what `performed` already covers (US-D4).
    pub would_perform: Vec<ModerationAction>,
    /// One per matched rule, in the order of the rules.
    pub reasons: Vec<RuleReason>,
}

/// Why one rule matched, as the owner is told (US-D2, US-D4, US-D6): the
/// rule's name, if it has one, what matched — the condition's reason, or, for
/// a join rule with no condition, that it matches everyone who joins — and
/// whether the rule's actions are on, a rule with them off being marked so.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RuleReason {
    pub rule_name: Option<String>,
    pub reason: String,
    pub actions_on: bool,
}

/// The roles the bot moves a member between.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GroupMemberRole {
    Member,
    Observer,
}

/// A member the bot still owes a restore to: it made them an observer for a
/// limited time, and at `execute_at` that time is up.
#[derive(Clone, Debug)]
pub struct ScheduledMemberRestore {
    pub id: i64,
    pub messenger_group_id: MessengerGroupId,
    pub member_id: UserId,
    pub execute_at: DateTime<Utc>,
}

/// What the provider — OpenAI or OpenRouter — said about an API key an owner
/// is saving.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KeyCheck {
    /// The key can make the request the condition will make.
    Valid,
    /// The provider does not know the key (401): mistyped, revoked or
    /// disabled.
    Rejected,
    /// The key exists but may not make that request (403): an OpenAI key
    /// without the Moderations permission, or an OpenRouter key whose
    /// guardrail does not allow the model.
    Forbidden,
    /// The account behind the key cannot pay (OpenAI: 429
    /// `insufficient_quota`; OpenRouter: 402, or the key's own credit limit is
    /// spent). Retrying does not help.
    QuotaExceeded,
    /// The model cannot be asked this way (400/404): a model the provider
    /// retired, or one that has no endpoint left taking the request.
    ModelUnavailable,
    /// The provider could not be asked: network trouble, 5xx, rate limiting,
    /// or an answer that could not be read. Says nothing about the key itself.
    Unreachable,
}

/// A model's answer about one message: whether it is what the owner's
/// instruction describes, and the model's own one-sentence reason.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OpenRouterInstructionVerdict {
    pub matches: bool,
    pub reason: String,
}

/// One of a group's latest messages, kept for an OpenRouter instruction to
/// read as context. `timestamp` is when it was posted, or last edited.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RecentGroupMessage {
    pub message_id: MessageId,
    pub author_id: UserId,
    pub author_name: String,
    pub text: String,
    pub attachment: Option<MessageAttachment>,
    pub timestamp: DateTime<Utc>,
}

/// An earlier message as it is sent to a model: read for context, not judged.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct InstructionContextMessage {
    pub author_name: String,
    pub text: String,
    pub attachment: Option<MessageAttachment>,
}

/// How hard a condition tries its provider — OpenAI or OpenRouter — before
/// reading a failure as "no verdict": `max_attempts` calls in all (1 means no
/// retry), `retry_delay_seconds` apart. Only a failure that can pass — the
/// provider's trouble, a timeout, rate limiting — is tried again.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct ApiRetry {
    #[serde(default = "default_max_attempts")]
    pub max_attempts: u32,
    #[serde(default = "default_retry_delay_seconds")]
    pub retry_delay_seconds: u32,
}

fn default_max_attempts() -> u32 {
    3
}

fn default_retry_delay_seconds() -> u32 {
    1
}

impl Default for ApiRetry {
    fn default() -> Self {
        Self {
            max_attempts: default_max_attempts(),
            retry_delay_seconds: default_retry_delay_seconds(),
        }
    }
}

/// One of the categories `omni-moderation-latest` scores a text in.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum OpenAiCategory {
    Sexual,
    SexualMinors,
    Harassment,
    HarassmentThreatening,
    Hate,
    HateThreatening,
    Illicit,
    IllicitViolent,
    SelfHarm,
    SelfHarmIntent,
    SelfHarmInstructions,
    Violence,
    ViolenceGraphic,
}

/// What makes one category match.
///
/// On the wire (the rules JSON) it is `"off"`, `"openai"` or an integer
/// percentage, which is what the editor's select-or-number control produces.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(try_from = "TriggerWire", into = "TriggerWire")]
pub enum CategoryTrigger {
    /// The category is ignored. The default for a field missing from the JSON:
    /// deleting a message the owner did not ask to delete is worse than
    /// missing one.
    #[default]
    Off,
    /// Matches when OpenAI itself flags the category.
    OpenAiDecides,
    /// Matches when OpenAI's score for the category, as a percentage, is at
    /// least this. Valid values are 1..=100; others are rejected on save.
    MinScorePercent(u8),
}

#[derive(Serialize, Deserialize)]
#[serde(untagged)]
enum TriggerWire {
    Word(String),
    Percent(u8),
}

impl TryFrom<TriggerWire> for CategoryTrigger {
    type Error = String;

    fn try_from(wire: TriggerWire) -> Result<Self, Self::Error> {
        match wire {
            TriggerWire::Word(word) => match word.as_str() {
                "off" => Ok(Self::Off),
                "openai" => Ok(Self::OpenAiDecides),
                other => Err(format!(
                    "unknown category trigger '{other}', expected \"off\", \"openai\" or a percentage"
                )),
            },
            TriggerWire::Percent(percent) => Ok(Self::MinScorePercent(percent)),
        }
    }
}

impl From<CategoryTrigger> for TriggerWire {
    fn from(trigger: CategoryTrigger) -> Self {
        match trigger {
            CategoryTrigger::Off => Self::Word("off".to_string()),
            CategoryTrigger::OpenAiDecides => Self::Word("openai".to_string()),
            CategoryTrigger::MinScorePercent(percent) => Self::Percent(percent),
        }
    }
}

/// The owner's trigger for every category. Field names are
/// [`OpenAiCategory::name`]; a field missing from the JSON is `Off`.
///
/// A setting of `FlaggedByOmniModeration` rather than something a port
/// carries: it lives here because the repository adapter reads and writes it,
/// and a condition's own module exports nothing but the condition.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct OpenAiCategoryTriggers {
    #[serde(default)]
    pub sexual: CategoryTrigger,
    #[serde(default)]
    pub sexual_minors: CategoryTrigger,
    #[serde(default)]
    pub harassment: CategoryTrigger,
    #[serde(default)]
    pub harassment_threatening: CategoryTrigger,
    #[serde(default)]
    pub hate: CategoryTrigger,
    #[serde(default)]
    pub hate_threatening: CategoryTrigger,
    #[serde(default)]
    pub illicit: CategoryTrigger,
    #[serde(default)]
    pub illicit_violent: CategoryTrigger,
    #[serde(default)]
    pub self_harm: CategoryTrigger,
    #[serde(default)]
    pub self_harm_intent: CategoryTrigger,
    #[serde(default)]
    pub self_harm_instructions: CategoryTrigger,
    #[serde(default)]
    pub violence: CategoryTrigger,
    #[serde(default)]
    pub violence_graphic: CategoryTrigger,
}

/// OpenAI's verdict on one text, in this context's own terms.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct OpenAiModerationResult {
    /// The categories OpenAI flagged by its own thresholds.
    pub flagged: BTreeSet<OpenAiCategory>,
    /// OpenAI's score per category, 0.0..=1.0. A category missing here scores 0.
    pub scores: BTreeMap<OpenAiCategory, f64>,
}

/// A rule as an owner writes it, in the rules JSON: `{"name": ..., "trigger":
/// ..., "enabled": ..., "notify": ..., "condition": {...}, "actions": [...]}`.
/// A missing `trigger` is a message rule, a missing `enabled` or `notify` a
/// switch that is on, and a missing `name` or `condition` is none.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct RuleDraft {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Written only when it is not the default, so a message rule reads as it
    /// always has.
    #[serde(default, skip_serializing_if = "is_default_trigger")]
    pub trigger: Trigger,
    /// Written only when the rule's actions are off.
    #[serde(default = "enabled_by_default", skip_serializing_if = "is_enabled")]
    pub enabled: bool,
    /// Written only when the rule's notifications are off.
    #[serde(default = "enabled_by_default", skip_serializing_if = "is_enabled")]
    pub notify: bool,
    pub actions: Vec<ModerationAction>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub condition: Option<ModerationCondition>,
}

fn is_default_trigger(trigger: &Trigger) -> bool {
    *trigger == Trigger::default()
}

fn is_enabled(enabled: &bool) -> bool {
    *enabled
}

fn enabled_by_default() -> bool {
    true
}

/// What makes the bot check a rule (US-D1, US-D6): the rule's `trigger` in the
/// rules JSON and the database.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Trigger {
    /// A member sends a message, or edits one (US-D1). Checked on the
    /// `GroupMessage`; [`message_posted`].
    #[default]
    MessagePosted,
    /// Someone joins the group as a member or an observer (US-D6). Checked on
    /// the `MemberJoin`; [`member_joined`].
    MemberJoined,
}

// ---- the rules, as an owner writes them

/// A condition as an owner writes it: any leaf, in any place.
///
/// Names describe what the message *is*, never what the owner thinks of
/// it ("contains words", not "contains banned words"): the same
/// condition can sit under a `Not`, where a judgement baked into the
/// name would read backwards.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(tag = "type")]
pub enum ModerationCondition {
    /// Matches when **every** nested condition matches.
    All { conditions: Vec<ModerationCondition> },
    /// Matches when **at least one** nested condition matches.
    Any { conditions: Vec<ModerationCondition> },
    /// Matches when the nested condition does **not** match.
    Not { condition: Box<ModerationCondition> },
    ContainsWords(ContainsWords),
    MatchesExactMessage(MatchesExactMessage),
    MatchesRegex(MatchesRegex),
    ContainsRepeatedSequence(ContainsRepeatedSequence),
    ContainsLinksInList(ContainsLinksInList),
    ContainsLinksOutsideList(ContainsLinksOutsideList),
    ContainsLinksOutsideTop100(ContainsLinksOutsideTop100),
    IsBlank(IsBlank),
    ContainsInvisibleCharacters(ContainsInvisibleCharacters),
    ContainsImage(ContainsImage),
    ContainsVideo(ContainsVideo),
    ContainsVoiceMessage(ContainsVoiceMessage),
    ContainsFile(ContainsFile),
    ExceedsMaxCharacters(ExceedsMaxCharacters),
    ExceedsMaxWords(ExceedsMaxWords),
    ExceedsMaxLines(ExceedsMaxLines),
    AuthorHitsMessageRateLimit(AuthorHitsMessageRateLimit),
    AuthorHitsCharacterRateLimit(AuthorHitsCharacterRateLimit),
    AuthorHitsLineRateLimit(AuthorHitsLineRateLimit),
    AuthorHitsModerationRateLimit(AuthorHitsModerationRateLimit),
    GroupHitsMessageRateLimit(GroupHitsMessageRateLimit),
    GroupHitsCharacterRateLimit(GroupHitsCharacterRateLimit),
    GroupHitsLineRateLimit(GroupHitsLineRateLimit),
    AuthorJoinedRecently(AuthorJoinedRecently),
    MemberNameContainsWords(MemberNameContainsWords),
    MemberNameContainsLinksOutsideList(MemberNameContainsLinksOutsideList),
    FlaggedByOmniModeration(FlaggedByOmniModeration),
    FlaggedByOpenRouterInstruction(FlaggedByOpenRouterInstruction),
}

/// An action as an owner writes it: any action. Not `Copy`: an action
/// may carry the owner's text (`SendMemberMessage`, US-F5).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type")]
pub enum ModerationAction {
    SendMemberMessage(SendMemberMessage),
    ModerateMessage(ModerateMessage),
    SetAuthorObserver(SetAuthorObserver),
    KickAuthor(KickAuthor),
}

/// Reads a missing or `null` count or window as 0, which the author's rate
/// limits take as "disabled": rules saved before those fields existed carry
/// them as `null`.
fn zero_if_null<'de, D>(deserializer: D) -> Result<u32, D::Error>
where
    D: Deserializer<'de>,
{
    let opt = Option::<u32>::deserialize(deserializer)?;
    Ok(opt.unwrap_or(0))
}

// ---- the conditions

/// The message contains any of `keywords`, seen through obfuscation.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct ContainsWords {
    pub keywords: Vec<String>,
}

/// The whole message equals one of `messages`.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct MatchesExactMessage {
    pub messages: Vec<String>,
    pub case_sensitive: bool,
}

/// The message matches any of `patterns`.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct MatchesRegex {
    pub patterns: Vec<String>,
}

/// Some sequence of at least `min_length` characters appears at least
/// `min_repeats` times in a row.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct ContainsRepeatedSequence {
    pub min_repeats: u32,
    pub min_length: u32,
}

/// The message links to a domain covered by `domains`.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct ContainsLinksInList {
    pub domains: Vec<String>,
}

/// The message links to a domain not covered by `domains`. An empty list
/// makes every link match.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct ContainsLinksOutsideList {
    pub domains: Vec<String>,
}

/// The message links to a domain covered neither by the built-in top-100
/// list nor by `domains`.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct ContainsLinksOutsideTop100 {
    pub domains: Vec<String>,
}

/// The message consists only of whitespace, line breaks and invisible
/// characters, or has no characters at all — and carries nothing else. A
/// message with an attachment is never blank, however empty its caption
/// is: a picture is not an empty message, it is a picture.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct IsBlank {}

/// The message contains at least one invisible character.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct ContainsInvisibleCharacters {}

/// The message carries a picture. Its caption, if any, is the message text,
/// so the text conditions describe the caption.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct ContainsImage {}

/// The message carries a video.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct ContainsVideo {}

/// The message carries a voice message.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct ContainsVoiceMessage {}

/// The message carries a file that is not a picture, video or voice
/// message — those have conditions of their own.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct ContainsFile {}

/// The message is longer than `max_characters` characters.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct ExceedsMaxCharacters {
    pub max_characters: u32,
}

/// The message has more than `max_words` words.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct ExceedsMaxWords {
    pub max_words: u32,
}

/// The message takes more than `max_lines` lines, with every line longer
/// than `chars_per_line` characters counted as several (0: no wrapping).
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct ExceedsMaxLines {
    pub max_lines: u32,
    pub chars_per_line: u32,
}

/// The author sent at least `message_count` messages in the last
/// `time_window_minutes`, this one included. 0 in either disables it.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct AuthorHitsMessageRateLimit {
    #[serde(default, deserialize_with = "zero_if_null")]
    pub message_count: u32,
    #[serde(default, deserialize_with = "zero_if_null")]
    pub time_window_minutes: u32,
}

/// The author wrote at least `character_count` characters in the last
/// `time_window_minutes`, this message's own characters included. 0 in
/// either disables it.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct AuthorHitsCharacterRateLimit {
    #[serde(default, deserialize_with = "zero_if_null")]
    pub character_count: u32,
    #[serde(default, deserialize_with = "zero_if_null")]
    pub time_window_minutes: u32,
}

/// The author's messages took at least `line_count` lines on screen in the
/// last `time_window_minutes`, this message's own lines included, with
/// every line longer than `chars_per_line` characters counted as several
/// (0: no wrapping). 0 in the count or the window disables it.
///
/// Each message is counted once, when it arrives, with the width configured
/// then: the counter keeps a total, not the messages, so changing the width
/// only affects messages that come after it.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct AuthorHitsLineRateLimit {
    #[serde(default, deserialize_with = "zero_if_null")]
    pub line_count: u32,
    #[serde(default, deserialize_with = "zero_if_null")]
    pub time_window_minutes: u32,
    #[serde(default, deserialize_with = "zero_if_null")]
    pub chars_per_line: u32,
}

/// At least `message_count` of the author's messages were moderated in the
/// last `time_window_minutes`, this one included if another rule moderates
/// it. 0 in either disables it.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct AuthorHitsModerationRateLimit {
    #[serde(default, deserialize_with = "zero_if_null")]
    pub message_count: u32,
    #[serde(default, deserialize_with = "zero_if_null")]
    pub time_window_minutes: u32,
}

/// The group received at least `message_count` messages in the last
/// `time_window_minutes`, from all its members, this one included.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct GroupHitsMessageRateLimit {
    pub message_count: u32,
    pub time_window_minutes: u32,
}

/// The group's members wrote at least `character_count` characters in the
/// last `time_window_minutes`, all together, this message's own characters
/// included.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct GroupHitsCharacterRateLimit {
    pub character_count: u32,
    pub time_window_minutes: u32,
}

/// The group's messages took at least `line_count` lines on screen in the
/// last `time_window_minutes`, from all its members, this message's own
/// lines included, with every line longer than `chars_per_line` characters
/// counted as several (0: no wrapping). Counted like
/// `AuthorHitsLineRateLimit`, on a counter of its own.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct GroupHitsLineRateLimit {
    pub line_count: u32,
    pub time_window_minutes: u32,
    pub chars_per_line: u32,
}

/// The author joined the group less than `time_window_minutes` ago. Never
/// matches members who were already in the group when the bot joined,
/// since their join time is unknown.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct AuthorJoinedRecently {
    pub time_window_minutes: u32,
}

/// The member's name contains any of `keywords` as a whole word or phrase,
/// seen through obfuscation (US-E31b).
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct MemberNameContainsWords {
    pub keywords: Vec<String>,
}

/// The member's name links to a domain not covered by `domains`. An empty
/// list makes every link match (US-E32c).
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct MemberNameContainsLinksOutsideList {
    pub domains: Vec<String>,
}

/// OpenAI's moderation model, asked with the owner's own `api_key`, trips
/// at least one of the owner's per-category `triggers`. Sends the message
/// text to OpenAI; a message with no text is never sent and never matches.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct FlaggedByOmniModeration {
    pub api_key: String,
    #[serde(flatten)]
    pub triggers: OpenAiCategoryTriggers,
    #[serde(flatten)]
    pub retry: ApiRetry,
}

/// A `model` on OpenRouter, asked with the owner's own OpenRouter
/// `api_key` and given the owner's `instruction`, answers that the message
/// is what the instruction describes. Sends the message text to OpenRouter
/// and the provider it routes to, together with up to `context_messages`
/// of the group's messages that came before it, for the model to read but
/// not judge; a message with no text is never sent and never matches.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct FlaggedByOpenRouterInstruction {
    pub api_key: String,
    pub model: String,
    pub instruction: String,
    #[serde(default)]
    pub context_messages: u32,
    #[serde(flatten)]
    pub retry: ApiRetry,
}

// ---- the actions

/// Sends the author `text`, exactly as the owner wrote it, in SimpleX Markdown
/// (US-F5). An empty text, or one longer than [`MAX_MEMBER_MESSAGE_CHARS`], is
/// refused when the owner saves the rule (US-C2). A message to the member
/// covers another one, so the member gets the first matched rule's alone
/// (US-F4). When it cannot reach the member, the rule's other actions are
/// carried out all the same, and the owner's notification names it as sent
/// (US-F6, US-D2).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SendMemberMessage {
    pub text: String,
}

/// Deletes the message that matched, and nothing else.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ModerateMessage {}

/// Makes the author an observer, who can read the group but not write to it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SetAuthorObserver {
    /// How long the author stays an observer before the bot restores them to
    /// member. `0` restricts them indefinitely, with no restore scheduled.
    #[serde(default)]
    pub duration_minutes: u32,
}

/// Removes the author from the group, optionally with everything they wrote.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct KickAuthor {
    /// Whether to delete every message the author has sent in the group, as
    /// opposed to leaving their history in place.
    #[serde(default)]
    pub delete_all_messages: bool,
}
