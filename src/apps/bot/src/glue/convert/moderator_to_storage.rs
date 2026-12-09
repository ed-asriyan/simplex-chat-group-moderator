//! `moderator`'s types as `storage`'s: every field and variant moved to
//! the same-named one, so a field the two copies do not share fails to build.

use moderator::ports as moderator_;
use storage::ports as storage_;

fn api_retry_to_storage(
    moderator_::ApiRetry {
        max_attempts,
        retry_delay_seconds,
    }: moderator_::ApiRetry,
) -> storage_::ApiRetry {
    storage_::ApiRetry {
        max_attempts,
        retry_delay_seconds,
    }
}

fn author_hits_character_rate_limit_to_storage(
    moderator_::AuthorHitsCharacterRateLimit {
        character_count,
        time_window_minutes,
    }: moderator_::AuthorHitsCharacterRateLimit,
) -> storage_::AuthorHitsCharacterRateLimit {
    storage_::AuthorHitsCharacterRateLimit {
        character_count,
        time_window_minutes,
    }
}

fn author_hits_line_rate_limit_to_storage(
    moderator_::AuthorHitsLineRateLimit {
        line_count,
        time_window_minutes,
        chars_per_line,
    }: moderator_::AuthorHitsLineRateLimit,
) -> storage_::AuthorHitsLineRateLimit {
    storage_::AuthorHitsLineRateLimit {
        line_count,
        time_window_minutes,
        chars_per_line,
    }
}

fn author_hits_message_rate_limit_to_storage(
    moderator_::AuthorHitsMessageRateLimit {
        message_count,
        time_window_minutes,
    }: moderator_::AuthorHitsMessageRateLimit,
) -> storage_::AuthorHitsMessageRateLimit {
    storage_::AuthorHitsMessageRateLimit {
        message_count,
        time_window_minutes,
    }
}

fn author_hits_moderation_rate_limit_to_storage(
    moderator_::AuthorHitsModerationRateLimit {
        message_count,
        time_window_minutes,
    }: moderator_::AuthorHitsModerationRateLimit,
) -> storage_::AuthorHitsModerationRateLimit {
    storage_::AuthorHitsModerationRateLimit {
        message_count,
        time_window_minutes,
    }
}

fn author_joined_recently_to_storage(
    moderator_::AuthorJoinedRecently {
        time_window_minutes,
    }: moderator_::AuthorJoinedRecently,
) -> storage_::AuthorJoinedRecently {
    storage_::AuthorJoinedRecently {
        time_window_minutes,
    }
}

fn boxed_moderation_condition_to_storage(
    value: Box<moderator_::ModerationCondition>,
) -> Box<storage_::ModerationCondition> {
    Box::new(moderation_condition_to_storage(*value))
}

fn category_trigger_to_storage(value: moderator_::CategoryTrigger) -> storage_::CategoryTrigger {
    match value {
        moderator_::CategoryTrigger::Off => storage_::CategoryTrigger::Off,
        moderator_::CategoryTrigger::OpenAiDecides => storage_::CategoryTrigger::OpenAiDecides,
        moderator_::CategoryTrigger::MinScorePercent(value) => {
            storage_::CategoryTrigger::MinScorePercent(value)
        }
    }
}

fn contains_file_to_storage(
    moderator_::ContainsFile {}: moderator_::ContainsFile,
) -> storage_::ContainsFile {
    storage_::ContainsFile {}
}

fn contains_image_to_storage(
    moderator_::ContainsImage {}: moderator_::ContainsImage,
) -> storage_::ContainsImage {
    storage_::ContainsImage {}
}

fn contains_invisible_characters_to_storage(
    moderator_::ContainsInvisibleCharacters {}: moderator_::ContainsInvisibleCharacters,
) -> storage_::ContainsInvisibleCharacters {
    storage_::ContainsInvisibleCharacters {}
}

fn contains_links_in_list_to_storage(
    moderator_::ContainsLinksInList { domains }: moderator_::ContainsLinksInList,
) -> storage_::ContainsLinksInList {
    storage_::ContainsLinksInList { domains }
}

