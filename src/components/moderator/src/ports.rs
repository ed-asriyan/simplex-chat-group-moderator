//! `moderator`'s boundary: `Inbound`, what it does for the groups it is in and
//! their owners, and `Outbound`, what it needs from outside, with the value
//! types they exchange. A group is named two ways: by the messenger's id
//! (`MessengerGroupId`), which the messenger and the events use, and by the
//! bot's own (`GroupId`), which an owner's editor link carries.

use std::time::Duration;

use async_trait::async_trait;
use chrono::{DateTime, Utc};

pub use crate::model::types::{
    ApiRetry, CategoryTrigger, Err, Group, GroupId, GroupMemberRole, GroupMessage,
    InstructionContextMessage, KeyCheck, MemberJoin, MessageAttachment, MessageId, MessengerGroup,
    MessengerGroupId, ModerationReport, OpenAiCategory, OpenAiCategoryTriggers,
    OpenAiModerationResult, OpenRouterInstructionVerdict, RecentGroupMessage, RuleReason,
    ScheduledMemberRestore, TriggerEvent, UserId,
};
pub use crate::rules::actions::*;
pub use crate::rules::conditions::*;
pub use crate::rules::{ModerationAction, ModerationCondition, RuleDraft, Trigger};

/// What happened in a group the bot is in.
#[derive(Clone, Debug)]
pub enum GroupEvent {
    /// A member posted a message, or edited one. [US-D1, US-D8]
    MessagePosted(GroupMessage),
    /// A member joined. [US-D6]
    MemberJoined(MemberJoin),
    /// The bot was removed from the group, or the group was deleted: what the
    /// bot keeps about it is dropped. [US-B6]
    RemovedFromGroup { group_id: MessengerGroupId },
}

/// A group as its owner knows it: the bot's id for it, and its name.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GroupSummary {
    pub id: GroupId,
    pub name: String,
}

#[async_trait]
pub trait Inbound: Send + Sync {
    /// Checks a message or a join against the group's rules and carries out
    /// what they call for, or forgets a group the bot was removed from.
    async fn handle_group_event(&self, event: GroupEvent) -> Result<(), Err>;

    /// Makes the members whose observer time is up members again. [US-F2c]
    async fn run_due_restores(&self, now: DateTime<Utc>) -> Result<(), Err>;

    /// Joins a group its owner invited the bot to, and registers it to them.
    /// [US-B1, US-B3]
    async fn try_join_group(
        &self,
        owner_id: UserId,
        group: MessengerGroup,
    ) -> Result<GroupSummary, Err>;

    /// The groups `owner_id` owns. [US-B4]
    async fn get_groups(&self, owner_id: UserId) -> Result<Vec<GroupSummary>, Err>;

    /// The group's configuration, as the editor link carries it: the rules
    /// JSON. Refused to anyone but the group's owner. [US-B4]
    async fn get_config_json(&self, owner_id: UserId, group_id: GroupId) -> Result<String, Err>;

    /// Checks the rules JSON an owner sent and saves it, or refuses it with
    /// what is wrong, in the owner's words; refused to anyone but the group's
    /// owner. [US-C1, US-C2, US-C3, US-C4]
    async fn set_config_json(
        &self,
        owner_id: UserId,
        group_id: GroupId,
        json: String,
    ) -> Result<(), Err>;
}

#[async_trait]
pub trait Outbound: Send + Sync {
    // ---- the owner [US-D2] ----

    async fn notify_moderation(
        &self,
        owner_id: UserId,
        group: GroupSummary,
        report: ModerationReport,
    ) -> Result<(), Err>;

    // ---- the group, in the messenger ----

    async fn delete_message(
        &self,
        group_id: MessengerGroupId,
        message_id: MessageId,
    ) -> Result<(), Err>;
    async fn kick_member(
        &self,
        group_id: MessengerGroupId,
        member_id: UserId,
        delete_all_messages: bool,
    ) -> Result<(), Err>;
    /// A message in the member's support chat with the group's moderators.
    async fn send_member_message(
        &self,
        group_id: MessengerGroupId,
        member_id: UserId,
        text: String,
    ) -> Result<(), Err>;
    async fn set_member_role(
        &self,
        group_id: MessengerGroupId,
        member_id: UserId,
        role: GroupMemberRole,
    ) -> Result<(), Err>;
    async fn join_group(&self, group_id: MessengerGroupId) -> Result<MessengerGroupId, Err>;

    // ---- the groups, their owners and their rules ----

    /// Registers the group to its owner, or names it anew; the group's own id.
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
    /// The group's rules, as they were saved, in their order.
    async fn get_group_rules(&self, group_id: GroupId) -> Result<Vec<RuleDraft>, Err>;
    async fn get_group_rules_by_messenger_id(
        &self,
        messenger_group_id: MessengerGroupId,
    ) -> Result<Vec<RuleDraft>, Err>;
    /// Replaces the group's rules with `rules`, in their order.
    async fn set_group_rules(&self, group_id: GroupId, rules: Vec<RuleDraft>) -> Result<(), Err>;
    async fn delete_group_data(&self, messenger_group_id: MessengerGroupId) -> Result<(), Err>;

