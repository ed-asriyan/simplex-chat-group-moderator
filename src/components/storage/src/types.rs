//! What `storage` reads from the values of its ports when it writes them to,
//! and reads them back from, its tables: a category's, a trigger's and an
//! action's name.

use crate::ports::{CategoryTrigger, ModerationAction, OpenAiCategory, OpenAiCategoryTriggers, Trigger};

pub(crate) trait OpenAiCategoryRules: Sized {
    /// Every category, in the order reasons list them.
    const ALL: [Self; 13];

    /// The name used in the rules JSON and in the database, e.g.
    /// `hate_threatening`: the API's names carry slashes and dashes, which make
    /// poor field names.
    fn name(self) -> &'static str;

    /// The category whose [`Self::name`] is `name`, if any.
    fn from_name(name: &str) -> Option<Self>;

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

}

pub(crate) trait OpenAiCategoryTriggersRules: Sized {
    fn get(&self, category: OpenAiCategory) -> CategoryTrigger;

    fn set(&mut self, category: OpenAiCategory, trigger: CategoryTrigger);

    fn field(&self, category: OpenAiCategory) -> &CategoryTrigger;

    fn field_mut(&mut self, category: OpenAiCategory) -> &mut CategoryTrigger;
}

impl OpenAiCategoryTriggersRules for OpenAiCategoryTriggers {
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

pub(crate) trait TriggerRules: Sized {
    /// The name used in the group's JSON and in the database.
    fn name(self) -> &'static str;

    /// The trigger whose [`Self::name`] is `name`, if any.
    fn from_name(name: &str) -> Option<Self>;
}

impl TriggerRules for Trigger {
    fn name(self) -> &'static str {
        match self {
            Self::MessagePosted => "message_posted",
            Self::MemberJoined => "member_joined",
        }
    }

    fn from_name(name: &str) -> Option<Self> {
        [Self::MessagePosted, Self::MemberJoined]
            .into_iter()
            .find(|trigger| trigger.name() == name)
    }
}

pub(crate) trait ModerationActionRules: Sized {
    /// The action's `type` in `moderation_actions`.
    fn type_name(&self) -> &'static str;
}

impl ModerationActionRules for ModerationAction {
    fn type_name(&self) -> &'static str {
        match self {
            Self::SendMemberMessage(_) => "SendMemberMessage",
            Self::ModerateMessage(_) => "ModerateMessage",
            Self::SetAuthorObserver(_) => "SetAuthorObserver",
            Self::KickAuthor(_) => "KickAuthor",
        }
    }
}
