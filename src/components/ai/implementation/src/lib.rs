//! The AI providers the moderator's conditions ask: OpenAI's Moderation API
//! and the models on OpenRouter, over HTTP, each call queued behind the others
//! of the same key.

mod ai_gateway;
mod model;
mod openai;
mod openrouter;

pub use ai_ports as ports;

/// The providers, on the real APIs. `openai_key` is the bot operator's, the one
/// every message for OpenAI is sent with; without it OpenAI is never asked
/// (US-E25c).
pub fn new(openai_key: Option<String>) -> Result<impl ports::Inbound, ports::Err> {
    ai_gateway::AiGateway::new(openai_key)
}
