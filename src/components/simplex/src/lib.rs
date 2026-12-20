//! SimpleX: the bot's profile on a SimpleX CLI, reached over its WebSocket
//! API — its direct chats and the groups it moderates.

mod adapter;
mod consts;
mod driver;
mod message_split;

pub use simplex_ports as ports;

/// Connects to the SimpleX CLI of `config`.
pub async fn new(config: ports::Config) -> Result<impl ports::Inbound, ports::Err> {
    adapter::SimplexAdapter::new(config).await
}
