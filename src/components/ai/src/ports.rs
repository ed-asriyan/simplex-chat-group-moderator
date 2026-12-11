//! `ai`'s boundary: the questions the moderator asks OpenAI and OpenRouter
//! with an owner's own keys, every one of them through one queue that keeps
//! each key within its provider's rate limit.

use async_trait::async_trait;

pub use crate::model::{
    ApiRetry, Err, InstructionContextMessage, KeyCheck, MessageAttachment, OpenAiCategory,
    OpenAiModerationResult, OpenRouterInstructionVerdict,
};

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
