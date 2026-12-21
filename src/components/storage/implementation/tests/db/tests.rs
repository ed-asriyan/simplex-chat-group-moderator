//! `storage` made on a database in memory, seen as the two things the
//! moderator keeps in it: the groups with their rules, and the restores owed.
//! Each part calls the `Inbound` functions of its own.

use std::sync::Arc;

use chrono::{DateTime, Utc};
use storage::ports::{
    Err, Group, GroupId, Inbound, MessengerGroupId, ModerationAction, ModerationCondition,
    RuleDraft, ScheduledMemberRestore, Trigger, UserId,
};

pub type Db = Arc<dyn Inbound>;

/// A database of its own, with every migration applied.
pub async fn db() -> Db {
    Arc::new(
        storage::new(":memory:")
            .await
            .expect("an in-memory database"),
    )
}

/// The groups, their owners and their rules.
#[derive(Clone)]
pub struct Repo(pub Db);

impl Repo {
    pub async fn save_owner(
        &self,
        messenger_group_id: &MessengerGroupId,
        name: &str,
        owner_id: &UserId,
    ) -> Result<GroupId, Err> {
        self.0
            .save_owner(*messenger_group_id, name.to_string(), *owner_id)
            .await
    }

    pub async fn get_owner_by_messenger_id(
        &self,
        messenger_group_id: &MessengerGroupId,
    ) -> Result<Option<UserId>, Err> {
        self.0.get_owner_by_messenger_id(*messenger_group_id).await
    }

    pub async fn get_owner_by_id(&self, group_id: &GroupId) -> Result<Option<UserId>, Err> {
        self.0.get_owner_by_id(*group_id).await
    }

    pub async fn get_groups_by_owner_id(&self, owner_id: &UserId) -> Result<Vec<Group>, Err> {
        self.0.get_groups_by_owner_id(*owner_id).await
    }

    pub async fn set_group_name(
        &self,
        messenger_group_id: &MessengerGroupId,
        name: &str,
    ) -> Result<(), Err> {
        self.0
            .set_group_name(*messenger_group_id, name.to_string())
            .await
    }

    pub async fn get_group_by_messenger_id(
        &self,
        messenger_group_id: &MessengerGroupId,
    ) -> Result<Option<Group>, Err> {
        self.0.get_group_by_messenger_id(*messenger_group_id).await
    }

    pub async fn get_group_rules(&self, group_id: &GroupId) -> Result<Vec<RuleDraft>, Err> {
        self.0.get_group_rules(*group_id).await
    }

    pub async fn get_group_rules_by_messenger_id(
        &self,
        messenger_group_id: &MessengerGroupId,
    ) -> Result<Vec<RuleDraft>, Err> {
        self.0
            .get_group_rules_by_messenger_id(*messenger_group_id)
            .await
    }

    pub async fn set_group_rules(
        &self,
        group_id: &GroupId,
        rules: &[RuleDraft],
    ) -> Result<(), Err> {
        self.0.set_group_rules(*group_id, rules.to_vec()).await
    }

    pub async fn delete_group_data(
        &self,
        messenger_group_id: &MessengerGroupId,
    ) -> Result<(), Err> {
        self.0.delete_group_data(*messenger_group_id).await
    }
}

/// The members owed a restore.
#[derive(Clone)]
pub struct Restores(pub Db);

impl Restores {
    pub async fn save(
        &self,
        messenger_group_id: &MessengerGroupId,
        member_id: &UserId,
        execute_at: DateTime<Utc>,
    ) -> Result<(), Err> {
        self.0
            .save_restore(*messenger_group_id, *member_id, execute_at)
            .await
    }

    pub async fn delete_for_member(
        &self,
        messenger_group_id: &MessengerGroupId,
        member_id: &UserId,
    ) -> Result<(), Err> {
        self.0
            .delete_restores_for_member(*messenger_group_id, *member_id)
            .await
    }

    pub async fn list_due(&self, now: DateTime<Utc>) -> Result<Vec<ScheduledMemberRestore>, Err> {
        self.0.list_due_restores(now).await
    }

    pub async fn delete(&self, id: i64, execute_at: DateTime<Utc>) -> Result<(), Err> {
        self.0.delete_restore(id, execute_at).await
    }
}

/// A rule for when someone sends a message, on, with no name.
pub fn message_rule(actions: Vec<ModerationAction>, condition: ModerationCondition) -> RuleDraft {
    RuleDraft {
        name: None,
        trigger: Trigger::MessagePosted,
        enabled: true,
        notify: true,
        condition: Some(condition),
        actions,
    }
}

/// A rule for when someone joins, on, with no name.
pub fn join_rule(
    actions: Vec<ModerationAction>,
    condition: Option<ModerationCondition>,
) -> RuleDraft {
    RuleDraft {
        name: None,
        trigger: Trigger::MemberJoined,
        enabled: true,
        notify: true,
        condition,
        actions,
    }
}

/// `rule` with a name and both switches set to `on`.
pub fn named(mut rule: RuleDraft, name: &str, on: bool) -> RuleDraft {
    rule.name = Some(name.to_string());
    rule.enabled = on;
    rule.notify = on;
    rule
}

/// `rule` with its two switches set.
pub fn switched(mut rule: RuleDraft, enabled: bool, notify: bool) -> RuleDraft {
    rule.enabled = enabled;
    rule.notify = notify;
    rule
}
