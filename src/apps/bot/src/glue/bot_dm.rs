//! `bot_dm`'s outbound port: the direct messages are `simplex`'s, and the
//! groups an owner has, joining one and its configuration `moderator`'s.

use std::sync::Arc;

use async_trait::async_trait;
use bot_dm::ports::{Err, GroupId, GroupSummary, MessengerGroup, UserId};

use super::convert::{bot_dm_to_moderator, moderator_to_bot_dm};

pub struct BotDmOut<M, D> {
    pub simplex: Arc<M>,
    pub moderator: Arc<D>,
}

#[async_trait]
impl<M, D> bot_dm::ports::Outbound for BotDmOut<M, D>
where
    M: simplex::ports::Inbound,
    D: moderator::ports::Inbound,
{
    async fn send_dm(&self, user_id: UserId, text: String) -> Result<(), Err> {
        self.simplex.send_dm(user_id, text).await
    }

    async fn try_join_group(
        &self,
        owner_id: UserId,
        group: MessengerGroup,
    ) -> Result<GroupSummary, Err> {
        self.moderator
            .try_join_group(
                owner_id,
                bot_dm_to_moderator::messenger_group_to_moderator(group),
            )
            .await
            .map(moderator_to_bot_dm::group_summary_to_bot_dm)
    }

    async fn get_groups(&self, owner_id: UserId) -> Result<Vec<GroupSummary>, Err> {
        self.moderator
            .get_groups(owner_id)
            .await
            .map(moderator_to_bot_dm::group_summary_list_to_bot_dm)
    }

    async fn get_config_json(&self, owner_id: UserId, group_id: GroupId) -> Result<String, Err> {
        self.moderator.get_config_json(owner_id, group_id).await
    }

    async fn set_config_json(
        &self,
        owner_id: UserId,
        group_id: GroupId,
        json: String,
    ) -> Result<(), Err> {
        self.moderator
            .set_config_json(owner_id, group_id, json)
            .await
    }
}