fn contains_links_outside_list_to_storage(
    moderator_::ContainsLinksOutsideList { domains }: moderator_::ContainsLinksOutsideList,
) -> storage_::ContainsLinksOutsideList {
    storage_::ContainsLinksOutsideList { domains }
}

fn contains_links_outside_top100_to_storage(
    moderator_::ContainsLinksOutsideTop100 { domains }: moderator_::ContainsLinksOutsideTop100,
) -> storage_::ContainsLinksOutsideTop100 {
    storage_::ContainsLinksOutsideTop100 { domains }
}

fn contains_repeated_sequence_to_storage(
    moderator_::ContainsRepeatedSequence {
        min_repeats,
        min_length,
    }: moderator_::ContainsRepeatedSequence,
) -> storage_::ContainsRepeatedSequence {
    storage_::ContainsRepeatedSequence {
        min_repeats,
        min_length,
    }
}

fn contains_video_to_storage(
    moderator_::ContainsVideo {}: moderator_::ContainsVideo,
) -> storage_::ContainsVideo {
    storage_::ContainsVideo {}
}

fn contains_voice_message_to_storage(
    moderator_::ContainsVoiceMessage {}: moderator_::ContainsVoiceMessage,
) -> storage_::ContainsVoiceMessage {
    storage_::ContainsVoiceMessage {}
}

fn contains_words_to_storage(
    moderator_::ContainsWords { keywords }: moderator_::ContainsWords,
) -> storage_::ContainsWords {
    storage_::ContainsWords { keywords }
}

fn exceeds_max_characters_to_storage(
    moderator_::ExceedsMaxCharacters { max_characters }: moderator_::ExceedsMaxCharacters,
) -> storage_::ExceedsMaxCharacters {
    storage_::ExceedsMaxCharacters { max_characters }
}

fn exceeds_max_lines_to_storage(
    moderator_::ExceedsMaxLines {
        max_lines,
        chars_per_line,
    }: moderator_::ExceedsMaxLines,
) -> storage_::ExceedsMaxLines {
    storage_::ExceedsMaxLines {
        max_lines,
        chars_per_line,
    }
}

fn exceeds_max_words_to_storage(
    moderator_::ExceedsMaxWords { max_words }: moderator_::ExceedsMaxWords,
) -> storage_::ExceedsMaxWords {
    storage_::ExceedsMaxWords { max_words }
}

fn flagged_by_omni_moderation_to_storage(
    moderator_::FlaggedByOmniModeration {
        api_key,
        triggers,
        retry,
    }: moderator_::FlaggedByOmniModeration,
) -> storage_::FlaggedByOmniModeration {
    storage_::FlaggedByOmniModeration {
        api_key,
        triggers: open_ai_category_triggers_to_storage(triggers),
        retry: api_retry_to_storage(retry),
    }
}

fn flagged_by_open_router_instruction_to_storage(
    moderator_::FlaggedByOpenRouterInstruction {
        api_key,
        model,
        instruction,
        context_messages,
        retry,
    }: moderator_::FlaggedByOpenRouterInstruction,
) -> storage_::FlaggedByOpenRouterInstruction {
    storage_::FlaggedByOpenRouterInstruction {
        api_key,
        model,
        instruction,
        context_messages,
        retry: api_retry_to_storage(retry),
    }
}

fn group_hits_character_rate_limit_to_storage(
    moderator_::GroupHitsCharacterRateLimit {
        character_count,
        time_window_minutes,
    }: moderator_::GroupHitsCharacterRateLimit,
) -> storage_::GroupHitsCharacterRateLimit {
    storage_::GroupHitsCharacterRateLimit {
        character_count,
        time_window_minutes,
    }
}

fn group_hits_line_rate_limit_to_storage(
    moderator_::GroupHitsLineRateLimit {
        line_count,
        time_window_minutes,
        chars_per_line,
    }: moderator_::GroupHitsLineRateLimit,
) -> storage_::GroupHitsLineRateLimit {
    storage_::GroupHitsLineRateLimit {
        line_count,
        time_window_minutes,
        chars_per_line,
    }
}

