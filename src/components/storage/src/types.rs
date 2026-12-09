//! The types `storage` keeps: the groups, the members owed a restore, and
//! each group's rules as the owner wrote them, one table per kind of
//! condition and action.

use chrono::{DateTime, Utc};
use std::error::Error;

pub type Err = Box<dyn Error + Send + Sync>;
pub type MessengerGroupId = i64;
pub type GroupId = i64;
pub type UserId = i64;

#[derive(Clone, Debug)]
pub struct Group {
    pub id: GroupId,
    pub owner_id: UserId,
    pub name: String,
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

/// How hard a condition tries its provider — OpenAI or OpenRouter — before
/// reading a failure as "no verdict": `max_attempts` calls in all (1 means no
/// retry), `retry_delay_seconds` apart. Only a failure that can pass — the
/// provider's trouble, a timeout, rate limiting — is tried again.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ApiRetry {
    pub max_attempts: u32,
    pub retry_delay_seconds: u32,
}

impl Default for ApiRetry {
    fn default() -> Self {
        Self {
            max_attempts: 3,
            retry_delay_seconds: 1,
        }
    }
}

/// One of the categories `omni-moderation-latest` scores a text in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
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

impl OpenAiCategory {
    /// Every category, in the order reasons list them.
    pub const ALL: [Self; 13] = [
        Self::Sexual,
        Self::SexualMinors,
        Self::Harassment,
        Self::HarassmentThreatening,
        Self::Hate,
        Self::HateThreatening,
        Self::Illicit,
        Self::IllicitViolent,
        Self::SelfHarm,
        Self::SelfHarmIntent,
        Self::SelfHarmInstructions,
        Self::Violence,
        Self::ViolenceGraphic,
    ];

    /// The name OpenAI's API uses for this category, e.g. `hate/threatening`.
    pub fn api_name(self) -> &'static str {
        match self {
            Self::Sexual => "sexual",
            Self::SexualMinors => "sexual/minors",
            Self::Harassment => "harassment",
            Self::HarassmentThreatening => "harassment/threatening",
            Self::Hate => "hate",
            Self::HateThreatening => "hate/threatening",
            Self::Illicit => "illicit",
            Self::IllicitViolent => "illicit/violent",
            Self::SelfHarm => "self-harm",
            Self::SelfHarmIntent => "self-harm/intent",
            Self::SelfHarmInstructions => "self-harm/instructions",
            Self::Violence => "violence",
            Self::ViolenceGraphic => "violence/graphic",
        }
    }

    /// The name used in the rules JSON and in the database, e.g.
    /// `hate_threatening`: the API's names carry slashes and dashes, which make
    /// poor field names.
    pub fn name(self) -> &'static str {
        match self {
            Self::Sexual => "sexual",
            Self::SexualMinors => "sexual_minors",
            Self::Harassment => "harassment",
            Self::HarassmentThreatening => "harassment_threatening",
            Self::Hate => "hate",
            Self::HateThreatening => "hate_threatening",
            Self::Illicit => "illicit",
            Self::IllicitViolent => "illicit_violent",
            Self::SelfHarm => "self_harm",
            Self::SelfHarmIntent => "self_harm_intent",
            Self::SelfHarmInstructions => "self_harm_instructions",
            Self::Violence => "violence",
            Self::ViolenceGraphic => "violence_graphic",
        }
    }

    /// The category whose [`Self::name`] is `name`, if any.
    pub fn from_name(name: &str) -> Option<Self> {
        Self::ALL
            .into_iter()
            .find(|category| category.name() == name)
    }

    /// The category whose [`Self::api_name`] is `api_name`, if any. Categories
    /// OpenAI adds later are unknown here and come back as `None`.
    pub fn from_api_name(api_name: &str) -> Option<Self> {
        Self::ALL
            .into_iter()
            .find(|category| category.api_name() == api_name)
    }
}

/// What makes one category match.
///
/// On the wire (the rules JSON) it is `"off"`, `"openai"` or an integer
/// percentage, which is what the editor's select-or-number control produces.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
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

