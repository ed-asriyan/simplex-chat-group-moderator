//! `moderator`'s outbound port: telling the owner is `bot_dm`'s, the group in
//! the messenger `simplex`'s, the groups, their rules and the restores owed
//! `storage`'s, what the members and the groups did lately `activity`'s, and
//! the AI providers `ai`'s. `bot_dm` is made after `moderator`, from it, so
//! `moderator` reaches it through `Late`.

use std::sync::Arc;
use std::time::Duration;

use async_trait::async_trait;
use chrono::{DateTime, Utc};
use moderator::ports::{
    ApiRetry, Err, Group, GroupId, GroupMemberRole, GroupSummary, InstructionContextMessage,
    KeyCheck, MessageId, MessengerGroupId, ModerationReport, OpenAiModerationResult,
    OpenRouterInstructionVerdict, RecentGroupMessage, RuleDraft, ScheduledMemberRestore, UserId,
};

use super::convert::{
    activity_to_moderator, ai_to_moderator, moderator_to_activity, moderator_to_ai,
    moderator_to_bot_dm, moderator_to_simplex, moderator_to_storage, storage_to_moderator,
};
use crate::late::Late;

pub struct ModeratorOut<M, S, A, I> {
    pub bot_dm: Arc<Late<dyn bot_dm::ports::Inbound>>,
    pub simplex: Arc<M>,
    pub storage: Arc<S>,
    pub activity: Arc<A>,
    pub ai: Arc<I>,
}

