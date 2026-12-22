//! The traits the use cases are written against (`model::outbound`), each
//! over the one `Outbound`. A use case keeps the rules it checks, its trigger's
//! own types; what is kept is each rule as the owner wrote it, made a rule
//! again when it is read.

use std::sync::Arc;
use std::time::Duration;

use async_trait::async_trait;
use chrono::{DateTime, Utc};

use crate::model::{
    ApiRetry, Err, Group, GroupCharacterActivityRepository, GroupConfig, GroupId,
    GroupLineActivityRepository, GroupMemberRole, GroupMessageActivityRepository,
    GroupMessageHistoryRepository, GroupModerator, InstructionContextMessage, KeyCheck,
    MemberRestoreRepository, MessageId, MessengerGroupId, ModerationNotifier, ModerationReport,
    ModerationRepository, ModerationRule, OpenAi, OpenAiModerationResult, OpenRouter,
    OpenRouterInstructionVerdict, RecentGroupMessage, ScheduledMemberRestore,
    UserCharacterActivityRepository, UserId, UserLineActivityRepository,
    UserMessageActivityRepository, UserModerationActivityRepository,
};
use crate::ports::{GroupSummary, Outbound};
use crate::rules::RuleDraft;

pub struct Out<O>(pub Arc<O>);

impl<O> Clone for Out<O> {
    fn clone(&self) -> Self {
        Out(self.0.clone())
    }
}

fn rules_of(drafts: Vec<RuleDraft>) -> Result<Vec<ModerationRule>, Err> {
    drafts.into_iter().map(ModerationRule::try_from).collect()
}

#[async_trait]
impl<O: Outbound> ModerationNotifier for Out<O> {
    async fn notify_moderation(
        &self,
        user_id: UserId,
        group: &Group,
        report: &ModerationReport,
    ) -> Result<(), Err> {
        let group = GroupSummary {
            id: group.id,
            name: group.name.clone(),
        };
        self.0
            .notify_moderation(user_id, group, report.clone())
            .await
    }
}

#[async_trait]
impl<O: Outbound> GroupModerator for Out<O> {
    async fn delete_message(&self, group_id: &GroupId, message_id: &MessageId) -> Result<(), Err> {
        self.0.delete_message(*group_id, *message_id).await
    }

    async fn kick_member(
        &self,
        group_id: &GroupId,
        user_id: &UserId,
        delete_all_messages: bool,
    ) -> Result<(), Err> {
        self.0
            .kick_member(*group_id, *user_id, delete_all_messages)
            .await
    }

    async fn send_member_message(
        &self,
        group_id: &GroupId,
        user_id: &UserId,
        text: &str,
    ) -> Result<(), Err> {
        self.0
            .send_member_message(*group_id, *user_id, text.to_string())
            .await
    }

    async fn set_member_role(
        &self,
        group_id: &GroupId,
        user_id: &UserId,
        role: GroupMemberRole,
    ) -> Result<(), Err> {
        self.0.set_member_role(*group_id, *user_id, role).await
    }

    async fn join_group(
        &self,
        messenger_group_id: MessengerGroupId,
    ) -> Result<MessengerGroupId, Err> {
        self.0.join_group(messenger_group_id).await
    }
}

#[async_trait]
impl<O: Outbound> MemberRestoreRepository for Out<O> {
    async fn save(
        &self,
        messenger_group_id: &MessengerGroupId,
        member_id: &UserId,
        execute_at: DateTime<Utc>,
    ) -> Result<(), Err> {
        self.0
            .save_restore(*messenger_group_id, *member_id, execute_at)
            .await
    }

    async fn delete_for_member(
        &self,
        messenger_group_id: &MessengerGroupId,
        member_id: &UserId,
    ) -> Result<(), Err> {
        self.0
            .delete_restores_for_member(*messenger_group_id, *member_id)
            .await
    }

    async fn list_due(&self, now: DateTime<Utc>) -> Result<Vec<ScheduledMemberRestore>, Err> {
        self.0.list_due_restores(now).await
    }

    async fn delete(&self, id: i64, execute_at: DateTime<Utc>) -> Result<(), Err> {
        self.0.delete_restore(id, execute_at).await
    }
}

#[async_trait]
impl<O: Outbound> ModerationRepository for Out<O> {
    async fn save_owner(
        &self,
        messenger_group_id: &MessengerGroupId,
        name: &str,
        owner_id: &UserId,
    ) -> Result<GroupId, Err> {
        self.0
            .save_owner(*messenger_group_id, name.to_string(), *owner_id)
            .await
    }

