//! `storage`'s types as `moderator`'s: every field and variant moved to
//! the same-named one, so a field the two copies do not share fails to build.

use moderator::ports as moderator_;
use storage::ports as storage_;

fn api_retry_to_moderator(
    storage_::ApiRetry {
        max_attempts,
        retry_delay_seconds,
    }: storage_::ApiRetry,
) -> moderator_::ApiRetry {
    moderator_::ApiRetry {
        max_attempts,
        retry_delay_seconds,
    }
}

fn author_hits_character_rate_limit_to_moderator(
    storage_::AuthorHitsCharacterRateLimit {
        character_count,
        time_window_minutes,
    }: storage_::AuthorHitsCharacterRateLimit,
) -> moderator_::AuthorHitsCharacterRateLimit {
    moderator_::AuthorHitsCharacterRateLimit {
        character_count,
        time_window_minutes,
    }
}

fn author_hits_line_rate_limit_to_moderator(
    storage_::AuthorHitsLineRateLimit {
        line_count,
        time_window_minutes,
        chars_per_line,
    }: storage_::AuthorHitsLineRateLimit,
) -> moderator_::AuthorHitsLineRateLimit {
    moderator_::AuthorHitsLineRateLimit {
        line_count,
        time_window_minutes,
        chars_per_line,
    }
}

fn author_hits_message_rate_limit_to_moderator(
    storage_::AuthorHitsMessageRateLimit {
        message_count,
        time_window_minutes,
    }: storage_::AuthorHitsMessageRateLimit,
) -> moderator_::AuthorHitsMessageRateLimit {
    moderator_::AuthorHitsMessageRateLimit {
        message_count,
        time_window_minutes,
    }
}

fn author_hits_moderation_rate_limit_to_moderator(
    storage_::AuthorHitsModerationRateLimit {
        message_count,
        time_window_minutes,
    }: storage_::AuthorHitsModerationRateLimit,
) -> moderator_::AuthorHitsModerationRateLimit {
    moderator_::AuthorHitsModerationRateLimit {
        message_count,
        time_window_minutes,
    }
}

fn author_joined_recently_to_moderator(
    storage_::AuthorJoinedRecently {
        time_window_minutes,
    }: storage_::AuthorJoinedRecently,
) -> moderator_::AuthorJoinedRecently {
    moderator_::AuthorJoinedRecently {
        time_window_minutes,
    }
}

fn boxed_moderation_condition_to_moderator(
    value: Box<storage_::ModerationCondition>,
) -> Box<moderator_::ModerationCondition> {
    Box::new(moderation_condition_to_moderator(*value))
}

fn category_trigger_to_moderator(value: storage_::CategoryTrigger) -> moderator_::CategoryTrigger {
    match value {
        storage_::CategoryTrigger::Off => moderator_::CategoryTrigger::Off,
        storage_::CategoryTrigger::OpenAiDecides => moderator_::CategoryTrigger::OpenAiDecides,
        storage_::CategoryTrigger::MinScorePercent(value) => {
            moderator_::CategoryTrigger::MinScorePercent(value)
        }
    }
}

fn contains_file_to_moderator(
    storage_::ContainsFile {}: storage_::ContainsFile,
) -> moderator_::ContainsFile {
    moderator_::ContainsFile {}
}

fn contains_image_to_moderator(
    storage_::ContainsImage {}: storage_::ContainsImage,
) -> moderator_::ContainsImage {
    moderator_::ContainsImage {}
}

fn contains_invisible_characters_to_moderator(
    storage_::ContainsInvisibleCharacters {}: storage_::ContainsInvisibleCharacters,
) -> moderator_::ContainsInvisibleCharacters {
    moderator_::ContainsInvisibleCharacters {}
}

fn contains_links_in_list_to_moderator(
    storage_::ContainsLinksInList { domains }: storage_::ContainsLinksInList,
) -> moderator_::ContainsLinksInList {
    moderator_::ContainsLinksInList { domains }
}

fn contains_links_outside_list_to_moderator(
    storage_::ContainsLinksOutsideList { domains }: storage_::ContainsLinksOutsideList,
) -> moderator_::ContainsLinksOutsideList {
    moderator_::ContainsLinksOutsideList { domains }
}

