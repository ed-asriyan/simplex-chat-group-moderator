//! What the gateway is written against: the moderator's questions to OpenAI
//! and OpenRouter (`OpenAi`, `OpenRouter`), and the types they exchange.

pub use crate::ports::{
    ApiRetry, Err, InstructionContextMessage, KeyCheck, MessageAttachment, OpenAiCategory,
    OpenAiModerationResult, OpenRouterInstructionVerdict,
};

use async_trait::async_trait;

#[cfg(test)]
pub(crate) trait ApiRetryRules: Sized {
    /// One call, never repeated.
    const NONE: Self;
}

#[cfg(test)]
impl ApiRetryRules for ApiRetry {
    const NONE: Self = Self {
        max_attempts: 1,
        retry_delay_seconds: 0,
    };
}

pub(crate) trait OpenAiCategoryRules: Sized {
    /// Every category, in the order reasons list them.
    const ALL: [Self; 13];

    /// The name OpenAI's API uses for this category, e.g. `hate/threatening`.
    fn api_name(self) -> &'static str;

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

    fn from_api_name(api_name: &str) -> Option<Self> {
        Self::ALL
            .into_iter()
            .find(|category| category.api_name() == api_name)
    }
}

/// Outbound port: what the moderator asks OpenAI, always with the owner's own
/// key: verdicts from the moderation model.
///
/// An `Err` from `classify` means there is no verdict — OpenAI was
/// unreachable, refused the key, rate limited it, or the request waited too
/// long — and callers treat it as "no match": a failing provider must not stop
/// the rest of moderation.
///
/// `verify` is asked when an owner saves rules.
#[async_trait]
pub trait OpenAi: Send + Sync {
    async fn classify(
        &self,
        api_key: &str,
        text: &str,
        retry: &ApiRetry,
    ) -> Result<OpenAiModerationResult, Err>;

    /// Whether a key can call the moderation endpoint.
    async fn verify(&self, api_key: &str) -> KeyCheck;
}

/// Outbound port: what the moderator asks OpenRouter, always with the owner's
/// own key: verdicts from a model following the owner's instruction.
///
/// An `Err` from `matches_instruction` means there is no verdict, exactly as
/// for [`OpenAi::classify`], and callers treat it as "no match".
///
/// `verify_model` is asked when an owner saves rules.
#[async_trait]
pub trait OpenRouter: Send + Sync {
    /// Whether `model`, given the owner's `instruction`, says `text`, written
    /// by `author_name`, is what the instruction describes, and why. `context`
    /// is the group's earlier messages, oldest first, for the model to read but
    /// not judge.
    async fn matches_instruction(
        &self,
        api_key: &str,
        model: &str,
        instruction: &str,
        author_name: &str,
        text: &str,
        context: &[InstructionContextMessage],
        retry: &ApiRetry,
    ) -> Result<OpenRouterInstructionVerdict, Err>;

    /// Whether a key can have `model` answer — a real request, a few tokens
    /// long, so it also proves the account has credits.
    async fn verify_model(&self, api_key: &str, model: &str) -> KeyCheck;
}
