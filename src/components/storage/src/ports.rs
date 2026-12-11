//! `storage`'s boundary: the groups the bot is in, whose they are, their
//! rules, and the members it owes a restore to, kept in SQLite. A rule is kept
//! as the owner wrote it: its condition tree and its actions, each in the table
//! of its kind, so a migration can change any of them.

use async_trait::async_trait;
use chrono::{DateTime, Utc};

pub use crate::types::*;

#[async_trait]
pub trait Inbound: Send + Sync {
    // ---- the groups and their owners ----

    /// Registers the group to its owner under a new id of its own, and returns
    /// it; a group registered already is refused, and keeps its owner, name
    /// and rules.
    async fn save_owner(
        &self,
        messenger_group_id: MessengerGroupId,
        name: String,
        owner_id: UserId,
    ) -> Result<GroupId, Err>;
    async fn get_owner_by_messenger_id(
        &self,
        messenger_group_id: MessengerGroupId,
    ) -> Result<Option<UserId>, Err>;
    async fn get_groups_by_owner_id(&self, owner_id: UserId) -> Result<Vec<Group>, Err>;
    async fn get_owner_by_id(&self, group_id: GroupId) -> Result<Option<UserId>, Err>;
    async fn set_group_name(
        &self,
        messenger_group_id: MessengerGroupId,
        name: String,
    ) -> Result<(), Err>;
    async fn get_group_by_messenger_id(
        &self,
        messenger_group_id: MessengerGroupId,
    ) -> Result<Option<Group>, Err>;
    /// Forgets the group: its rules, and the restores it is owed.
    async fn delete_group_data(&self, messenger_group_id: MessengerGroupId) -> Result<(), Err>;

    // ---- the groups' rules, in their order ----

    async fn get_group_rules(&self, group_id: GroupId) -> Result<Vec<RuleDraft>, Err>;
    async fn get_group_rules_by_messenger_id(
        &self,
        messenger_group_id: MessengerGroupId,
    ) -> Result<Vec<RuleDraft>, Err>;
    /// Replaces the group's rules, all at once or not at all.
    async fn set_group_rules(&self, group_id: GroupId, rules: Vec<RuleDraft>) -> Result<(), Err>;

    // ---- the members owed a restore ----

    /// Owes the member a restore at `execute_at`; one already owed moves there.
    async fn save_restore(
        &self,
        messenger_group_id: MessengerGroupId,
        member_id: UserId,
        execute_at: DateTime<Utc>,
    ) -> Result<(), Err>;
    async fn delete_restores_for_member(
        &self,
        messenger_group_id: MessengerGroupId,
        member_id: UserId,
    ) -> Result<(), Err>;
    async fn list_due_restores(
        &self,
        now: DateTime<Utc>,
    ) -> Result<Vec<ScheduledMemberRestore>, Err>;
    /// Drops the restore, unless it was moved past `execute_at` meanwhile.
    async fn delete_restore(&self, id: i64, execute_at: DateTime<Utc>) -> Result<(), Err>;
}