fn contains_links_outside_top100_to_moderator(
    storage_::ContainsLinksOutsideTop100 { domains }: storage_::ContainsLinksOutsideTop100,
) -> moderator_::ContainsLinksOutsideTop100 {
    moderator_::ContainsLinksOutsideTop100 { domains }
}

fn contains_repeated_sequence_to_moderator(
    storage_::ContainsRepeatedSequence {
        min_repeats,
        min_length,
    }: storage_::ContainsRepeatedSequence,
) -> moderator_::ContainsRepeatedSequence {
    moderator_::ContainsRepeatedSequence {
        min_repeats,
        min_length,
    }
}

fn contains_video_to_moderator(
    storage_::ContainsVideo {}: storage_::ContainsVideo,
) -> moderator_::ContainsVideo {
    moderator_::ContainsVideo {}
}

fn contains_voice_message_to_moderator(
    storage_::ContainsVoiceMessage {}: storage_::ContainsVoiceMessage,
) -> moderator_::ContainsVoiceMessage {
    moderator_::ContainsVoiceMessage {}
}

fn contains_words_to_moderator(
    storage_::ContainsWords { keywords }: storage_::ContainsWords,
) -> moderator_::ContainsWords {
    moderator_::ContainsWords { keywords }
}

fn exceeds_max_characters_to_moderator(
    storage_::ExceedsMaxCharacters { max_characters }: storage_::ExceedsMaxCharacters,
) -> moderator_::ExceedsMaxCharacters {
    moderator_::ExceedsMaxCharacters { max_characters }
}

fn exceeds_max_lines_to_moderator(
    storage_::ExceedsMaxLines {
        max_lines,
        chars_per_line,
    }: storage_::ExceedsMaxLines,
) -> moderator_::ExceedsMaxLines {
    moderator_::ExceedsMaxLines {
        max_lines,
        chars_per_line,
    }
}

fn exceeds_max_words_to_moderator(
    storage_::ExceedsMaxWords { max_words }: storage_::ExceedsMaxWords,
) -> moderator_::ExceedsMaxWords {
    moderator_::ExceedsMaxWords { max_words }
}

fn flagged_by_omni_moderation_to_moderator(
    storage_::FlaggedByOmniModeration {
        api_key,
        triggers,
        retry,
    }: storage_::FlaggedByOmniModeration,
) -> moderator_::FlaggedByOmniModeration {
    moderator_::FlaggedByOmniModeration {
        api_key,
        triggers: open_ai_category_triggers_to_moderator(triggers),
        retry: api_retry_to_moderator(retry),
    }
}

fn flagged_by_open_router_instruction_to_moderator(
    storage_::FlaggedByOpenRouterInstruction {
        api_key,
        model,
        instruction,
        context_messages,
        retry,
    }: storage_::FlaggedByOpenRouterInstruction,
) -> moderator_::FlaggedByOpenRouterInstruction {
    moderator_::FlaggedByOpenRouterInstruction {
        api_key,
        model,
        instruction,
        context_messages,
        retry: api_retry_to_moderator(retry),
    }
}

fn group_hits_character_rate_limit_to_moderator(
    storage_::GroupHitsCharacterRateLimit {
        character_count,
        time_window_minutes,
    }: storage_::GroupHitsCharacterRateLimit,
) -> moderator_::GroupHitsCharacterRateLimit {
    moderator_::GroupHitsCharacterRateLimit {
        character_count,
        time_window_minutes,
    }
}

fn group_hits_line_rate_limit_to_moderator(
    storage_::GroupHitsLineRateLimit {
        line_count,
        time_window_minutes,
        chars_per_line,
    }: storage_::GroupHitsLineRateLimit,
) -> moderator_::GroupHitsLineRateLimit {
    moderator_::GroupHitsLineRateLimit {
        line_count,
        time_window_minutes,
        chars_per_line,
    }
}

fn group_hits_message_rate_limit_to_moderator(
    storage_::GroupHitsMessageRateLimit {
        message_count,
        time_window_minutes,
    }: storage_::GroupHitsMessageRateLimit,
) -> moderator_::GroupHitsMessageRateLimit {
    moderator_::GroupHitsMessageRateLimit {
        message_count,
        time_window_minutes,
    }
}

pub fn group_list_to_moderator(values: Vec<storage_::Group>) -> Vec<moderator_::Group> {
    values.into_iter().map(group_to_moderator).collect()
}

fn group_to_moderator(
    storage_::Group { id, owner_id, name }: storage_::Group,
) -> moderator_::Group {
    moderator_::Group { id, owner_id, name }
}

