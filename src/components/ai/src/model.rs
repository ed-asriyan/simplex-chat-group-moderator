//! What the gateway is written against: the moderator's questions to OpenAI
//! and OpenRouter (`OpenAi`, `OpenRouter`), and the types they exchange.

use async_trait::async_trait;
use std::collections::{BTreeMap, BTreeSet};
use std::error::Error;

pub type Err = Box<dyn Error + Send + Sync>;

/// How hard a condition tries its provider — OpenAI or OpenRouter — before
/// reading a failure as "no verdict": `max_attempts` calls in all (1 means no
/// retry), `retry_delay_seconds` apart. Only a failure that can pass — the
/// provider's trouble, a timeout, rate limiting — is tried again.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct ApiRetry {
    pub max_attempts: u32,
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

impl ApiRetry {
    /// One call, never repeated.
    pub const NONE: Self = Self {
        max_attempts: 1,
        retry_delay_seconds: 0,
    };
}

/// One of the categories `omni-moderation-latest` scores a text in.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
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

/// OpenAI's verdict on one text, in this context's own terms.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct OpenAiModerationResult {
    /// The categories OpenAI flagged by its own thresholds.
    pub flagged: BTreeSet<OpenAiCategory>,
    /// OpenAI's score per category, 0.0..=1.0. A category missing here scores 0.
    pub scores: BTreeMap<OpenAiCategory, f64>,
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

/// An earlier message as it is sent to a model: read for context, not judged.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct InstructionContextMessage {
    pub author_name: String,
    pub text: String,
    pub attachment: Option<MessageAttachment>,
}

/// A model's answer about one message: whether it is what the owner's
/// instruction describes, and the model's own one-sentence reason.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OpenRouterInstructionVerdict {
    pub matches: bool,
    pub reason: String,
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
