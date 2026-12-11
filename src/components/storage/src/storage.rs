//! The component: the two repositories on one connection, behind one
//! `Inbound`.

use std::sync::{Arc, Mutex};

use async_trait::async_trait;
use chrono::{DateTime, Utc};
use rusqlite::Connection;

use crate::member_restore_repo_sqlite::SqliteMemberRestoreRepository;
use crate::migrations;
use crate::moderator_repo_sqlite::SqliteModerationRepository;
use crate::ports::{
    Err, Group, GroupId, Inbound, MessengerGroupId, RuleDraft, ScheduledMemberRestore, UserId,
};

pub struct Storage {
    groups: SqliteModerationRepository,
    restores: SqliteMemberRestoreRepository,
}

impl Storage {
    /// The database at `path`, brought to the latest migration.
    pub async fn open(path: &str) -> Result<Self, Err> {
        let conn = Arc::new(Mutex::new(Connection::open(path)?));
        migrations::run(conn.clone()).await?;
        Ok(Storage {
            groups: SqliteModerationRepository::new(conn.clone()),
            restores: SqliteMemberRestoreRepository::new(conn),
        })
    }
}

#[async_trait]
impl Inbound for Storage {
    async fn save_owner(
        &self,
        messenger_group_id: MessengerGroupId,
        name: String,
        owner_id: UserId,
    ) -> Result<GroupId, Err> {
        self.groups
            .save_owner(&messenger_group_id, &name, &owner_id)
            .await
    }

    async fn get_owner_by_messenger_id(
        &self,
        messenger_group_id: MessengerGroupId,
    ) -> Result<Option<UserId>, Err> {
        self.groups
            .get_owner_by_messenger_id(&messenger_group_id)
            .await
    }

    async fn get_groups_by_owner_id(&self, owner_id: UserId) -> Result<Vec<Group>, Err> {
        self.groups.get_groups_by_owner_id(&owner_id).await
    }

    async fn get_owner_by_id(&self, group_id: GroupId) -> Result<Option<UserId>, Err> {
        self.groups.get_owner_by_id(&group_id).await
    }

    async fn set_group_name(
        &self,
        messenger_group_id: MessengerGroupId,
        name: String,
    ) -> Result<(), Err> {
        self.groups.set_group_name(&messenger_group_id, &name).await
    }

    async fn get_group_by_messenger_id(
        &self,
        messenger_group_id: MessengerGroupId,
    ) -> Result<Option<Group>, Err> {
        self.groups
            .get_group_by_messenger_id(&messenger_group_id)
            .await
    }

    async fn delete_group_data(&self, messenger_group_id: MessengerGroupId) -> Result<(), Err> {
        self.groups.delete_group_data(&messenger_group_id).await
    }

    async fn get_group_rules(&self, group_id: GroupId) -> Result<Vec<RuleDraft>, Err> {
        self.groups.get_group_rules(&group_id).await
    }

    async fn get_group_rules_by_messenger_id(
        &self,
        messenger_group_id: MessengerGroupId,
    ) -> Result<Vec<RuleDraft>, Err> {
        self.groups
            .get_group_rules_by_messenger_id(&messenger_group_id)
            .await
    }

    async fn set_group_rules(&self, group_id: GroupId, rules: Vec<RuleDraft>) -> Result<(), Err> {
        self.groups.set_group_rules(&group_id, &rules).await
    }

    async fn save_restore(
        &self,
        messenger_group_id: MessengerGroupId,
        member_id: UserId,
        execute_at: DateTime<Utc>,
    ) -> Result<(), Err> {
        self.restores
            .save(&messenger_group_id, &member_id, execute_at)
            .await
    }

    async fn delete_restores_for_member(
        &self,
        messenger_group_id: MessengerGroupId,
        member_id: UserId,
    ) -> Result<(), Err> {
        self.restores
            .delete_for_member(&messenger_group_id, &member_id)
            .await
    }

    async fn list_due_restores(
        &self,
        now: DateTime<Utc>,
    ) -> Result<Vec<ScheduledMemberRestore>, Err> {
        self.restores.list_due(now).await
    }

    async fn delete_restore(&self, id: i64, execute_at: DateTime<Utc>) -> Result<(), Err> {
        self.restores.delete(id, execute_at).await
    }
}