fn is_blank_to_moderator(storage_::IsBlank {}: storage_::IsBlank) -> moderator_::IsBlank {
    moderator_::IsBlank {}
}

fn kick_author_to_moderator(
    storage_::KickAuthor {
        delete_all_messages,
    }: storage_::KickAuthor,
) -> moderator_::KickAuthor {
    moderator_::KickAuthor {
        delete_all_messages,
    }
}

fn matches_exact_message_to_moderator(
    storage_::MatchesExactMessage {
        messages,
        case_sensitive,
    }: storage_::MatchesExactMessage,
) -> moderator_::MatchesExactMessage {
    moderator_::MatchesExactMessage {
        messages,
        case_sensitive,
    }
}

fn matches_regex_to_moderator(
    storage_::MatchesRegex { patterns }: storage_::MatchesRegex,
) -> moderator_::MatchesRegex {
    moderator_::MatchesRegex { patterns }
}

fn member_name_contains_links_outside_list_to_moderator(
    storage_::MemberNameContainsLinksOutsideList { domains }: storage_::MemberNameContainsLinksOutsideList,
) -> moderator_::MemberNameContainsLinksOutsideList {
    moderator_::MemberNameContainsLinksOutsideList { domains }
}

fn member_name_contains_words_to_moderator(
    storage_::MemberNameContainsWords { keywords }: storage_::MemberNameContainsWords,
) -> moderator_::MemberNameContainsWords {
    moderator_::MemberNameContainsWords { keywords }
}

fn moderate_message_to_moderator(
    storage_::ModerateMessage {}: storage_::ModerateMessage,
) -> moderator_::ModerateMessage {
    moderator_::ModerateMessage {}
}

fn moderation_action_list_to_moderator(
    values: Vec<storage_::ModerationAction>,
) -> Vec<moderator_::ModerationAction> {
    values
        .into_iter()
        .map(moderation_action_to_moderator)
        .collect()
}

fn moderation_action_to_moderator(
    value: storage_::ModerationAction,
) -> moderator_::ModerationAction {
    match value {
        storage_::ModerationAction::SendMemberMessage(value) => {
            moderator_::ModerationAction::SendMemberMessage(send_member_message_to_moderator(value))
        }
        storage_::ModerationAction::ModerateMessage(value) => {
            moderator_::ModerationAction::ModerateMessage(moderate_message_to_moderator(value))
        }
        storage_::ModerationAction::SetAuthorObserver(value) => {
            moderator_::ModerationAction::SetAuthorObserver(set_author_observer_to_moderator(value))
        }
        storage_::ModerationAction::KickAuthor(value) => {
            moderator_::ModerationAction::KickAuthor(kick_author_to_moderator(value))
        }
    }
}

fn moderation_condition_list_to_moderator(
    values: Vec<storage_::ModerationCondition>,
) -> Vec<moderator_::ModerationCondition> {
    values
        .into_iter()
        .map(moderation_condition_to_moderator)
        .collect()
}

