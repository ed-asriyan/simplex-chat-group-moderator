//! `ai`'s ports: the questions the moderator asks OpenAI and OpenRouter
//! with an owner's own keys, every one of them through one queue that keeps
//! each key within its provider's rate limit.

use async_trait::async_trait;
use std::collections::{BTreeMap, BTreeSet};
use std::error::Error;

#[async_trait]
pub trait Inbound: Send + Sync {
    /// OpenAI's Moderation API's verdict on `text`, tried as `retry` says.
    /// [US-E25b]
    async fn classify(
        &self,
        api_key: String,
        text: String,
        retry: ApiRetry,
    ) -> Result<OpenAiModerationResult, Err>;
    /// Whether the key can ask OpenAI's Moderation API. [US-C4]
    async fn verify_openai_key(&self, api_key: String) -> KeyCheck;
    /// Whether `model`, asked on OpenRouter, finds that `text`, by
    /// `author_name`, after `context`, is what `instruction` describes.
    /// [US-E26b, US-E26e]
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
    /// Whether the key can ask `model` on OpenRouter. [US-C4]
    async fn verify_openrouter_model(&self, api_key: String, model: String) -> KeyCheck;
}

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