/// The owner's trigger for every category. Field names are
/// [`OpenAiCategory::name`]; a field missing from the JSON is `Off`.
///
/// A setting of `FlaggedByOmniModeration` rather than something a port
/// carries: it lives here because the repository adapter reads and writes it,
/// and a condition's own module exports nothing but the condition.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct OpenAiCategoryTriggers {
    pub sexual: CategoryTrigger,
    pub sexual_minors: CategoryTrigger,
    pub harassment: CategoryTrigger,
    pub harassment_threatening: CategoryTrigger,
    pub hate: CategoryTrigger,
    pub hate_threatening: CategoryTrigger,
    pub illicit: CategoryTrigger,
    pub illicit_violent: CategoryTrigger,
    pub self_harm: CategoryTrigger,
    pub self_harm_intent: CategoryTrigger,
    pub self_harm_instructions: CategoryTrigger,
    pub violence: CategoryTrigger,
    pub violence_graphic: CategoryTrigger,
}

impl OpenAiCategoryTriggers {
    /// Every category set to `trigger`.
    pub fn all(trigger: CategoryTrigger) -> Self {
        let mut triggers = Self::default();
        for category in OpenAiCategory::ALL {
            triggers.set(category, trigger);
        }
        triggers
    }

    pub fn get(&self, category: OpenAiCategory) -> CategoryTrigger {
        *self.field(category)
    }

    pub fn set(&mut self, category: OpenAiCategory, trigger: CategoryTrigger) {
        *self.field_mut(category) = trigger;
    }

    fn field(&self, category: OpenAiCategory) -> &CategoryTrigger {
        match category {
            OpenAiCategory::Sexual => &self.sexual,
            OpenAiCategory::SexualMinors => &self.sexual_minors,
            OpenAiCategory::Harassment => &self.harassment,
            OpenAiCategory::HarassmentThreatening => &self.harassment_threatening,
            OpenAiCategory::Hate => &self.hate,
            OpenAiCategory::HateThreatening => &self.hate_threatening,
            OpenAiCategory::Illicit => &self.illicit,
            OpenAiCategory::IllicitViolent => &self.illicit_violent,
            OpenAiCategory::SelfHarm => &self.self_harm,
            OpenAiCategory::SelfHarmIntent => &self.self_harm_intent,
            OpenAiCategory::SelfHarmInstructions => &self.self_harm_instructions,
            OpenAiCategory::Violence => &self.violence,
            OpenAiCategory::ViolenceGraphic => &self.violence_graphic,
        }
    }

    fn field_mut(&mut self, category: OpenAiCategory) -> &mut CategoryTrigger {
        match category {
            OpenAiCategory::Sexual => &mut self.sexual,
            OpenAiCategory::SexualMinors => &mut self.sexual_minors,
            OpenAiCategory::Harassment => &mut self.harassment,
            OpenAiCategory::HarassmentThreatening => &mut self.harassment_threatening,
            OpenAiCategory::Hate => &mut self.hate,
            OpenAiCategory::HateThreatening => &mut self.hate_threatening,
            OpenAiCategory::Illicit => &mut self.illicit,
            OpenAiCategory::IllicitViolent => &mut self.illicit_violent,
            OpenAiCategory::SelfHarm => &mut self.self_harm,
            OpenAiCategory::SelfHarmIntent => &mut self.self_harm_intent,
            OpenAiCategory::SelfHarmInstructions => &mut self.self_harm_instructions,
            OpenAiCategory::Violence => &mut self.violence,
            OpenAiCategory::ViolenceGraphic => &mut self.violence_graphic,
        }
    }
}

/// What makes the bot check a rule (US-D1, US-D6): the rule's `trigger` in the
/// rules JSON and the database.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Trigger {
    /// A member sends a message, or edits one (US-D1). Checked on the
    /// `GroupMessage`; [`message_posted`].
    #[default]
    MessagePosted,
    /// Someone joins the group as a member or an observer (US-D6). Checked on
    /// the `MemberJoin`; [`member_joined`].
    MemberJoined,
}