fn moderation_condition_to_moderator(
    value: storage_::ModerationCondition,
) -> moderator_::ModerationCondition {
    match value {
        storage_::ModerationCondition::All { conditions } => moderator_::ModerationCondition::All {
            conditions: moderation_condition_list_to_moderator(conditions),
        },
        storage_::ModerationCondition::Any { conditions } => moderator_::ModerationCondition::Any {
            conditions: moderation_condition_list_to_moderator(conditions),
        },
        storage_::ModerationCondition::Not { condition } => moderator_::ModerationCondition::Not {
            condition: boxed_moderation_condition_to_moderator(condition),
        },
        storage_::ModerationCondition::ContainsWords(value) => {
            moderator_::ModerationCondition::ContainsWords(contains_words_to_moderator(value))
        }
        storage_::ModerationCondition::MatchesExactMessage(value) => {
            moderator_::ModerationCondition::MatchesExactMessage(
                matches_exact_message_to_moderator(value),
            )
        }
        storage_::ModerationCondition::MatchesRegex(value) => {
            moderator_::ModerationCondition::MatchesRegex(matches_regex_to_moderator(value))
        }
        storage_::ModerationCondition::ContainsRepeatedSequence(value) => {
            moderator_::ModerationCondition::ContainsRepeatedSequence(
                contains_repeated_sequence_to_moderator(value),
            )
        }
        storage_::ModerationCondition::ContainsLinksInList(value) => {
            moderator_::ModerationCondition::ContainsLinksInList(
                contains_links_in_list_to_moderator(value),
            )
        }
        storage_::ModerationCondition::ContainsLinksOutsideList(value) => {
            moderator_::ModerationCondition::ContainsLinksOutsideList(
                contains_links_outside_list_to_moderator(value),
            )
        }
        storage_::ModerationCondition::ContainsLinksOutsideTop100(value) => {
            moderator_::ModerationCondition::ContainsLinksOutsideTop100(
                contains_links_outside_top100_to_moderator(value),
            )
        }
        storage_::ModerationCondition::IsBlank(value) => {
            moderator_::ModerationCondition::IsBlank(is_blank_to_moderator(value))
        }
        storage_::ModerationCondition::ContainsInvisibleCharacters(value) => {
            moderator_::ModerationCondition::ContainsInvisibleCharacters(
                contains_invisible_characters_to_moderator(value),
            )
        }
        storage_::ModerationCondition::ContainsImage(value) => {
            moderator_::ModerationCondition::ContainsImage(contains_image_to_moderator(value))
        }
        storage_::ModerationCondition::ContainsVideo(value) => {
            moderator_::ModerationCondition::ContainsVideo(contains_video_to_moderator(value))
        }
        storage_::ModerationCondition::ContainsVoiceMessage(value) => {
            moderator_::ModerationCondition::ContainsVoiceMessage(
                contains_voice_message_to_moderator(value),
            )
        }
        storage_::ModerationCondition::ContainsFile(value) => {
            moderator_::ModerationCondition::ContainsFile(contains_file_to_moderator(value))
        }
        storage_::ModerationCondition::ExceedsMaxCharacters(value) => {
            moderator_::ModerationCondition::ExceedsMaxCharacters(
                exceeds_max_characters_to_moderator(value),
            )
        }
        storage_::ModerationCondition::ExceedsMaxWords(value) => {
            moderator_::ModerationCondition::ExceedsMaxWords(exceeds_max_words_to_moderator(value))
        }
        storage_::ModerationCondition::ExceedsMaxLines(value) => {
            moderator_::ModerationCondition::ExceedsMaxLines(exceeds_max_lines_to_moderator(value))
        }
        storage_::ModerationCondition::AuthorHitsMessageRateLimit(value) => {
            moderator_::ModerationCondition::AuthorHitsMessageRateLimit(
                author_hits_message_rate_limit_to_moderator(value),
            )
        }
        storage_::ModerationCondition::AuthorHitsCharacterRateLimit(value) => {
            moderator_::ModerationCondition::AuthorHitsCharacterRateLimit(
                author_hits_character_rate_limit_to_moderator(value),
            )
        }
        storage_::ModerationCondition::AuthorHitsLineRateLimit(value) => {
            moderator_::ModerationCondition::AuthorHitsLineRateLimit(
                author_hits_line_rate_limit_to_moderator(value),
            )
        }
        storage_::ModerationCondition::AuthorHitsModerationRateLimit(value) => {
            moderator_::ModerationCondition::AuthorHitsModerationRateLimit(
                author_hits_moderation_rate_limit_to_moderator(value),
            )
        }
        storage_::ModerationCondition::GroupHitsMessageRateLimit(value) => {
            moderator_::ModerationCondition::GroupHitsMessageRateLimit(
                group_hits_message_rate_limit_to_moderator(value),
            )
        }
        storage_::ModerationCondition::GroupHitsCharacterRateLimit(value) => {
            moderator_::ModerationCondition::GroupHitsCharacterRateLimit(
                group_hits_character_rate_limit_to_moderator(value),
            )
        }
        storage_::ModerationCondition::GroupHitsLineRateLimit(value) => {
            moderator_::ModerationCondition::GroupHitsLineRateLimit(
                group_hits_line_rate_limit_to_moderator(value),
            )
        }
        storage_::ModerationCondition::AuthorJoinedRecently(value) => {
            moderator_::ModerationCondition::AuthorJoinedRecently(
                author_joined_recently_to_moderator(value),
            )
        }
        storage_::ModerationCondition::MemberNameContainsWords(value) => {
            moderator_::ModerationCondition::MemberNameContainsWords(
                member_name_contains_words_to_moderator(value),
            )
        }
        storage_::ModerationCondition::MemberNameContainsLinksOutsideList(value) => {
            moderator_::ModerationCondition::MemberNameContainsLinksOutsideList(
                member_name_contains_links_outside_list_to_moderator(value),
            )
        }
        storage_::ModerationCondition::FlaggedByOmniModeration(value) => {
            moderator_::ModerationCondition::FlaggedByOmniModeration(
                flagged_by_omni_moderation_to_moderator(value),
            )
        }
        storage_::ModerationCondition::FlaggedByOpenRouterInstruction(value) => {
            moderator_::ModerationCondition::FlaggedByOpenRouterInstruction(
                flagged_by_open_router_instruction_to_moderator(value),
            )
        }
    }
}