    // ---- the members the bot owes a restore to [US-F2c] ----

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
    /// Drops a restore, unless it was rescheduled past `execute_at` meanwhile.
    async fn delete_restore(&self, id: i64, execute_at: DateTime<Utc>) -> Result<(), Err>;

    // ---- what the members and the groups did lately, each kept for `ttl` ----

    async fn record_author_message(
        &self,
        group_id: MessengerGroupId,
        author_id: UserId,
        timestamp: DateTime<Utc>,
        ttl: Duration,
    ) -> Result<(), Err>;
    async fn count_author_messages_since(
        &self,
        group_id: MessengerGroupId,
        author_id: UserId,
        since: DateTime<Utc>,
        now: DateTime<Utc>,
    ) -> Result<u32, Err>;
    async fn record_author_characters(
        &self,
        group_id: MessengerGroupId,
        author_id: UserId,
        timestamp: DateTime<Utc>,
        character_count: u32,
        ttl: Duration,
    ) -> Result<(), Err>;
    async fn sum_author_characters_since(
        &self,
        group_id: MessengerGroupId,
        author_id: UserId,
        since: DateTime<Utc>,
        now: DateTime<Utc>,
    ) -> Result<u32, Err>;
    async fn record_author_lines(
        &self,
        group_id: MessengerGroupId,
        author_id: UserId,
        timestamp: DateTime<Utc>,
        line_count: u32,
        ttl: Duration,
    ) -> Result<(), Err>;
    async fn sum_author_lines_since(
        &self,
        group_id: MessengerGroupId,
        author_id: UserId,
        since: DateTime<Utc>,
        now: DateTime<Utc>,
    ) -> Result<u32, Err>;
    async fn record_author_moderation(
        &self,
        group_id: MessengerGroupId,
        author_id: UserId,
        timestamp: DateTime<Utc>,
        ttl: Duration,
    ) -> Result<(), Err>;
    async fn count_author_moderations_since(
        &self,
        group_id: MessengerGroupId,
        author_id: UserId,
        since: DateTime<Utc>,
        now: DateTime<Utc>,
    ) -> Result<u32, Err>;
    async fn record_group_message(
        &self,
        group_id: MessengerGroupId,
        timestamp: DateTime<Utc>,
        ttl: Duration,
    ) -> Result<(), Err>;
    async fn count_group_messages_since(
        &self,
        group_id: MessengerGroupId,
        since: DateTime<Utc>,
        now: DateTime<Utc>,
    ) -> Result<u32, Err>;
    async fn record_group_characters(
        &self,
        group_id: MessengerGroupId,
        timestamp: DateTime<Utc>,
        character_count: u32,
        ttl: Duration,
    ) -> Result<(), Err>;
    async fn sum_group_characters_since(
        &self,
        group_id: MessengerGroupId,
        since: DateTime<Utc>,
        now: DateTime<Utc>,
    ) -> Result<u32, Err>;
    async fn record_group_lines(
        &self,
        group_id: MessengerGroupId,
        timestamp: DateTime<Utc>,
        line_count: u32,
        ttl: Duration,
    ) -> Result<(), Err>;
    async fn sum_group_lines_since(
        &self,
        group_id: MessengerGroupId,
        since: DateTime<Utc>,
        now: DateTime<Utc>,
    ) -> Result<u32, Err>;

    // ---- the group's latest messages, for an instruction to read [US-E26e] ----

    /// Keeps `message`, and at most `keep` of the group's latest messages.
    async fn remember_message(
        &self,
        group_id: MessengerGroupId,
        message: RecentGroupMessage,
        keep: u32,
    ) -> Result<(), Err>;
    async fn remember_edit(
        &self,
        group_id: MessengerGroupId,
        message: RecentGroupMessage,
    ) -> Result<(), Err>;
    async fn forget_message(
        &self,
        group_id: MessengerGroupId,
        message_id: MessageId,
    ) -> Result<(), Err>;
    /// Up to `count` of the messages posted before `message_id`, oldest first.
    async fn messages_before(
        &self,
        group_id: MessengerGroupId,
        message_id: MessageId,
        count: u32,
        now: DateTime<Utc>,
    ) -> Result<Vec<RecentGroupMessage>, Err>;

    // ---- the AI providers, with the owner's own keys [US-E25b, US-E26b, US-C4] ----

    async fn classify(
        &self,
        api_key: String,
        text: String,
        retry: ApiRetry,
    ) -> Result<OpenAiModerationResult, Err>;
    async fn verify_openai_key(&self, api_key: String) -> KeyCheck;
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
    ) -> Result<OpenRouterInstructionVerdict, Err>;
    async fn verify_openrouter_model(&self, api_key: String, model: String) -> KeyCheck;
}