#[async_trait]
impl<M, S, A, I> moderator::ports::Outbound for ModeratorOut<M, S, A, I>
where
    M: simplex::ports::Inbound,
    S: storage::ports::Inbound,
    A: activity::ports::Inbound,
    I: ai::ports::Inbound,
{
    async fn notify_moderation(
        &self,
        owner_id: UserId,
        group: GroupSummary,
        report: ModerationReport,
    ) -> Result<(), Err> {
        self.bot_dm
            .get()
            .send_moderation_notification(
                owner_id,
                moderator_to_bot_dm::group_summary_to_bot_dm(group),
                moderator_to_bot_dm::moderation_report_to_bot_dm(report),
            )
            .await
    }

    async fn delete_message(
        &self,
        group_id: MessengerGroupId,
        message_id: MessageId,
    ) -> Result<(), Err> {
        self.simplex.delete_message(group_id, message_id).await
    }

    async fn kick_member(
        &self,
        group_id: MessengerGroupId,
        member_id: UserId,
        delete_all_messages: bool,
    ) -> Result<(), Err> {
        self.simplex
            .kick_member(group_id, member_id, delete_all_messages)
            .await
    }

    async fn send_member_message(
        &self,
        group_id: MessengerGroupId,
        member_id: UserId,
        text: String,
    ) -> Result<(), Err> {
        self.simplex
            .send_member_message(group_id, member_id, text)
            .await
    }

    async fn set_member_role(
        &self,
        group_id: MessengerGroupId,
        member_id: UserId,
        role: GroupMemberRole,
    ) -> Result<(), Err> {
        self.simplex
            .set_member_role(
                group_id,
                member_id,
                moderator_to_simplex::group_member_role_to_simplex(role),
            )
            .await
    }

    async fn join_group(&self, group_id: MessengerGroupId) -> Result<MessengerGroupId, Err> {
        self.simplex.join_group(group_id).await
    }

    async fn save_owner(
        &self,
        messenger_group_id: MessengerGroupId,
        name: String,
        owner_id: UserId,
    ) -> Result<GroupId, Err> {
        self.storage
            .save_owner(messenger_group_id, name, owner_id)
            .await
    }

    async fn get_owner_by_messenger_id(
        &self,
        messenger_group_id: MessengerGroupId,
    ) -> Result<Option<UserId>, Err> {
        self.storage
            .get_owner_by_messenger_id(messenger_group_id)
            .await
    }

    async fn get_groups_by_owner_id(&self, owner_id: UserId) -> Result<Vec<Group>, Err> {
        self.storage
            .get_groups_by_owner_id(owner_id)
            .await
            .map(storage_to_moderator::group_list_to_moderator)
    }

    async fn get_owner_by_id(&self, group_id: GroupId) -> Result<Option<UserId>, Err> {
        self.storage.get_owner_by_id(group_id).await
    }

    async fn set_group_name(
        &self,
        messenger_group_id: MessengerGroupId,
        name: String,
    ) -> Result<(), Err> {
        self.storage.set_group_name(messenger_group_id, name).await
    }

    async fn get_group_by_messenger_id(
        &self,
        messenger_group_id: MessengerGroupId,
    ) -> Result<Option<Group>, Err> {
        self.storage
            .get_group_by_messenger_id(messenger_group_id)
            .await
            .map(storage_to_moderator::optional_group_to_moderator)
    }

    async fn get_group_rules(&self, group_id: GroupId) -> Result<Vec<RuleDraft>, Err> {
        self.storage
            .get_group_rules(group_id)
            .await
            .map(storage_to_moderator::rule_draft_list_to_moderator)
    }

    async fn get_group_rules_by_messenger_id(
        &self,
        messenger_group_id: MessengerGroupId,
    ) -> Result<Vec<RuleDraft>, Err> {
        self.storage
            .get_group_rules_by_messenger_id(messenger_group_id)
            .await
            .map(storage_to_moderator::rule_draft_list_to_moderator)
    }

    async fn set_group_rules(&self, group_id: GroupId, rules: Vec<RuleDraft>) -> Result<(), Err> {
        self.storage
            .set_group_rules(
                group_id,
                moderator_to_storage::rule_draft_list_to_storage(rules),
            )
            .await
    }

    async fn delete_group_data(&self, messenger_group_id: MessengerGroupId) -> Result<(), Err> {
        self.storage.delete_group_data(messenger_group_id).await
    }

    async fn save_restore(
        &self,
        messenger_group_id: MessengerGroupId,
        member_id: UserId,
        execute_at: DateTime<Utc>,
    ) -> Result<(), Err> {
        self.storage
            .save_restore(messenger_group_id, member_id, execute_at)
            .await
    }

    async fn delete_restores_for_member(
        &self,
        messenger_group_id: MessengerGroupId,
        member_id: UserId,
    ) -> Result<(), Err> {
        self.storage
            .delete_restores_for_member(messenger_group_id, member_id)
            .await
    }

    async fn list_due_restores(
        &self,
        now: DateTime<Utc>,
    ) -> Result<Vec<ScheduledMemberRestore>, Err> {
        self.storage
            .list_due_restores(now)
            .await
            .map(storage_to_moderator::scheduled_member_restore_list_to_moderator)
    }

    async fn delete_restore(&self, id: i64, execute_at: DateTime<Utc>) -> Result<(), Err> {
        self.storage.delete_restore(id, execute_at).await
    }

    async fn record_author_message(
        &self,
        group_id: MessengerGroupId,
        author_id: UserId,
        timestamp: DateTime<Utc>,
        ttl: Duration,
    ) -> Result<(), Err> {
        self.activity
            .record_author_message(group_id, author_id, timestamp, ttl)
            .await
    }

    async fn count_author_messages_since(
        &self,
        group_id: MessengerGroupId,
        author_id: UserId,
        since: DateTime<Utc>,
        now: DateTime<Utc>,
    ) -> Result<u32, Err> {
        self.activity
            .count_author_messages_since(group_id, author_id, since, now)
            .await
    }

    async fn record_author_characters(
        &self,
        group_id: MessengerGroupId,
        author_id: UserId,
        timestamp: DateTime<Utc>,
        character_count: u32,
        ttl: Duration,
    ) -> Result<(), Err> {
        self.activity
            .record_author_characters(group_id, author_id, timestamp, character_count, ttl)
            .await
    }

    async fn sum_author_characters_since(
        &self,
        group_id: MessengerGroupId,
        author_id: UserId,
        since: DateTime<Utc>,
        now: DateTime<Utc>,
    ) -> Result<u32, Err> {
        self.activity
            .sum_author_characters_since(group_id, author_id, since, now)
            .await
    }

    async fn record_author_lines(
        &self,
        group_id: MessengerGroupId,
        author_id: UserId,
        timestamp: DateTime<Utc>,
        line_count: u32,
        ttl: Duration,
    ) -> Result<(), Err> {
        self.activity
            .record_author_lines(group_id, author_id, timestamp, line_count, ttl)
            .await
    }

    async fn sum_author_lines_since(
        &self,
        group_id: MessengerGroupId,
        author_id: UserId,
        since: DateTime<Utc>,
        now: DateTime<Utc>,
    ) -> Result<u32, Err> {
        self.activity
            .sum_author_lines_since(group_id, author_id, since, now)
            .await
    }

    async fn record_author_moderation(
        &self,
        group_id: MessengerGroupId,
        author_id: UserId,
        timestamp: DateTime<Utc>,
        ttl: Duration,
    ) -> Result<(), Err> {
        self.activity
            .record_author_moderation(group_id, author_id, timestamp, ttl)
            .await
    }

    async fn count_author_moderations_since(
        &self,
        group_id: MessengerGroupId,
        author_id: UserId,
        since: DateTime<Utc>,
        now: DateTime<Utc>,
    ) -> Result<u32, Err> {
        self.activity
            .count_author_moderations_since(group_id, author_id, since, now)
            .await
    }

    async fn record_group_message(
        &self,
        group_id: MessengerGroupId,
        timestamp: DateTime<Utc>,
        ttl: Duration,
    ) -> Result<(), Err> {
        self.activity
            .record_group_message(group_id, timestamp, ttl)
            .await
    }

    async fn count_group_messages_since(
        &self,
        group_id: MessengerGroupId,
        since: DateTime<Utc>,
        now: DateTime<Utc>,
    ) -> Result<u32, Err> {
        self.activity
            .count_group_messages_since(group_id, since, now)
            .await
    }

    async fn record_group_characters(
        &self,
        group_id: MessengerGroupId,
        timestamp: DateTime<Utc>,
        character_count: u32,
        ttl: Duration,
    ) -> Result<(), Err> {
        self.activity
            .record_group_characters(group_id, timestamp, character_count, ttl)
            .await
    }

    async fn sum_group_characters_since(
        &self,
        group_id: MessengerGroupId,
        since: DateTime<Utc>,
        now: DateTime<Utc>,
    ) -> Result<u32, Err> {
        self.activity
            .sum_group_characters_since(group_id, since, now)
            .await
    }

    async fn record_group_lines(
        &self,
        group_id: MessengerGroupId,
        timestamp: DateTime<Utc>,
        line_count: u32,
        ttl: Duration,
    ) -> Result<(), Err> {
        self.activity
            .record_group_lines(group_id, timestamp, line_count, ttl)
            .await
    }

    async fn sum_group_lines_since(
        &self,
        group_id: MessengerGroupId,
        since: DateTime<Utc>,
        now: DateTime<Utc>,
    ) -> Result<u32, Err> {
        self.activity
            .sum_group_lines_since(group_id, since, now)
            .await
    }

    async fn remember_message(
        &self,
        group_id: MessengerGroupId,
        message: RecentGroupMessage,
        keep: u32,
    ) -> Result<(), Err> {
        self.activity
            .remember_message(
                group_id,
                moderator_to_activity::recent_group_message_to_activity(message),
                keep,
            )
            .await
    }

    async fn remember_edit(
        &self,
        group_id: MessengerGroupId,
        message: RecentGroupMessage,
    ) -> Result<(), Err> {
        self.activity
            .remember_edit(
                group_id,
                moderator_to_activity::recent_group_message_to_activity(message),
            )
            .await
    }

    async fn forget_message(
        &self,
        group_id: MessengerGroupId,
        message_id: MessageId,
    ) -> Result<(), Err> {
        self.activity.forget_message(group_id, message_id).await
    }

    async fn messages_before(
        &self,
        group_id: MessengerGroupId,
        message_id: MessageId,
        count: u32,
        now: DateTime<Utc>,
    ) -> Result<Vec<RecentGroupMessage>, Err> {
        self.activity
            .messages_before(group_id, message_id, count, now)
            .await
            .map(activity_to_moderator::recent_group_message_list_to_moderator)
    }

    async fn classify(
        &self,
        api_key: String,
        text: String,
        retry: ApiRetry,
    ) -> Result<OpenAiModerationResult, Err> {
        self.ai
            .classify(api_key, text, moderator_to_ai::api_retry_to_ai(retry))
            .await
            .map(ai_to_moderator::open_ai_moderation_result_to_moderator)
    }

    async fn verify_openai_key(&self, api_key: String) -> KeyCheck {
        ai_to_moderator::key_check_to_moderator(self.ai.verify_openai_key(api_key).await)
    }

    #[allow(clippy::too_many_arguments)]
    async fn matches_instruction(
        &self,
        api_key: String,
        model: String,
        instruction: String,
        author_name: String,
        text: String,
        context: Vec<InstructionContextMessage>,
        retry: ApiRetry,
    ) -> Result<OpenRouterInstructionVerdict, Err> {
        self.ai
            .matches_instruction(
                api_key,
                model,
                instruction,
                author_name,
                text,
                moderator_to_ai::instruction_context_message_list_to_ai(context),
                moderator_to_ai::api_retry_to_ai(retry),
            )
            .await
            .map(ai_to_moderator::open_router_instruction_verdict_to_moderator)
    }

    async fn verify_openrouter_model(&self, api_key: String, model: String) -> KeyCheck {
        ai_to_moderator::key_check_to_moderator(
            self.ai.verify_openrouter_model(api_key, model).await,
        )
    }
}