impl Trigger {
    /// The name used in the group's JSON and in the database.
    pub fn name(self) -> &'static str {
        match self {
            Self::MessagePosted => "message_posted",
            Self::MemberJoined => "member_joined",
        }
    }

    /// The trigger whose [`Self::name`] is `name`, if any.
    pub fn from_name(name: &str) -> Option<Self> {
        [Self::MessagePosted, Self::MemberJoined]
            .into_iter()
            .find(|trigger| trigger.name() == name)
    }
}

/// A rule as an owner writes it, in the rules JSON: `{"name": ..., "trigger":
/// ..., "enabled": ..., "notify": ..., "condition": {...}, "actions": [...]}`.
/// A missing `trigger` is a message rule, a missing `enabled` or `notify` a
/// switch that is on, and a missing `name` or `condition` is none.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RuleDraft {
    pub name: Option<String>,
    /// Written only when it is not the default, so a message rule reads as it
    /// always has.
    pub trigger: Trigger,
    /// Written only when the rule's actions are off.
    pub enabled: bool,
    /// Written only when the rule's notifications are off.
    pub notify: bool,
    pub actions: Vec<ModerationAction>,
    pub condition: Option<ModerationCondition>,
}

/// A condition, or a combination of conditions, as the owner wrote it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ModerationCondition {
    All {
        conditions: Vec<ModerationCondition>,
    },
    Any {
        conditions: Vec<ModerationCondition>,
    },
    Not {
        condition: Box<ModerationCondition>,
    },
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

/// The message contains any of `keywords`, seen through obfuscation.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ContainsWords {
    pub keywords: Vec<String>,
}

/// The whole message equals one of `messages`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MatchesExactMessage {
    pub messages: Vec<String>,
    pub case_sensitive: bool,
}

/// The message matches any of `patterns`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MatchesRegex {
    pub patterns: Vec<String>,
}

/// Some sequence of at least `min_length` characters appears at least
/// `min_repeats` times in a row.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ContainsRepeatedSequence {
    pub min_repeats: u32,
    pub min_length: u32,
}

/// The message links to a domain covered by `domains`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ContainsLinksInList {
    pub domains: Vec<String>,
}

/// The message links to a domain not covered by `domains`. An empty list
/// makes every link match.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ContainsLinksOutsideList {
    pub domains: Vec<String>,
}

/// The message links to a domain covered neither by the built-in top-100
/// list nor by `domains`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ContainsLinksOutsideTop100 {
    pub domains: Vec<String>,
}

/// The message consists only of whitespace, line breaks and invisible
/// characters, or has no characters at all — and carries nothing else. A
/// message with an attachment is never blank, however empty its caption
/// is: a picture is not an empty message, it is a picture.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct IsBlank {}

/// The message contains at least one invisible character.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ContainsInvisibleCharacters {}

/// The message carries a picture. Its caption, if any, is the message text,
/// so the text conditions describe the caption.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ContainsImage {}

/// The message carries a video.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ContainsVideo {}

/// The message carries a voice message.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ContainsVoiceMessage {}

/// The message carries a file that is not a picture, video or voice
/// message — those have conditions of their own.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ContainsFile {}

/// The message is longer than `max_characters` characters.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ExceedsMaxCharacters {
    pub max_characters: u32,
}

/// The message has more than `max_words` words.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ExceedsMaxWords {
    pub max_words: u32,
}

/// The message takes more than `max_lines` lines, with every line longer
/// than `chars_per_line` characters counted as several (0: no wrapping).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ExceedsMaxLines {
    pub max_lines: u32,
    pub chars_per_line: u32,
}

/// The author sent at least `message_count` messages in the last
/// `time_window_minutes`, this one included. 0 in either disables it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AuthorHitsMessageRateLimit {
    pub message_count: u32,
    pub time_window_minutes: u32,
}

/// The author wrote at least `character_count` characters in the last
/// `time_window_minutes`, this message's own characters included. 0 in
/// either disables it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AuthorHitsCharacterRateLimit {
    pub character_count: u32,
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
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AuthorHitsLineRateLimit {
    pub line_count: u32,
    pub time_window_minutes: u32,
    pub chars_per_line: u32,
}

/// At least `message_count` of the author's messages were moderated in the
/// last `time_window_minutes`, this one included if another rule moderates
/// it. 0 in either disables it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AuthorHitsModerationRateLimit {
    pub message_count: u32,
    pub time_window_minutes: u32,
}