    async fn get_owner_by_messenger_id(
        &self,
        messenger_group_id: &MessengerGroupId,
    ) -> Result<Option<UserId>, Err> {
        self.0.get_owner_by_messenger_id(*messenger_group_id).await
    }

    async fn get_groups_by_owner_id(&self, owner_id: &UserId) -> Result<Vec<Group>, Err> {
        self.0.get_groups_by_owner_id(*owner_id).await
    }

    async fn get_owner_by_id(&self, group_id: &GroupId) -> Result<Option<UserId>, Err> {
        self.0.get_owner_by_id(*group_id).await
    }

    async fn set_group_name(
        &self,
        messenger_group_id: &MessengerGroupId,
        name: &str,
    ) -> Result<(), Err> {
        self.0
            .set_group_name(*messenger_group_id, name.to_string())
            .await
    }

    async fn get_group_config(&self, group_id: &GroupId) -> Result<GroupConfig, Err> {
        let rules = rules_of(self.0.get_group_rules(*group_id).await?)?;
        Ok(GroupConfig { rules })
    }

    async fn get_group_rules_by_messenger_id(
        &self,
        messenger_group_id: &MessengerGroupId,
    ) -> Result<Vec<ModerationRule>, Err> {
        rules_of(
            self.0
                .get_group_rules_by_messenger_id(*messenger_group_id)
                .await?,
        )
    }

    async fn set_group_config(&self, group_id: &GroupId, config: &GroupConfig) -> Result<(), Err> {
        let rules = config.rules.iter().cloned().map(RuleDraft::from).collect();
        self.0.set_group_rules(*group_id, rules).await
    }

    async fn delete_group_data(&self, messenger_group_id: &MessengerGroupId) -> Result<(), Err> {
        self.0.delete_group_data(*messenger_group_id).await
    }

    async fn get_group_by_messenger_id(
        &self,
        messenger_group_id: &MessengerGroupId,
    ) -> Result<Option<Group>, Err> {
        self.0.get_group_by_messenger_id(*messenger_group_id).await
    }
}

#[async_trait]
impl<O: Outbound> UserMessageActivityRepository for Out<O> {
    async fn record_message(
        &self,
        group_id: &MessengerGroupId,
        user_id: &UserId,
        timestamp: DateTime<Utc>,
        ttl: Duration,
    ) -> Result<(), Err> {
        self.0
            .record_author_message(*group_id, *user_id, timestamp, ttl)
            .await
    }

    async fn count_messages_since(
        &self,
        group_id: &MessengerGroupId,
        user_id: &UserId,
        since: DateTime<Utc>,
        now: DateTime<Utc>,
    ) -> Result<u32, Err> {
        self.0
            .count_author_messages_since(*group_id, *user_id, since, now)
            .await
    }
}

#[async_trait]
impl<O: Outbound> UserCharacterActivityRepository for Out<O> {
    async fn record_characters(
        &self,
        group_id: &MessengerGroupId,
        user_id: &UserId,
        timestamp: DateTime<Utc>,
        character_count: u32,
        ttl: Duration,
    ) -> Result<(), Err> {
        self.0
            .record_author_characters(*group_id, *user_id, timestamp, character_count, ttl)
            .await
    }

    async fn sum_characters_since(
        &self,
        group_id: &MessengerGroupId,
        user_id: &UserId,
        since: DateTime<Utc>,
        now: DateTime<Utc>,
    ) -> Result<u32, Err> {
        self.0
            .sum_author_characters_since(*group_id, *user_id, since, now)
            .await
    }
}

#[async_trait]
impl<O: Outbound> UserLineActivityRepository for Out<O> {
    async fn record_lines(
        &self,
        group_id: &MessengerGroupId,
        user_id: &UserId,
        timestamp: DateTime<Utc>,
        line_count: u32,
        ttl: Duration,
    ) -> Result<(), Err> {
        self.0
            .record_author_lines(*group_id, *user_id, timestamp, line_count, ttl)
            .await
    }

    async fn sum_lines_since(
        &self,
        group_id: &MessengerGroupId,
        user_id: &UserId,
        since: DateTime<Utc>,
        now: DateTime<Utc>,
    ) -> Result<u32, Err> {
        self.0
            .sum_author_lines_since(*group_id, *user_id, since, now)
            .await
    }
}

#[async_trait]
impl<O: Outbound> UserModerationActivityRepository for Out<O> {
    async fn record_moderated_message(
        &self,
        group_id: &MessengerGroupId,
        user_id: &UserId,
        timestamp: DateTime<Utc>,
        ttl: Duration,
    ) -> Result<(), Err> {
        self.0
            .record_author_moderation(*group_id, *user_id, timestamp, ttl)
            .await
    }

