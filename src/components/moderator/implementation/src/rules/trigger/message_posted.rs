//! `Trigger::MessagePosted`: a member's message, new or edited, checked as it
//! is (US-D1). Its rules read the message itself, and the member who wrote it.

use crate::model::GroupMessage;
use crate::rules::moderation_action::trigger_actions;
use crate::rules::moderation_condition::trigger_conditions;
use crate::rules::trigger::Trigger;
use crate::rules::moderation_action::ModerationActionRules;
use crate::rules::moderation_condition::ModerationConditionChecks;
use crate::rules::moderation_condition::tree::ModerationConditionRules;

trigger_conditions! {
    MessageCondition on GroupMessage, Trigger::MessagePosted;
    ContainsWords,
    MatchesExactMessage,
    MatchesRegex,
    ContainsRepeatedSequence,
    ContainsLinksInList,
    ContainsLinksOutsideList,
    ContainsLinksOutsideTop100,
    IsBlank,
    ContainsInvisibleCharacters,
    ContainsImage,
    ContainsVideo,
    ContainsVoiceMessage,
    ContainsFile,
    ExceedsMaxCharacters,
    ExceedsMaxWords,
    ExceedsMaxLines,
    AuthorHitsMessageRateLimit,
    AuthorHitsCharacterRateLimit,
    AuthorHitsLineRateLimit,
    AuthorHitsModerationRateLimit,
    GroupHitsMessageRateLimit,
    GroupHitsCharacterRateLimit,
    GroupHitsLineRateLimit,
    AuthorJoinedRecently,
    MemberNameContainsWords,
    MemberNameContainsLinksOutsideList,
    FlaggedByOmniModeration,
    FlaggedByOpenRouterInstruction,
}

trigger_actions! {
    MessageAction on GroupMessage, Trigger::MessagePosted;
    SendMemberMessage,
    ModerateMessage,
    SetAuthorObserver,
    KickAuthor,
}
