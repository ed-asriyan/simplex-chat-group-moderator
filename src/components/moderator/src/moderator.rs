//! The component: its three use cases on one `Outbound`, behind one `Inbound`.
//! The rules JSON is the editor link's, so it is read and written here, by the
//! rules' own serde, and what does not parse is refused in the words of the
//! rule that was refused (US-C2).

use std::sync::Arc;

use async_trait::async_trait;
use chrono::{DateTime, Utc};

use crate::application::{
    GroupAdministrationApplication, MemberRestoreApplication, MessageModerationApplication,
};
use crate::model::{
    Err, Group, GroupAdministration, GroupConfig, GroupId, MemberRestoreRunner, MessengerGroup,
    ModerationEngine, UserId,
};
use crate::out::Out;
use crate::ports::{GroupEvent, GroupSummary, Inbound, Outbound};

pub struct Moderator {
    moderation: MessageModerationApplication,
    groups: GroupAdministrationApplication,
    restores: MemberRestoreApplication,
}

impl Moderator {
    pub fn new<O: Outbound + 'static>(out: O) -> Self {
        let out = Arc::new(Out(Arc::new(out)));
        Moderator {
            moderation: MessageModerationApplication::new(
                out.clone(),
                out.clone(),
                out.clone(),
                out.clone(),
                out.clone(),
                out.clone(),
                out.clone(),
                out.clone(),
                out.clone(),
                out.clone(),
                out.clone(),
                out.clone(),
                out.clone(),
                out.clone(),
            ),
            groups: GroupAdministrationApplication::new(
                out.clone(),
                out.clone(),
                out.clone(),
                out.clone(),
            ),
            restores: MemberRestoreApplication::new(out.clone(), out),
        }
    }
}

fn summary(group: Group) -> GroupSummary {
    GroupSummary {
        id: group.id,
        name: group.name,
    }
}

/// What a configuration that does not parse says, in the words of the rule
/// that was refused: serde adds where in the JSON it was found, which an owner
/// reading the refusal in the chat cannot use (US-C2).
fn reason_of(error: &serde_json::Error) -> String {
    let text = error.to_string();
    match text.rsplit_once(" at line ") {
        Some((reason, place)) if place.contains(" column ") => reason.to_string(),
        _ => text,
    }
}

#[async_trait]
impl Inbound for Moderator {
    async fn handle_group_event(&self, event: GroupEvent) -> Result<(), Err> {
        match event {
            GroupEvent::MessagePosted(message) => {
                self.moderation.process_group_message(message).await
            }
            GroupEvent::MemberJoined(join) => self.moderation.process_member_join(join).await,
            GroupEvent::RemovedFromGroup { group_id } => self.groups.remove_group(group_id).await,
        }
    }

    async fn run_due_restores(&self, now: DateTime<Utc>) -> Result<(), Err> {
        self.restores.run_due_restores(now).await
    }

    async fn try_join_group(
        &self,
        owner_id: UserId,
        group: MessengerGroup,
    ) -> Result<GroupSummary, Err> {
        self.groups
            .try_join_group(owner_id, &group)
            .await
            .map(summary)
    }

    async fn get_groups(&self, owner_id: UserId) -> Result<Vec<GroupSummary>, Err> {
        let groups = self.groups.get_groups_by_owner_id(&owner_id).await?;
        Ok(groups.into_iter().map(summary).collect())
    }

    async fn get_config_json(&self, owner_id: UserId, group_id: GroupId) -> Result<String, Err> {
        let config = self.groups.get_group_config(owner_id, group_id).await?;
        Ok(serde_json::to_string(&config)?)
    }

    async fn set_config_json(
        &self,
        owner_id: UserId,
        group_id: GroupId,
        json: String,
    ) -> Result<(), Err> {
        let config: GroupConfig =
            serde_json::from_str(&json).map_err(|e| -> Err { reason_of(&e).into() })?;
        self.groups
            .set_group_config(owner_id, group_id, config)
            .await
    }
}
