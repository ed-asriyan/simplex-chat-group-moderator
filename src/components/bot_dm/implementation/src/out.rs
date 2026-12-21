//! The traits the use case is written against (`model`), over the one
//! `Outbound`.

use std::sync::Arc;

use async_trait::async_trait;

use crate::model::{
    BotMessenger, Err, GroupId, GroupOperations, GroupSummary, JoinError, MessengerGroup, UserId,
};
use crate::ports::Outbound;

pub struct Out<O>(pub Arc<O>);

#[async_trait]
impl<O: Outbound> BotMessenger for Out<O> {
    async fn send_dm(&self, user_id: &UserId, text: &str) -> Result<(), Err> {
        self.0.send_dm(*user_id, text.to_string()).await
    }
}

#[async_trait]
impl<O: Outbound> GroupOperations for Out<O> {
    async fn try_join_group(
        &self,
        user_id: UserId,
        group: &MessengerGroup,
    ) -> Result<GroupSummary, JoinError> {
        self.0.try_join_group(user_id, group.clone()).await
    }

    async fn get_groups(&self, user_id: UserId) -> Result<Vec<GroupSummary>, Err> {
        self.0.get_groups(user_id).await
    }

    async fn set_config_json(
        &self,
        user_id: UserId,
        group_id: GroupId,
        json: &str,
    ) -> Result<(), Err> {
        self.0
            .set_config_json(user_id, group_id, json.to_string())
            .await
    }

    async fn get_config_json(&self, user_id: UserId, group_id: GroupId) -> Result<String, Err> {
        self.0.get_config_json(user_id, group_id).await
    }
}
