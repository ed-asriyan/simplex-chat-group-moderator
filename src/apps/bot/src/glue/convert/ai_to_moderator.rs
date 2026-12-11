//! `ai`'s types as `moderator`'s: every field and variant moved to
//! the same-named one, so a field the two copies do not share fails to build.

use ai::ports as ai_;
use moderator::ports as moderator_;
use std::collections::{BTreeMap, BTreeSet};

fn f64_by_open_ai_category_to_moderator(
    values: BTreeMap<ai_::OpenAiCategory, f64>,
) -> BTreeMap<moderator_::OpenAiCategory, f64> {
    values
        .into_iter()
        .map(open_ai_category_and_f64_to_moderator)
        .collect()
}

pub fn key_check_to_moderator(value: ai_::KeyCheck) -> moderator_::KeyCheck {
    match value {
        ai_::KeyCheck::Valid => moderator_::KeyCheck::Valid,
        ai_::KeyCheck::Rejected => moderator_::KeyCheck::Rejected,
        ai_::KeyCheck::Forbidden => moderator_::KeyCheck::Forbidden,
        ai_::KeyCheck::QuotaExceeded => moderator_::KeyCheck::QuotaExceeded,
        ai_::KeyCheck::ModelUnavailable => moderator_::KeyCheck::ModelUnavailable,
        ai_::KeyCheck::Unreachable => moderator_::KeyCheck::Unreachable,
    }
}

fn open_ai_category_and_f64_to_moderator(
    (key, value): (ai_::OpenAiCategory, f64),
) -> (moderator_::OpenAiCategory, f64) {
    (open_ai_category_to_moderator(key), value)
}

fn open_ai_category_set_to_moderator(
    values: BTreeSet<ai_::OpenAiCategory>,
) -> BTreeSet<moderator_::OpenAiCategory> {
    values
        .into_iter()
        .map(open_ai_category_to_moderator)
        .collect()
}

fn open_ai_category_to_moderator(value: ai_::OpenAiCategory) -> moderator_::OpenAiCategory {
    match value {
        ai_::OpenAiCategory::Sexual => moderator_::OpenAiCategory::Sexual,
        ai_::OpenAiCategory::SexualMinors => moderator_::OpenAiCategory::SexualMinors,
        ai_::OpenAiCategory::Harassment => moderator_::OpenAiCategory::Harassment,
        ai_::OpenAiCategory::HarassmentThreatening => {
            moderator_::OpenAiCategory::HarassmentThreatening
        }
        ai_::OpenAiCategory::Hate => moderator_::OpenAiCategory::Hate,
        ai_::OpenAiCategory::HateThreatening => moderator_::OpenAiCategory::HateThreatening,
        ai_::OpenAiCategory::Illicit => moderator_::OpenAiCategory::Illicit,
        ai_::OpenAiCategory::IllicitViolent => moderator_::OpenAiCategory::IllicitViolent,
        ai_::OpenAiCategory::SelfHarm => moderator_::OpenAiCategory::SelfHarm,
        ai_::OpenAiCategory::SelfHarmIntent => moderator_::OpenAiCategory::SelfHarmIntent,
        ai_::OpenAiCategory::SelfHarmInstructions => {
            moderator_::OpenAiCategory::SelfHarmInstructions
        }
        ai_::OpenAiCategory::Violence => moderator_::OpenAiCategory::Violence,
        ai_::OpenAiCategory::ViolenceGraphic => moderator_::OpenAiCategory::ViolenceGraphic,
    }
}

pub fn open_ai_moderation_result_to_moderator(
    ai_::OpenAiModerationResult { flagged, scores }: ai_::OpenAiModerationResult,
) -> moderator_::OpenAiModerationResult {
    moderator_::OpenAiModerationResult {
        flagged: open_ai_category_set_to_moderator(flagged),
        scores: f64_by_open_ai_category_to_moderator(scores),
    }
}

pub fn open_router_instruction_verdict_to_moderator(
    ai_::OpenRouterInstructionVerdict { matches, reason }: ai_::OpenRouterInstructionVerdict,
) -> moderator_::OpenRouterInstructionVerdict {
    moderator_::OpenRouterInstructionVerdict { matches, reason }
}