fn group_hits_message_rate_limit_to_storage(
    moderator_::GroupHitsMessageRateLimit {
        message_count,
        time_window_minutes,
    }: moderator_::GroupHitsMessageRateLimit,
) -> storage_::GroupHitsMessageRateLimit {
    storage_::GroupHitsMessageRateLimit {
        message_count,
        time_window_minutes,
    }
}

fn is_blank_to_storage(moderator_::IsBlank {}: moderator_::IsBlank) -> storage_::IsBlank {
    storage_::IsBlank {}
}

fn kick_author_to_storage(
    moderator_::KickAuthor {
        delete_all_messages,
    }: moderator_::KickAuthor,
) -> storage_::KickAuthor {
    storage_::KickAuthor {
        delete_all_messages,
    }
}

fn matches_exact_message_to_storage(
    moderator_::MatchesExactMessage {
        messages,
        case_sensitive,
    }: moderator_::MatchesExactMessage,
) -> storage_::MatchesExactMessage {
    storage_::MatchesExactMessage {
        messages,
        case_sensitive,
    }
}

fn matches_regex_to_storage(
    moderator_::MatchesRegex { patterns }: moderator_::MatchesRegex,
) -> storage_::MatchesRegex {
    storage_::MatchesRegex { patterns }
}

fn member_name_contains_links_outside_list_to_storage(
    moderator_::MemberNameContainsLinksOutsideList { domains }: moderator_::MemberNameContainsLinksOutsideList,
) -> storage_::MemberNameContainsLinksOutsideList {
    storage_::MemberNameContainsLinksOutsideList { domains }
}

fn member_name_contains_words_to_storage(
    moderator_::MemberNameContainsWords { keywords }: moderator_::MemberNameContainsWords,
) -> storage_::MemberNameContainsWords {
    storage_::MemberNameContainsWords { keywords }
}

fn moderate_message_to_storage(
    moderator_::ModerateMessage {}: moderator_::ModerateMessage,
) -> storage_::ModerateMessage {
    storage_::ModerateMessage {}
}

fn moderation_action_list_to_storage(
    values: Vec<moderator_::ModerationAction>,
) -> Vec<storage_::ModerationAction> {
    values
        .into_iter()
        .map(moderation_action_to_storage)
        .collect()
}

fn moderation_action_to_storage(value: moderator_::ModerationAction) -> storage_::ModerationAction {
    match value {
        moderator_::ModerationAction::SendMemberMessage(value) => {
            storage_::ModerationAction::SendMemberMessage(send_member_message_to_storage(value))
        }
        moderator_::ModerationAction::ModerateMessage(value) => {
            storage_::ModerationAction::ModerateMessage(moderate_message_to_storage(value))
        }
        moderator_::ModerationAction::SetAuthorObserver(value) => {
            storage_::ModerationAction::SetAuthorObserver(set_author_observer_to_storage(value))
        }
        moderator_::ModerationAction::KickAuthor(value) => {
            storage_::ModerationAction::KickAuthor(kick_author_to_storage(value))
        }
    }
}

fn moderation_condition_list_to_storage(
    values: Vec<moderator_::ModerationCondition>,
) -> Vec<storage_::ModerationCondition> {
    values
        .into_iter()
        .map(moderation_condition_to_storage)
        .collect()
}