/// The group received at least `message_count` messages in the last
/// `time_window_minutes`, from all its members, this one included.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GroupHitsMessageRateLimit {
    pub message_count: u32,
    pub time_window_minutes: u32,
}

/// The group's members wrote at least `character_count` characters in the
/// last `time_window_minutes`, all together, this message's own characters
/// included.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GroupHitsCharacterRateLimit {
    pub character_count: u32,
    pub time_window_minutes: u32,
}

/// The group's messages took at least `line_count` lines on screen in the
/// last `time_window_minutes`, from all its members, this message's own
/// lines included, with every line longer than `chars_per_line` characters
/// counted as several (0: no wrapping). Counted like
/// `AuthorHitsLineRateLimit`, on a counter of its own.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GroupHitsLineRateLimit {
    pub line_count: u32,
    pub time_window_minutes: u32,
    pub chars_per_line: u32,
}

/// The author joined the group less than `time_window_minutes` ago. Never
/// matches members who were already in the group when the bot joined,
/// since their join time is unknown.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AuthorJoinedRecently {
    pub time_window_minutes: u32,
}

/// The member's name contains any of `keywords` as a whole word or phrase,
/// seen through obfuscation (US-E31b).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MemberNameContainsWords {
    pub keywords: Vec<String>,
}

/// The member's name links to a domain not covered by `domains`. An empty
/// list makes every link match (US-E32c).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MemberNameContainsLinksOutsideList {
    pub domains: Vec<String>,
}

/// OpenAI's moderation model, asked with the owner's own `api_key`, trips
/// at least one of the owner's per-category `triggers`. Sends the message
/// text to OpenAI; a message with no text is never sent and never matches.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FlaggedByOmniModeration {
    pub api_key: String,
    pub triggers: OpenAiCategoryTriggers,
    pub retry: ApiRetry,
}

/// A `model` on OpenRouter, asked with the owner's own OpenRouter
/// `api_key` and given the owner's `instruction`, answers that the message
/// is what the instruction describes. Sends the message text to OpenRouter
/// and the provider it routes to, together with up to `context_messages`
/// of the group's messages that came before it, for the model to read but
/// not judge; a message with no text is never sent and never matches.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FlaggedByOpenRouterInstruction {
    pub api_key: String,
    pub model: String,
    pub instruction: String,
    pub context_messages: u32,
    pub retry: ApiRetry,
}

/// An action, as the owner wrote it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ModerationAction {
    SendMemberMessage(SendMemberMessage),
    ModerateMessage(ModerateMessage),
    SetAuthorObserver(SetAuthorObserver),
    KickAuthor(KickAuthor),
}

impl ModerationAction {
    /// The action's `type` in `moderation_actions`.
    pub fn type_name(&self) -> &'static str {
        match self {
            Self::SendMemberMessage(_) => "SendMemberMessage",
            Self::ModerateMessage(_) => "ModerateMessage",
            Self::SetAuthorObserver(_) => "SetAuthorObserver",
            Self::KickAuthor(_) => "KickAuthor",
        }
    }
}

/// Sends the author `text`, exactly as the owner wrote it, in SimpleX Markdown
/// (US-F5). An empty text, or one longer than [`MAX_MEMBER_MESSAGE_CHARS`], is
/// refused when the owner saves the rule (US-C2). A message to the member
/// covers another one, so the member gets the first matched rule's alone
/// (US-F4). When it cannot reach the member, the rule's other actions are
/// carried out all the same, and the owner's notification names it as sent
/// (US-F6, US-D2).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SendMemberMessage {
    pub text: String,
}

/// Deletes the message that matched, and nothing else.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ModerateMessage {}

/// Makes the author an observer, who can read the group but not write to it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SetAuthorObserver {
    /// How long the author stays an observer before the bot restores them to
    /// member. `0` restricts them indefinitely, with no restore scheduled.
    pub duration_minutes: u32,
}

/// Removes the author from the group, optionally with everything they wrote.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct KickAuthor {
    /// Whether to delete every message the author has sent in the group, as
    /// opposed to leaving their history in place.
    pub delete_all_messages: bool,
}
