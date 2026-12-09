//! What drives `bot_dm` and `moderator` from outside: SimpleX's events, taken
//! at each tick of the schedule — those of the bot's direct chats to `bot_dm`,
//! those of the groups to `moderator`. A driver is the glue's too, so it
//! decides nothing either: a loop over one call, each item passed on by one
//! call, an error logged.

use std::sync::Arc;

use super::convert::{simplex_to_bot_dm, simplex_to_moderator};

/// The direct chats' events, each to `bot_dm`'s `handle_event`.
pub struct DirectEvents<M, B> {
    pub simplex: Arc<M>,
    pub bot_dm: Arc<B>,
}

impl<M: simplex::ports::Inbound, B: bot_dm::ports::Inbound> DirectEvents<M, B> {
    pub async fn tick(&self) -> Result<(), simplex::ports::Err> {
        for event in self.simplex.take_direct_events().await? {
            if let Err(e) = self
                .bot_dm
                .handle_event(simplex_to_bot_dm::direct_event_to_bot_dm(event))
                .await
            {
                log::error!("handling a direct message: {e}");
            }
        }
        Ok(())
    }
}

/// The groups' events, each to `moderator`'s `handle_group_event`.
pub struct GroupEvents<M, D> {
    pub simplex: Arc<M>,
    pub moderator: Arc<D>,
}

impl<M: simplex::ports::Inbound, D: moderator::ports::Inbound> GroupEvents<M, D> {
    pub async fn tick(&self) -> Result<(), simplex::ports::Err> {
        for event in self.simplex.take_group_events().await? {
            if let Err(e) = self
                .moderator
                .handle_group_event(simplex_to_moderator::group_event_to_moderator(event))
                .await
            {
                log::error!("handling a group event: {e}");
            }
        }
        Ok(())
    }
}