fn moderation_condition_to_storage(
    value: moderator_::ModerationCondition,
) -> storage_::ModerationCondition {
    match value {
        moderator_::ModerationCondition::All { conditions } => storage_::ModerationCondition::All {
            conditions: moderation_condition_list_to_storage(conditions),
        },
        moderator_::ModerationCondition::Any { conditions } => storage_::ModerationCondition::Any {
            conditions: moderation_condition_list_to_storage(conditions),
        },
        moderator_::ModerationCondition::Not { condition } => storage_::ModerationCondition::Not {
            condition: boxed_moderation_condition_to_storage(condition),
        },
        moderator_::ModerationCondition::ContainsWords(value) => {
            storage_::ModerationCondition::ContainsWords(contains_words_to_storage(value))
        }
        moderator_::ModerationCondition::MatchesExactMessage(value) => {
            storage_::ModerationCondition::MatchesExactMessage(matches_exact_message_to_storage(
                value,
            ))
        }
        moderator_::ModerationCondition::MatchesRegex(value) => {
            storage_::ModerationCondition::MatchesRegex(matches_regex_to_storage(value))
        }
        moderator_::ModerationCondition::ContainsRepeatedSequence(value) => {
            storage_::ModerationCondition::ContainsRepeatedSequence(
                contains_repeated_sequence_to_storage(value),
            )
        }
        moderator_::ModerationCondition::ContainsLinksInList(value) => {
            storage_::ModerationCondition::ContainsLinksInList(contains_links_in_list_to_storage(
                value,
            ))
        }
        moderator_::ModerationCondition::ContainsLinksOutsideList(value) => {
            storage_::ModerationCondition::ContainsLinksOutsideList(
                contains_links_outside_list_to_storage(value),
            )
        }
        moderator_::ModerationCondition::ContainsLinksOutsideTop100(value) => {
            storage_::ModerationCondition::ContainsLinksOutsideTop100(
                contains_links_outside_top100_to_storage(value),
            )
        }
        moderator_::ModerationCondition::IsBlank(value) => {
            storage_::ModerationCondition::IsBlank(is_blank_to_storage(value))
        }
        moderator_::ModerationCondition::ContainsInvisibleCharacters(value) => {
            storage_::ModerationCondition::ContainsInvisibleCharacters(
                contains_invisible_characters_to_storage(value),
            )
        }
        moderator_::ModerationCondition::ContainsImage(value) => {
            storage_::ModerationCondition::ContainsImage(contains_image_to_storage(value))
        }
        moderator_::ModerationCondition::ContainsVideo(value) => {
            storage_::ModerationCondition::ContainsVideo(contains_video_to_storage(value))
        }
        moderator_::ModerationCondition::ContainsVoiceMessage(value) => {
            storage_::ModerationCondition::ContainsVoiceMessage(contains_voice_message_to_storage(
                value,
            ))
        }
        moderator_::ModerationCondition::ContainsFile(value) => {
            storage_::ModerationCondition::ContainsFile(contains_file_to_storage(value))
        }
        moderator_::ModerationCondition::ExceedsMaxCharacters(value) => {
            storage_::ModerationCondition::ExceedsMaxCharacters(exceeds_max_characters_to_storage(
                value,
            ))
        }
        moderator_::ModerationCondition::ExceedsMaxWords(value) => {
            storage_::ModerationCondition::ExceedsMaxWords(exceeds_max_words_to_storage(value))
        }
        moderator_::ModerationCondition::ExceedsMaxLines(value) => {
            storage_::ModerationCondition::ExceedsMaxLines(exceeds_max_lines_to_storage(value))
        }
        moderator_::ModerationCondition::AuthorHitsMessageRateLimit(value) => {
            storage_::ModerationCondition::AuthorHitsMessageRateLimit(
                author_hits_message_rate_limit_to_storage(value),
            )
        }
        moderator_::ModerationCondition::AuthorHitsCharacterRateLimit(value) => {
            storage_::ModerationCondition::AuthorHitsCharacterRateLimit(
                author_hits_character_rate_limit_to_storage(value),
            )
        }
        moderator_::ModerationCondition::AuthorHitsLineRateLimit(value) => {
            storage_::ModerationCondition::AuthorHitsLineRateLimit(
                author_hits_line_rate_limit_to_storage(value),
            )
        }
        moderator_::ModerationCondition::AuthorHitsModerationRateLimit(value) => {
            storage_::ModerationCondition::AuthorHitsModerationRateLimit(
                author_hits_moderation_rate_limit_to_storage(value),
            )
        }
        moderator_::ModerationCondition::GroupHitsMessageRateLimit(value) => {
            storage_::ModerationCondition::GroupHitsMessageRateLimit(
                group_hits_message_rate_limit_to_storage(value),
            )
        }
        moderator_::ModerationCondition::GroupHitsCharacterRateLimit(value) => {
            storage_::ModerationCondition::GroupHitsCharacterRateLimit(
                group_hits_character_rate_limit_to_storage(value),
            )
        }
        moderator_::ModerationCondition::GroupHitsLineRateLimit(value) => {
            storage_::ModerationCondition::GroupHitsLineRateLimit(
                group_hits_line_rate_limit_to_storage(value),
            )
        }
        moderator_::ModerationCondition::AuthorJoinedRecently(value) => {
            storage_::ModerationCondition::AuthorJoinedRecently(author_joined_recently_to_storage(
                value,
            ))
        }
        moderator_::ModerationCondition::MemberNameContainsWords(value) => {
            storage_::ModerationCondition::MemberNameContainsWords(
                member_name_contains_words_to_storage(value),
            )
        }
        moderator_::ModerationCondition::MemberNameContainsLinksOutsideList(value) => {
            storage_::ModerationCondition::MemberNameContainsLinksOutsideList(
                member_name_contains_links_outside_list_to_storage(value),
            )
        }
        moderator_::ModerationCondition::FlaggedByOmniModeration(value) => {
            storage_::ModerationCondition::FlaggedByOmniModeration(
                flagged_by_omni_moderation_to_storage(value),
            )
        }
        moderator_::ModerationCondition::FlaggedByOpenRouterInstruction(value) => {
            storage_::ModerationCondition::FlaggedByOpenRouterInstruction(
                flagged_by_open_router_instruction_to_storage(value),
            )
        }
    }
}

