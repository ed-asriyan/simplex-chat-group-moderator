//! The AI providers the moderator's conditions ask: OpenAI's Moderation API
//! and the models on OpenRouter, over HTTP, each call queued behind the others
//! of the same key.

mod ai_gateway;
mod model;
mod openai;
mod openrouter;

pub use ai_ports as ports;

/// The providers, on the real APIs.
pub fn new() -> Result<impl ports::Inbound, ports::Err> {
    ai_gateway::AiGateway::new()
}