fn open_ai_category_triggers_to_moderator(
    storage_::OpenAiCategoryTriggers {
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
    }: storage_::OpenAiCategoryTriggers,
) -> moderator_::OpenAiCategoryTriggers {
    moderator_::OpenAiCategoryTriggers {
        sexual: category_trigger_to_moderator(sexual),
        sexual_minors: category_trigger_to_moderator(sexual_minors),
        harassment: category_trigger_to_moderator(harassment),
        harassment_threatening: category_trigger_to_moderator(harassment_threatening),
        hate: category_trigger_to_moderator(hate),
        hate_threatening: category_trigger_to_moderator(hate_threatening),
        illicit: category_trigger_to_moderator(illicit),
        illicit_violent: category_trigger_to_moderator(illicit_violent),
        self_harm: category_trigger_to_moderator(self_harm),
        self_harm_intent: category_trigger_to_moderator(self_harm_intent),
        self_harm_instructions: category_trigger_to_moderator(self_harm_instructions),
        violence: category_trigger_to_moderator(violence),
        violence_graphic: category_trigger_to_moderator(violence_graphic),
    }
}

pub fn optional_group_to_moderator(value: Option<storage_::Group>) -> Option<moderator_::Group> {
    value.map(group_to_moderator)
}

fn optional_moderation_condition_to_moderator(
    value: Option<storage_::ModerationCondition>,
) -> Option<moderator_::ModerationCondition> {
    value.map(moderation_condition_to_moderator)
}

pub fn rule_draft_list_to_moderator(
    values: Vec<storage_::RuleDraft>,
) -> Vec<moderator_::RuleDraft> {
    values.into_iter().map(rule_draft_to_moderator).collect()
}

fn rule_draft_to_moderator(
    storage_::RuleDraft {
        name,
        trigger,
        enabled,
        notify,
        actions,
        condition,
    }: storage_::RuleDraft,
) -> moderator_::RuleDraft {
    moderator_::RuleDraft {
        name,
        trigger: trigger_to_moderator(trigger),
        enabled,
        notify,
        actions: moderation_action_list_to_moderator(actions),
        condition: optional_moderation_condition_to_moderator(condition),
    }
}

pub fn scheduled_member_restore_list_to_moderator(
    values: Vec<storage_::ScheduledMemberRestore>,
) -> Vec<moderator_::ScheduledMemberRestore> {
    values
        .into_iter()
        .map(scheduled_member_restore_to_moderator)
        .collect()
}

fn scheduled_member_restore_to_moderator(
    storage_::ScheduledMemberRestore {
        id,
        messenger_group_id,
        member_id,
        execute_at,
    }: storage_::ScheduledMemberRestore,
) -> moderator_::ScheduledMemberRestore {
    moderator_::ScheduledMemberRestore {
        id,
        messenger_group_id,
        member_id,
        execute_at,
    }
}

fn send_member_message_to_moderator(
    storage_::SendMemberMessage { text }: storage_::SendMemberMessage,
) -> moderator_::SendMemberMessage {
    moderator_::SendMemberMessage { text }
}

fn set_author_observer_to_moderator(
    storage_::SetAuthorObserver { duration_minutes }: storage_::SetAuthorObserver,
) -> moderator_::SetAuthorObserver {
    moderator_::SetAuthorObserver { duration_minutes }
}

fn trigger_to_moderator(value: storage_::Trigger) -> moderator_::Trigger {
    match value {
        storage_::Trigger::MessagePosted => moderator_::Trigger::MessagePosted,
        storage_::Trigger::MemberJoined => moderator_::Trigger::MemberJoined,
    }
}