fn open_ai_category_triggers_to_storage(
    moderator_::OpenAiCategoryTriggers {
        sexual,
        sexual_minors,
        harassment,
        harassment_threatening,
        hate,
        hate_threatening,
        illicit,
        illicit_violent,
        self_harm,
        self_harm_intent,
        self_harm_instructions,
        violence,
        violence_graphic,
    }: moderator_::OpenAiCategoryTriggers,
) -> storage_::OpenAiCategoryTriggers {
    storage_::OpenAiCategoryTriggers {
        sexual: category_trigger_to_storage(sexual),
        sexual_minors: category_trigger_to_storage(sexual_minors),
        harassment: category_trigger_to_storage(harassment),
        harassment_threatening: category_trigger_to_storage(harassment_threatening),
        hate: category_trigger_to_storage(hate),
        hate_threatening: category_trigger_to_storage(hate_threatening),
        illicit: category_trigger_to_storage(illicit),
        illicit_violent: category_trigger_to_storage(illicit_violent),
        self_harm: category_trigger_to_storage(self_harm),
        self_harm_intent: category_trigger_to_storage(self_harm_intent),
        self_harm_instructions: category_trigger_to_storage(self_harm_instructions),
        violence: category_trigger_to_storage(violence),
        violence_graphic: category_trigger_to_storage(violence_graphic),
    }
}

fn optional_moderation_condition_to_storage(
    value: Option<moderator_::ModerationCondition>,
) -> Option<storage_::ModerationCondition> {
    value.map(moderation_condition_to_storage)
}

pub fn rule_draft_list_to_storage(values: Vec<moderator_::RuleDraft>) -> Vec<storage_::RuleDraft> {
    values.into_iter().map(rule_draft_to_storage).collect()
}

fn rule_draft_to_storage(
    moderator_::RuleDraft {
        name,
        trigger,
        enabled,
        notify,
        actions,
        condition,
    }: moderator_::RuleDraft,
) -> storage_::RuleDraft {
    storage_::RuleDraft {
        name,
        trigger: trigger_to_storage(trigger),
        enabled,
        notify,
        actions: moderation_action_list_to_storage(actions),
        condition: optional_moderation_condition_to_storage(condition),
    }
}

fn send_member_message_to_storage(
    moderator_::SendMemberMessage { text }: moderator_::SendMemberMessage,
) -> storage_::SendMemberMessage {
    storage_::SendMemberMessage { text }
}

fn set_author_observer_to_storage(
    moderator_::SetAuthorObserver { duration_minutes }: moderator_::SetAuthorObserver,
) -> storage_::SetAuthorObserver {
    storage_::SetAuthorObserver { duration_minutes }
}

fn trigger_to_storage(value: moderator_::Trigger) -> storage_::Trigger {
    match value {
        moderator_::Trigger::MessagePosted => storage_::Trigger::MessagePosted,
        moderator_::Trigger::MemberJoined => storage_::Trigger::MemberJoined,
    }
}