    async fn count_moderated_messages_since(
        &self,
        group_id: &MessengerGroupId,
        user_id: &UserId,
        since: DateTime<Utc>,
        now: DateTime<Utc>,
    ) -> Result<u32, Err> {
        self.0
            .count_author_moderations_since(*group_id, *user_id, since, now)
            .await
    }
}

#[async_trait]
impl<O: Outbound> GroupMessageActivityRepository for Out<O> {
    async fn record_message(
        &self,
        group_id: &MessengerGroupId,
        timestamp: DateTime<Utc>,
        ttl: Duration,
    ) -> Result<(), Err> {
        self.0.record_group_message(*group_id, timestamp, ttl).await
    }

    async fn count_messages_since(
        &self,
        group_id: &MessengerGroupId,
        since: DateTime<Utc>,
        now: DateTime<Utc>,
    ) -> Result<u32, Err> {
        self.0
            .count_group_messages_since(*group_id, since, now)
            .await
    }
}

#[async_trait]
impl<O: Outbound> GroupCharacterActivityRepository for Out<O> {
    async fn record_characters(
        &self,
        group_id: &MessengerGroupId,
        timestamp: DateTime<Utc>,
        character_count: u32,
        ttl: Duration,
    ) -> Result<(), Err> {
        self.0
            .record_group_characters(*group_id, timestamp, character_count, ttl)
            .await
    }

    async fn sum_characters_since(
        &self,
        group_id: &MessengerGroupId,
        since: DateTime<Utc>,
        now: DateTime<Utc>,
    ) -> Result<u32, Err> {
        self.0
            .sum_group_characters_since(*group_id, since, now)
            .await
    }
}

#[async_trait]
impl<O: Outbound> GroupLineActivityRepository for Out<O> {
    async fn record_lines(
        &self,
        group_id: &MessengerGroupId,
        timestamp: DateTime<Utc>,
        line_count: u32,
        ttl: Duration,
    ) -> Result<(), Err> {
        self.0
            .record_group_lines(*group_id, timestamp, line_count, ttl)
            .await
    }

    async fn sum_lines_since(
        &self,
        group_id: &MessengerGroupId,
        since: DateTime<Utc>,
        now: DateTime<Utc>,
    ) -> Result<u32, Err> {
        self.0.sum_group_lines_since(*group_id, since, now).await
    }
}

#[async_trait]
impl<O: Outbound> GroupMessageHistoryRepository for Out<O> {
    async fn record_message(
        &self,
        group_id: &MessengerGroupId,
        message: RecentGroupMessage,
        keep: u32,
    ) -> Result<(), Err> {
        self.0.remember_message(*group_id, message, keep).await
    }

    async fn record_edit(
        &self,
        group_id: &MessengerGroupId,
        message: RecentGroupMessage,
    ) -> Result<(), Err> {
        self.0.remember_edit(*group_id, message).await
    }

    async fn forget_message(
        &self,
        group_id: &MessengerGroupId,
        message_id: &MessageId,
    ) -> Result<(), Err> {
        self.0.forget_message(*group_id, *message_id).await
    }

    async fn messages_before(
        &self,
        group_id: &MessengerGroupId,
        message_id: &MessageId,
        count: u32,
        now: DateTime<Utc>,
    ) -> Result<Vec<RecentGroupMessage>, Err> {
        self.0
            .messages_before(*group_id, *message_id, count, now)
            .await
    }
}

#[async_trait]
impl<O: Outbound> OpenAi for Out<O> {
    async fn classify(
        &self,
        api_key: &str,
        text: &str,
        retry: &ApiRetry,
    ) -> Result<OpenAiModerationResult, Err> {
        self.0
            .classify(api_key.to_string(), text.to_string(), *retry)
            .await
    }

    async fn verify(&self, api_key: &str) -> KeyCheck {
        self.0.verify_openai_key(api_key.to_string()).await
    }
}

#[async_trait]
impl<O: Outbound> OpenRouter for Out<O> {
    async fn matches_instruction(
        &self,
        api_key: &str,
        model: &str,
        instruction: &str,
        author_name: &str,
        text: &str,
        context: &[InstructionContextMessage],
        retry: &ApiRetry,
    ) -> Result<OpenRouterInstructionVerdict, Err> {
        self.0
            .matches_instruction(
                api_key.to_string(),
                model.to_string(),
                instruction.to_string(),
                author_name.to_string(),
                text.to_string(),
                context.to_vec(),
                *retry,
            )
            .await
    }

    async fn verify_model(&self, api_key: &str, model: &str) -> KeyCheck {
        self.0
            .verify_openrouter_model(api_key.to_string(), model.to_string())
            .await
    }
}
