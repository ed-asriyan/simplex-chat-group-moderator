//! The moderator's own types beside the values of its ports (a group's whole
//! configuration), and what it reads from those values: a category's names, a
//! category's trigger, an event's trigger.

pub use crate::ports::{
    ApiRetry, CategoryTrigger, Err, Group, GroupId, GroupMemberRole, GroupMessage,
    InstructionContextMessage, KeyCheck, MemberJoin, MessageAttachment, MessageId, MessengerGroup,
    MessengerGroupId, ModerationReport, OpenAiCategory, OpenAiCategoryTriggers,
    OpenAiModerationResult, OpenRouterInstructionVerdict, RecentGroupMessage, RuleReason,
    ScheduledMemberRestore, TriggerEvent, UserId,
};

pub use crate::rules::{JoinAction, MessageAction, ModerationAction, ModerationRule};
use serde::{Deserialize, Serialize};

#[cfg(test)]
mod tests;

/// Everything an owner configures about a group, saved and loaded as one: its
/// rules, each with its two switches, those turned off included (US-B4, US-C1).
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GroupConfig {
    pub rules: Vec<ModerationRule>,
}

pub(crate) trait ApiRetryRules: Sized {
    /// What every AI condition does (US-E25, US-E26): up to 3 calls, 5 seconds
    /// apart.
    const STANDARD: Self;
}

impl ApiRetryRules for ApiRetry {
    const STANDARD: Self = Self {
        max_attempts: 3,
        retry_delay_seconds: 5,
    };
}

#[cfg(test)]
use crate::ports::Trigger;

#[cfg(test)]
pub(crate) trait TriggerEventRules: Sized {
    /// The trigger whose rules this event is checked against.
    fn trigger(&self) -> Trigger;
}

#[cfg(test)]
impl TriggerEventRules for TriggerEvent {
    fn trigger(&self) -> Trigger {
        match self {
            Self::MessagePosted { .. } => Trigger::MessagePosted,
            Self::MemberJoined => Trigger::MemberJoined,
        }
    }
}

#[cfg_attr(not(test), allow(dead_code))]
pub(crate) trait OpenAiCategoryRules: Sized {
    /// Every category, in the order reasons list them.
    const ALL: [Self; 13];

    /// The name OpenAI's API uses for this category, e.g. `hate/threatening`.
    fn api_name(self) -> &'static str;

    /// The name used in the rules JSON and in the database, e.g.
    /// `hate_threatening`: the API's names carry slashes and dashes, which make
    /// poor field names.
    fn name(self) -> &'static str;

    /// The category whose [`Self::name`] is `name`, if any.
    fn from_name(name: &str) -> Option<Self>;

    /// The category whose [`Self::api_name`] is `api_name`, if any. Categories
    /// OpenAI adds later are unknown here and come back as `None`.
    fn from_api_name(api_name: &str) -> Option<Self>;
}

impl OpenAiCategoryRules for OpenAiCategory {
    const ALL: [Self; 13] = [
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

    fn api_name(self) -> &'static str {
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

    fn name(self) -> &'static str {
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

    fn from_name(name: &str) -> Option<Self> {
        Self::ALL
            .into_iter()
            .find(|category| category.name() == name)
    }

    fn from_api_name(api_name: &str) -> Option<Self> {
        Self::ALL
            .into_iter()
            .find(|category| category.api_name() == api_name)
    }
}

#[cfg_attr(not(test), allow(dead_code))]
pub(crate) trait OpenAiCategoryTriggersRules: Sized {
    /// Every category set to `trigger`.
    fn all(trigger: CategoryTrigger) -> Self;

    fn get(&self, category: OpenAiCategory) -> CategoryTrigger;

    fn set(&mut self, category: OpenAiCategory, trigger: CategoryTrigger);

    fn field(&self, category: OpenAiCategory) -> &CategoryTrigger;

    fn field_mut(&mut self, category: OpenAiCategory) -> &mut CategoryTrigger;
}

impl OpenAiCategoryTriggersRules for OpenAiCategoryTriggers {
    fn all(trigger: CategoryTrigger) -> Self {
        let mut triggers = Self::default();
        for category in OpenAiCategory::ALL {
            triggers.set(category, trigger);
        }
        triggers
    }

    fn get(&self, category: OpenAiCategory) -> CategoryTrigger {
        *self.field(category)
    }

    fn set(&mut self, category: OpenAiCategory, trigger: CategoryTrigger) {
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

