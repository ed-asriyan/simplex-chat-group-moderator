//! The world the use-case tests play in: `moderator` made by
//! `moderator::new` on one fake `Outbound`, which is assembled from fakes of
//! each thing the moderator needs — the group, the owner, the rules, the
//! activity, the AI providers — so a test fakes only what it is about. The
//! traits below are those things, as the tests fake them.

use std::collections::{HashMap, VecDeque};
use std::hash::Hash;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use async_trait::async_trait;
use chrono::{DateTime, Utc};
use moderator::ports::{
    ApiRetry, Err, Group, GroupEvent, GroupId, GroupMemberRole, GroupMessage, GroupSummary,
    Inbound, InstructionContextMessage, KeyCheck, MemberJoin, MessageId, MessengerGroup,
    MessengerGroupId, ModerationAction, ModerationCondition, ModerationReport,
    OpenAiModerationResult, OpenRouterInstructionVerdict, Outbound, RecentGroupMessage, RuleDraft,
    ScheduledMemberRestore, Trigger, UserId,
};
use serde::{Deserialize, Serialize};

/// A group's configuration as the editor link carries it.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GroupConfig {
    pub rules: Vec<RuleDraft>,
}

/// Outbound port: notify a group owner of what the matched rules with
/// *Notifications* on called for — carried out by those with *Actions* on,
/// only reported for those with them off. Called once per message or join, and
/// never when no matched rule has *Notifications* on (US-D3).
#[async_trait]
pub trait ModerationNotifier: Send + Sync {
    /// A member's message matched (US-D2, US-D4), or someone who joined did
    /// (US-D6), as `report.event` says.
    async fn notify_moderation(
        &self,
        user_id: UserId,
        group: &Group,
        report: &ModerationReport,
    ) -> Result<(), Err>;
}

/// Outbound port: actions the moderator performs in a group.
#[async_trait]
pub trait GroupModerator: Send + Sync {
    async fn delete_message(&self, group_id: &GroupId, message_id: &MessageId) -> Result<(), Err>;

    async fn kick_member(
        &self,
        group_id: &GroupId,
        user_id: &UserId,
        delete_all_messages: bool,
    ) -> Result<(), Err>;

    /// Sends the member `text` in the group's chat with admins, which only they
    /// and the group's admins see (US-F6). An error means it did not reach
    /// them — the group's chat with admins is off, or they are gone.
    async fn send_member_message(
        &self,
        group_id: &GroupId,
        user_id: &UserId,
        text: &str,
    ) -> Result<(), Err>;

    async fn set_member_role(
        &self,
        group_id: &GroupId,
        user_id: &UserId,
        role: GroupMemberRole,
    ) -> Result<(), Err>;

    async fn join_group(
        &self,
        messenger_group_id: MessengerGroupId,
    ) -> Result<MessengerGroupId, Err>;
}

/// Outbound port: persistence for the member restores the bot still owes.
///
/// Plain storage: when a restore replaces, cancels or completes another one is
/// decided by the use cases, not here.
#[async_trait]
pub trait MemberRestoreRepository: Send + Sync {
    /// Stores the restore due for this member, replacing the one already stored
    /// for them, if any.
    async fn save(
        &self,
        messenger_group_id: &MessengerGroupId,
        member_id: &UserId,
        execute_at: DateTime<Utc>,
    ) -> Result<(), Err>;

    async fn delete_for_member(
        &self,
        messenger_group_id: &MessengerGroupId,
        member_id: &UserId,
    ) -> Result<(), Err>;

    async fn list_due(&self, now: DateTime<Utc>) -> Result<Vec<ScheduledMemberRestore>, Err>;

    /// Removes the restore only while it still carries `execute_at`. `save`
    /// reuses a member's row, so the deadline is what tells a restore apart from
    /// the one that replaced it.
    async fn delete(&self, id: i64, execute_at: DateTime<Utc>) -> Result<(), Err>;
}

/// Outbound port: persistence for moderator state.
#[async_trait]
pub trait ModerationRepository: Send + Sync {
    /// Register a new group, with no rules, and return the generated
    /// `group_id` (US-B1).
    async fn save_owner(
        &self,
        messenger_group_id: &MessengerGroupId,
        name: &str,
        owner_id: &UserId,
    ) -> Result<GroupId, Err>;

    async fn get_owner_by_messenger_id(
        &self,
        messenger_group_id: &MessengerGroupId,
    ) -> Result<Option<UserId>, Err>;

    async fn get_groups_by_owner_id(&self, owner_id: &UserId) -> Result<Vec<Group>, Err>;

    async fn get_owner_by_id(&self, group_id: &GroupId) -> Result<Option<UserId>, Err>;

    async fn set_group_name(
        &self,
        messenger_group_id: &MessengerGroupId,
        name: &str,
    ) -> Result<(), Err>;

    /// The group's rules, each with its switches. The group must be registered.
    async fn get_group_config(&self, group_id: &GroupId) -> Result<GroupConfig, Err>;

    async fn get_group_rules_by_messenger_id(
        &self,
        messenger_group_id: &MessengerGroupId,
    ) -> Result<Vec<RuleDraft>, Err>;

    /// Replace the group's rules, each with its switches, in one transaction.
    async fn set_group_config(&self, group_id: &GroupId, config: &GroupConfig) -> Result<(), Err>;

    async fn delete_group_data(&self, messenger_group_id: &MessengerGroupId) -> Result<(), Err>;

    async fn get_group_by_messenger_id(
        &self,
        messenger_group_id: &MessengerGroupId,
    ) -> Result<Option<Group>, Err>;
}

/// Outbound port: persistence for user activity and rate limit state.
#[async_trait]
pub trait UserMessageActivityRepository: Send + Sync {
    async fn record_message(
        &self,
        group_id: &MessengerGroupId,
        user_id: &UserId,
        timestamp: DateTime<Utc>,
        ttl: Duration,
    ) -> Result<(), Err>;

    async fn count_messages_since(
        &self,
        group_id: &MessengerGroupId,
        user_id: &UserId,
        since: DateTime<Utc>,
        now: DateTime<Utc>,
    ) -> Result<u32, Err>;
}

/// Outbound port: persistence for how much a user wrote and the character rate
/// limit state.
///
/// Separate from [`UserMessageActivityRepository`] because it answers a
/// different question about the same traffic: not how often a member posts, but
/// how much they write. A group that configures only one of the two pays for
/// only one.
#[async_trait]
pub trait UserCharacterActivityRepository: Send + Sync {
    async fn record_characters(
        &self,
        group_id: &MessengerGroupId,
        user_id: &UserId,
        timestamp: DateTime<Utc>,
        character_count: u32,
        ttl: Duration,
    ) -> Result<(), Err>;

    async fn sum_characters_since(
        &self,
        group_id: &MessengerGroupId,
        user_id: &UserId,
        since: DateTime<Utc>,
        now: DateTime<Utc>,
    ) -> Result<u32, Err>;
}

/// Outbound port: persistence for how many lines a user took up on screen and
/// the line rate limit state.
///
/// Lines are counted by the caller, with the wrap width configured at the time
/// the message arrived; this port only keeps the sum over the window. A message
/// already counted is never recounted, so changing the width affects new
/// messages only.
#[async_trait]
pub trait UserLineActivityRepository: Send + Sync {
    async fn record_lines(
        &self,
        group_id: &MessengerGroupId,
        user_id: &UserId,
        timestamp: DateTime<Utc>,
        line_count: u32,
        ttl: Duration,
    ) -> Result<(), Err>;

    async fn sum_lines_since(
        &self,
        group_id: &MessengerGroupId,
        user_id: &UserId,
        since: DateTime<Utc>,
        now: DateTime<Utc>,
    ) -> Result<u32, Err>;
}

/// Outbound port: how many messages a whole group received recently, from all
/// its members together — the group-wide counterpart of
/// [`UserMessageActivityRepository`].
///
/// A storage of its own rather than a sum over the members' counters: those
/// are kept only while some rule limits authors, and for that rule's window,
/// not this one's.
#[async_trait]
pub trait GroupMessageActivityRepository: Send + Sync {
    async fn record_message(
        &self,
        group_id: &MessengerGroupId,
        timestamp: DateTime<Utc>,
        ttl: Duration,
    ) -> Result<(), Err>;

    async fn count_messages_since(
        &self,
        group_id: &MessengerGroupId,
        since: DateTime<Utc>,
        now: DateTime<Utc>,
    ) -> Result<u32, Err>;
}

/// Outbound port: how many characters a whole group's members wrote recently,
/// all together — the group-wide counterpart of
/// [`UserCharacterActivityRepository`].
#[async_trait]
pub trait GroupCharacterActivityRepository: Send + Sync {
    async fn record_characters(
        &self,
        group_id: &MessengerGroupId,
        timestamp: DateTime<Utc>,
        character_count: u32,
        ttl: Duration,
    ) -> Result<(), Err>;

    async fn sum_characters_since(
        &self,
        group_id: &MessengerGroupId,
        since: DateTime<Utc>,
        now: DateTime<Utc>,
    ) -> Result<u32, Err>;
}

/// Outbound port: how many lines a whole group's messages took on screen
/// recently — the group-wide counterpart of [`UserLineActivityRepository`].
/// Lines are counted by the caller, with the width the group-wide conditions
/// configured when the message arrived.
#[async_trait]
pub trait GroupLineActivityRepository: Send + Sync {
    async fn record_lines(
        &self,
        group_id: &MessengerGroupId,
        timestamp: DateTime<Utc>,
        line_count: u32,
        ttl: Duration,
    ) -> Result<(), Err>;

    async fn sum_lines_since(
        &self,
        group_id: &MessengerGroupId,
        since: DateTime<Utc>,
        now: DateTime<Utc>,
    ) -> Result<u32, Err>;
}

/// Outbound port: persistence for user moderation activity (moderated messages history) and moderation rate limit state.
#[async_trait]
pub trait UserModerationActivityRepository: Send + Sync {
    async fn record_moderated_message(
        &self,
        group_id: &MessengerGroupId,
        user_id: &UserId,
        timestamp: DateTime<Utc>,
        ttl: Duration,
    ) -> Result<(), Err>;

    async fn count_moderated_messages_since(
        &self,
        group_id: &MessengerGroupId,
        user_id: &UserId,
        since: DateTime<Utc>,
        now: DateTime<Utc>,
    ) -> Result<u32, Err>;
}

/// Outbound port: a group's latest messages, kept for
/// `FlaggedByOpenRouterInstruction` to send along as context — the messenger
/// is not asked for its history.
///
/// Only messages still standing in the chat are kept: the caller records a
/// message once it has been moderated and was not deleted, and forgets an
/// edited one the bot deleted. `keep` is how many of a group's latest
/// messages the rules need right now; the adapter caps how long it keeps any.
#[async_trait]
pub trait GroupMessageHistoryRepository: Send + Sync {
    /// Keep `message` as the group's latest, dropping the oldest beyond `keep`.
    async fn record_message(
        &self,
        group_id: &MessengerGroupId,
        message: RecentGroupMessage,
        keep: u32,
    ) -> Result<(), Err>;

    /// Replace a kept message with its edit, in place. A message no longer
    /// kept stays forgotten.
    async fn record_edit(
        &self,
        group_id: &MessengerGroupId,
        message: RecentGroupMessage,
    ) -> Result<(), Err>;

    /// Forget a kept message: the bot deleted it from the chat.
    async fn forget_message(
        &self,
        group_id: &MessengerGroupId,
        message_id: &MessageId,
    ) -> Result<(), Err>;

    /// Up to `count` kept messages that came before `message_id`, oldest
    /// first — the latest `count` when `message_id` is not kept, which is the
    /// case for a new message, since it is recorded only once moderated.
    async fn messages_before(
        &self,
        group_id: &MessengerGroupId,
        message_id: &MessageId,
        count: u32,
        now: DateTime<Utc>,
    ) -> Result<Vec<RecentGroupMessage>, Err>;
}

/// Outbound port: what the moderator asks OpenAI, always with the owner's own
/// key: verdicts from the moderation model.
///
/// An `Err` from `classify` means there is no verdict — OpenAI was
/// unreachable, refused the key, rate limited it, or the request waited too
/// long — and callers treat it as "no match": a failing provider must not stop
/// the rest of moderation.
///
/// `verify` is asked when an owner saves rules.
#[async_trait]
pub trait OpenAi: Send + Sync {
    async fn classify(
        &self,
        api_key: &str,
        text: &str,
        retry: &ApiRetry,
    ) -> Result<OpenAiModerationResult, Err>;

    /// Whether a key can call the moderation endpoint.
    async fn verify(&self, api_key: &str) -> KeyCheck;
}

/// Outbound port: what the moderator asks OpenRouter, always with the owner's
/// own key: verdicts from a model following the owner's instruction.
///
/// An `Err` from `matches_instruction` means there is no verdict, exactly as
/// for [`OpenAi::classify`], and callers treat it as "no match".
///
/// `verify_model` is asked when an owner saves rules.
#[async_trait]
pub trait OpenRouter: Send + Sync {
    /// Whether `model`, given the owner's `instruction`, says `text`, written
    /// by `author_name`, is what the instruction describes, and why. `context`
    /// is the group's earlier messages, oldest first, for the model to read but
    /// not judge.
    async fn matches_instruction(
        &self,
        api_key: &str,
        model: &str,
        instruction: &str,
        author_name: &str,
        text: &str,
        context: &[InstructionContextMessage],
        retry: &ApiRetry,
    ) -> Result<OpenRouterInstructionVerdict, Err>;

    /// Whether a key can have `model` answer — a real request, a few tokens
    /// long, so it also proves the account has credits.
    async fn verify_model(&self, api_key: &str, model: &str) -> KeyCheck;
}

/// The moderator's `Outbound`, each function passed to the part it is about.
pub struct Parts {
    pub repository: Arc<dyn ModerationRepository>,
    pub group_moderator: Arc<dyn GroupModerator>,
    pub notifier: Arc<dyn ModerationNotifier>,
    pub author_messages: Arc<dyn UserMessageActivityRepository>,
    pub author_characters: Arc<dyn UserCharacterActivityRepository>,
    pub author_lines: Arc<dyn UserLineActivityRepository>,
    pub author_moderations: Arc<dyn UserModerationActivityRepository>,
    pub group_messages: Arc<dyn GroupMessageActivityRepository>,
    pub group_characters: Arc<dyn GroupCharacterActivityRepository>,
    pub group_lines: Arc<dyn GroupLineActivityRepository>,
    pub history: Arc<dyn GroupMessageHistoryRepository>,
    pub restores: Arc<dyn MemberRestoreRepository>,
    pub openai: Arc<dyn OpenAi>,
    pub openrouter: Arc<dyn OpenRouter>,
}

#[async_trait]
impl Outbound for Parts {
    async fn notify_moderation(
        &self,
        owner_id: UserId,
        group: GroupSummary,
        report: ModerationReport,
    ) -> Result<(), Err> {
        let group = Group {
            id: group.id,
            owner_id,
            name: group.name,
        };
        self.notifier
            .notify_moderation(owner_id, &group, &report)
            .await
    }

    async fn delete_message(
        &self,
        group_id: MessengerGroupId,
        message_id: MessageId,
    ) -> Result<(), Err> {
        self.group_moderator
            .delete_message(&group_id, &message_id)
            .await
    }

    async fn kick_member(
        &self,
        group_id: MessengerGroupId,
        member_id: UserId,
        delete_all_messages: bool,
    ) -> Result<(), Err> {
        self.group_moderator
            .kick_member(&group_id, &member_id, delete_all_messages)
            .await
    }

    async fn send_member_message(
        &self,
        group_id: MessengerGroupId,
        member_id: UserId,
        text: String,
    ) -> Result<(), Err> {
        self.group_moderator
            .send_member_message(&group_id, &member_id, &text)
            .await
    }

    async fn set_member_role(
        &self,
        group_id: MessengerGroupId,
        member_id: UserId,
        role: GroupMemberRole,
    ) -> Result<(), Err> {
        self.group_moderator
            .set_member_role(&group_id, &member_id, role)
            .await
    }

    async fn join_group(&self, group_id: MessengerGroupId) -> Result<MessengerGroupId, Err> {
        self.group_moderator.join_group(group_id).await
    }

    async fn save_owner(
        &self,
        messenger_group_id: MessengerGroupId,
        name: String,
        owner_id: UserId,
    ) -> Result<GroupId, Err> {
        self.repository
            .save_owner(&messenger_group_id, &name, &owner_id)
            .await
    }

    async fn get_owner_by_messenger_id(
        &self,
        messenger_group_id: MessengerGroupId,
    ) -> Result<Option<UserId>, Err> {
        self.repository
            .get_owner_by_messenger_id(&messenger_group_id)
            .await
    }

    async fn get_groups_by_owner_id(&self, owner_id: UserId) -> Result<Vec<Group>, Err> {
        self.repository.get_groups_by_owner_id(&owner_id).await
    }

    async fn get_owner_by_id(&self, group_id: GroupId) -> Result<Option<UserId>, Err> {
        self.repository.get_owner_by_id(&group_id).await
    }

    async fn set_group_name(
        &self,
        messenger_group_id: MessengerGroupId,
        name: String,
    ) -> Result<(), Err> {
        self.repository
            .set_group_name(&messenger_group_id, &name)
            .await
    }

    async fn get_group_by_messenger_id(
        &self,
        messenger_group_id: MessengerGroupId,
    ) -> Result<Option<Group>, Err> {
        self.repository
            .get_group_by_messenger_id(&messenger_group_id)
            .await
    }

    async fn get_group_rules(&self, group_id: GroupId) -> Result<Vec<RuleDraft>, Err> {
        Ok(self.repository.get_group_config(&group_id).await?.rules)
    }

    async fn get_group_rules_by_messenger_id(
        &self,
        messenger_group_id: MessengerGroupId,
    ) -> Result<Vec<RuleDraft>, Err> {
        self.repository
            .get_group_rules_by_messenger_id(&messenger_group_id)
            .await
    }

    async fn set_group_rules(&self, group_id: GroupId, rules: Vec<RuleDraft>) -> Result<(), Err> {
        self.repository
            .set_group_config(&group_id, &GroupConfig { rules })
            .await
    }

    async fn delete_group_data(&self, messenger_group_id: MessengerGroupId) -> Result<(), Err> {
        self.repository.delete_group_data(&messenger_group_id).await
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

    async fn record_author_message(
        &self,
        group_id: MessengerGroupId,
        author_id: UserId,
        timestamp: DateTime<Utc>,
        ttl: Duration,
    ) -> Result<(), Err> {
        self.author_messages
            .record_message(&group_id, &author_id, timestamp, ttl)
            .await
    }

    async fn count_author_messages_since(
        &self,
        group_id: MessengerGroupId,
        author_id: UserId,
        since: DateTime<Utc>,
        now: DateTime<Utc>,
    ) -> Result<u32, Err> {
        self.author_messages
            .count_messages_since(&group_id, &author_id, since, now)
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
        self.author_characters
            .record_characters(&group_id, &author_id, timestamp, character_count, ttl)
            .await
    }

    async fn sum_author_characters_since(
        &self,
        group_id: MessengerGroupId,
        author_id: UserId,
        since: DateTime<Utc>,
        now: DateTime<Utc>,
    ) -> Result<u32, Err> {
        self.author_characters
            .sum_characters_since(&group_id, &author_id, since, now)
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
        self.author_lines
            .record_lines(&group_id, &author_id, timestamp, line_count, ttl)
            .await
    }

    async fn sum_author_lines_since(
        &self,
        group_id: MessengerGroupId,
        author_id: UserId,
        since: DateTime<Utc>,
        now: DateTime<Utc>,
    ) -> Result<u32, Err> {
        self.author_lines
            .sum_lines_since(&group_id, &author_id, since, now)
            .await
    }

    async fn record_author_moderation(
        &self,
        group_id: MessengerGroupId,
        author_id: UserId,
        timestamp: DateTime<Utc>,
        ttl: Duration,
    ) -> Result<(), Err> {
        self.author_moderations
            .record_moderated_message(&group_id, &author_id, timestamp, ttl)
            .await
    }

    async fn count_author_moderations_since(
        &self,
        group_id: MessengerGroupId,
        author_id: UserId,
        since: DateTime<Utc>,
        now: DateTime<Utc>,
    ) -> Result<u32, Err> {
        self.author_moderations
            .count_moderated_messages_since(&group_id, &author_id, since, now)
            .await
    }

    async fn record_group_message(
        &self,
        group_id: MessengerGroupId,
        timestamp: DateTime<Utc>,
        ttl: Duration,
    ) -> Result<(), Err> {
        self.group_messages
            .record_message(&group_id, timestamp, ttl)
            .await
    }

    async fn count_group_messages_since(
        &self,
        group_id: MessengerGroupId,
        since: DateTime<Utc>,
        now: DateTime<Utc>,
    ) -> Result<u32, Err> {
        self.group_messages
            .count_messages_since(&group_id, since, now)
            .await
    }

    async fn record_group_characters(
        &self,
        group_id: MessengerGroupId,
        timestamp: DateTime<Utc>,
        character_count: u32,
        ttl: Duration,
    ) -> Result<(), Err> {
        self.group_characters
            .record_characters(&group_id, timestamp, character_count, ttl)
            .await
    }

    async fn sum_group_characters_since(
        &self,
        group_id: MessengerGroupId,
        since: DateTime<Utc>,
        now: DateTime<Utc>,
    ) -> Result<u32, Err> {
        self.group_characters
            .sum_characters_since(&group_id, since, now)
            .await
    }

    async fn record_group_lines(
        &self,
        group_id: MessengerGroupId,
        timestamp: DateTime<Utc>,
        line_count: u32,
        ttl: Duration,
    ) -> Result<(), Err> {
        self.group_lines
            .record_lines(&group_id, timestamp, line_count, ttl)
            .await
    }

    async fn sum_group_lines_since(
        &self,
        group_id: MessengerGroupId,
        since: DateTime<Utc>,
        now: DateTime<Utc>,
    ) -> Result<u32, Err> {
        self.group_lines
            .sum_lines_since(&group_id, since, now)
            .await
    }

    async fn remember_message(
        &self,
        group_id: MessengerGroupId,
        message: RecentGroupMessage,
        keep: u32,
    ) -> Result<(), Err> {
        self.history.record_message(&group_id, message, keep).await
    }

    async fn remember_edit(
        &self,
        group_id: MessengerGroupId,
        message: RecentGroupMessage,
    ) -> Result<(), Err> {
        self.history.record_edit(&group_id, message).await
    }

    async fn forget_message(
        &self,
        group_id: MessengerGroupId,
        message_id: MessageId,
    ) -> Result<(), Err> {
        self.history.forget_message(&group_id, &message_id).await
    }

    async fn messages_before(
        &self,
        group_id: MessengerGroupId,
        message_id: MessageId,
        count: u32,
        now: DateTime<Utc>,
    ) -> Result<Vec<RecentGroupMessage>, Err> {
        self.history
            .messages_before(&group_id, &message_id, count, now)
            .await
    }

    async fn classify(
        &self,
        api_key: String,
        text: String,
        retry: ApiRetry,
    ) -> Result<OpenAiModerationResult, Err> {
        self.openai.classify(&api_key, &text, &retry).await
    }

    async fn verify_openai_key(&self, api_key: String) -> KeyCheck {
        self.openai.verify(&api_key).await
    }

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
        self.openrouter
            .matches_instruction(
                &api_key,
                &model,
                &instruction,
                &author_name,
                &text,
                &context,
                &retry,
            )
            .await
    }

    async fn verify_openrouter_model(&self, api_key: String, model: String) -> KeyCheck {
        self.openrouter.verify_model(&api_key, &model).await
    }
}

/// A part a use case is not given: the `moderator` is one component, so a
/// test of one of its use cases still hands it everything, and what that use
/// case never asks for answers as if empty.
pub struct Nothing;

#[async_trait]
impl ModerationNotifier for Nothing {
    async fn notify_moderation(
        &self,
        _: UserId,
        _: &Group,
        _: &ModerationReport,
    ) -> Result<(), Err> {
        Ok(())
    }
}

#[async_trait]
impl MemberRestoreRepository for Nothing {
    async fn save(&self, _: &MessengerGroupId, _: &UserId, _: DateTime<Utc>) -> Result<(), Err> {
        Ok(())
    }
    async fn delete_for_member(&self, _: &MessengerGroupId, _: &UserId) -> Result<(), Err> {
        Ok(())
    }
    async fn list_due(&self, _: DateTime<Utc>) -> Result<Vec<ScheduledMemberRestore>, Err> {
        Ok(vec![])
    }
    async fn delete(&self, _: i64, _: DateTime<Utc>) -> Result<(), Err> {
        Ok(())
    }
}

#[async_trait]
impl ModerationRepository for Nothing {
    async fn save_owner(&self, _: &MessengerGroupId, _: &str, _: &UserId) -> Result<GroupId, Err> {
        Err("no groups in this test".into())
    }
    async fn get_owner_by_messenger_id(&self, _: &MessengerGroupId) -> Result<Option<UserId>, Err> {
        Ok(None)
    }
    async fn get_groups_by_owner_id(&self, _: &UserId) -> Result<Vec<Group>, Err> {
        Ok(vec![])
    }
    async fn get_owner_by_id(&self, _: &GroupId) -> Result<Option<UserId>, Err> {
        Ok(None)
    }
    async fn set_group_name(&self, _: &MessengerGroupId, _: &str) -> Result<(), Err> {
        Ok(())
    }
    async fn get_group_config(&self, _: &GroupId) -> Result<GroupConfig, Err> {
        Ok(GroupConfig { rules: vec![] })
    }
    async fn get_group_rules_by_messenger_id(
        &self,
        _: &MessengerGroupId,
    ) -> Result<Vec<RuleDraft>, Err> {
        Ok(vec![])
    }
    async fn set_group_config(&self, _: &GroupId, _: &GroupConfig) -> Result<(), Err> {
        Ok(())
    }
    async fn delete_group_data(&self, _: &MessengerGroupId) -> Result<(), Err> {
        Ok(())
    }
    async fn get_group_by_messenger_id(&self, _: &MessengerGroupId) -> Result<Option<Group>, Err> {
        Ok(None)
    }
}

/// The moderator, for the tests of its moderation: what it does when a member
/// posts or joins. The parts are in the order of the moderator's `Outbound`.
pub struct MessageModerationApplication(Box<dyn Inbound>);

impl MessageModerationApplication {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        repository: Arc<dyn ModerationRepository>,
        group_moderator: Arc<dyn GroupModerator>,
        notifier: Arc<dyn ModerationNotifier>,
        author_messages: Arc<dyn UserMessageActivityRepository>,
        author_characters: Arc<dyn UserCharacterActivityRepository>,
        author_lines: Arc<dyn UserLineActivityRepository>,
        author_moderations: Arc<dyn UserModerationActivityRepository>,
        group_messages: Arc<dyn GroupMessageActivityRepository>,
        group_characters: Arc<dyn GroupCharacterActivityRepository>,
        group_lines: Arc<dyn GroupLineActivityRepository>,
        history: Arc<dyn GroupMessageHistoryRepository>,
        restores: Arc<dyn MemberRestoreRepository>,
        openai: Arc<dyn OpenAi>,
        openrouter: Arc<dyn OpenRouter>,
    ) -> Self {
        Self(Box::new(moderator::new(Parts {
            repository,
            group_moderator,
            notifier,
            author_messages,
            author_characters,
            author_lines,
            author_moderations,
            group_messages,
            group_characters,
            group_lines,
            history,
            restores,
            openai,
            openrouter,
        })))
    }

    pub async fn process_group_message(&self, message: GroupMessage) -> Result<(), Err> {
        self.0
            .handle_group_event(GroupEvent::MessagePosted(message))
            .await
    }

    pub async fn process_member_join(&self, join: MemberJoin) -> Result<(), Err> {
        self.0
            .handle_group_event(GroupEvent::MemberJoined(join))
            .await
    }
}

/// The moderator, for the tests of its groups: joining one, and an owner's
/// configuration, read and saved through the editor link's JSON.
pub struct GroupAdministrationApplication(Box<dyn Inbound>);

impl GroupAdministrationApplication {
    pub fn new(
        repository: Arc<dyn ModerationRepository>,
        group_moderator: Arc<dyn GroupModerator>,
        openai: Arc<dyn OpenAi>,
        openrouter: Arc<dyn OpenRouter>,
    ) -> Self {
        Self(Box::new(moderator::new(Parts {
            repository,
            group_moderator,
            openai,
            openrouter,
            ..idle()
        })))
    }

    pub async fn try_join_group(
        &self,
        owner_id: UserId,
        group: &MessengerGroup,
    ) -> Result<GroupSummary, Err> {
        self.0.try_join_group(owner_id, group.clone()).await
    }

    pub async fn get_groups(&self, owner_id: UserId) -> Result<Vec<GroupSummary>, Err> {
        self.0.get_groups(owner_id).await
    }

    pub async fn get_group_config(
        &self,
        owner_id: UserId,
        group_id: GroupId,
    ) -> Result<GroupConfig, Err> {
        let json = self.0.get_config_json(owner_id, group_id).await?;
        Ok(serde_json::from_str(&json)?)
    }

    pub async fn set_group_config(
        &self,
        owner_id: UserId,
        group_id: GroupId,
        config: GroupConfig,
    ) -> Result<(), Err> {
        let json = serde_json::to_string(&config)?;
        self.0.set_config_json(owner_id, group_id, json).await
    }

    pub async fn remove_group(&self, messenger_group_id: MessengerGroupId) -> Result<(), Err> {
        self.0
            .handle_group_event(GroupEvent::RemovedFromGroup {
                group_id: messenger_group_id,
            })
            .await
    }
}

/// The moderator, for the tests of the restores it owes.
pub struct MemberRestoreApplication(Box<dyn Inbound>);

impl MemberRestoreApplication {
    pub fn new(
        restores: Arc<dyn MemberRestoreRepository>,
        group_moderator: Arc<dyn GroupModerator>,
    ) -> Self {
        Self(Box::new(moderator::new(Parts {
            restores,
            group_moderator,
            ..idle()
        })))
    }

    pub async fn run_due_restores(&self, now: DateTime<Utc>) -> Result<(), Err> {
        self.0.run_due_restores(now).await
    }
}

/// Parts that hold nothing and are asked nothing: what a use case under test
/// does not use.
fn idle() -> Parts {
    Parts {
        repository: Arc::new(Nothing),
        group_moderator: Arc::new(MockGroupModerator::default()),
        notifier: Arc::new(Nothing),
        author_messages: Arc::new(FakeUserMessageActivity::new()),
        author_characters: Arc::new(FakeUserCharacterActivity::new()),
        author_lines: Arc::new(FakeUserLineActivity::new()),
        author_moderations: Arc::new(FakeUserModerationActivity::new()),
        group_messages: Arc::new(FakeGroupMessageActivity::new()),
        group_characters: Arc::new(FakeGroupCharacterActivity::new()),
        group_lines: Arc::new(FakeGroupLineActivity::new()),
        history: Arc::new(FakeGroupMessageHistory::new()),
        restores: Arc::new(Nothing),
        openai: Arc::new(NoAi),
        openrouter: Arc::new(NoAi),
    }
}

/// The AI providers of a test that asks none: being asked is the bug.
pub struct NoAi;

#[async_trait]
impl OpenAi for NoAi {
    async fn classify(
        &self,
        _: &str,
        _: &str,
        _: &ApiRetry,
    ) -> Result<OpenAiModerationResult, Err> {
        panic!("OpenAI was asked in a test that gives it no answer")
    }

    async fn verify(&self, _: &str) -> KeyCheck {
        panic!("OpenAI was asked in a test that gives it no answer")
    }
}

#[async_trait]
impl OpenRouter for NoAi {
    async fn matches_instruction(
        &self,
        _: &str,
        _: &str,
        _: &str,
        _: &str,
        _: &str,
        _: &[InstructionContextMessage],
        _: &ApiRetry,
    ) -> Result<OpenRouterInstructionVerdict, Err> {
        panic!("OpenRouter was asked in a test that gives it no answer")
    }

    async fn verify_model(&self, _: &str, _: &str) -> KeyCheck {
        panic!("OpenRouter was asked in a test that gives it no answer")
    }
}

// ---- rules, as an owner writes them ----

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

/// A rule for when someone joins, on, with no name; no `condition` matches
/// everyone who joins.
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

/// `rule` with a name and, if `on` is false, turned off: both its switches.
pub fn named(mut rule: RuleDraft, name: &str, on: bool) -> RuleDraft {
    rule.name = Some(name.to_string());
    rule.enabled = on;
    rule.notify = on;
    rule
}

/// `rule` with its two switches set: its actions (`enabled`) and its
/// notifications (`notify`).
pub fn switched(mut rule: RuleDraft, enabled: bool, notify: bool) -> RuleDraft {
    rule.enabled = enabled;
    rule.notify = notify;
    rule
}

// ---- the activity and the latest messages, in memory ----

struct Entry {
    at: DateTime<Utc>,
    expires_at: DateTime<Utc>,
    amount: u32,
}

/// Amounts recorded under a key, each counted from `since` until its `ttl`
/// runs out.
pub struct Counter<K> {
    entries: Mutex<HashMap<K, Vec<Entry>>>,
}

impl<K> Default for Counter<K> {
    fn default() -> Self {
        Self {
            entries: Mutex::new(HashMap::new()),
        }
    }
}

impl<K: Eq + Hash> Counter<K> {
    pub fn new() -> Self {
        Self::default()
    }

    fn add(&self, key: K, at: DateTime<Utc>, amount: u32, ttl: Duration) -> Result<(), Err> {
        let expires_at = at + chrono::Duration::from_std(ttl)?;
        self.entries
            .lock()
            .map_err(|e| e.to_string())?
            .entry(key)
            .or_default()
            .push(Entry {
                at,
                expires_at,
                amount,
            });
        Ok(())
    }

    fn total(&self, key: &K, since: DateTime<Utc>, now: DateTime<Utc>) -> Result<u32, Err> {
        Ok(self
            .entries
            .lock()
            .map_err(|e| e.to_string())?
            .get(key)
            .map(|entries| {
                entries
                    .iter()
                    .filter(|entry| entry.at >= since && entry.expires_at > now)
                    .map(|entry| entry.amount)
                    .sum()
            })
            .unwrap_or(0))
    }
}

pub type FakeUserMessageActivity = Counter<(MessengerGroupId, UserId)>;
pub type FakeUserCharacterActivity = Counter<(MessengerGroupId, UserId)>;
pub type FakeUserLineActivity = Counter<(MessengerGroupId, UserId)>;
pub type FakeUserModerationActivity = Counter<(MessengerGroupId, UserId)>;
pub type FakeGroupMessageActivity = Counter<MessengerGroupId>;
pub type FakeGroupCharacterActivity = Counter<MessengerGroupId>;
pub type FakeGroupLineActivity = Counter<MessengerGroupId>;

#[async_trait]
impl UserMessageActivityRepository for Counter<(MessengerGroupId, UserId)> {
    async fn record_message(
        &self,
        group_id: &MessengerGroupId,
        user_id: &UserId,
        timestamp: DateTime<Utc>,
        ttl: Duration,
    ) -> Result<(), Err> {
        self.add((*group_id, *user_id), timestamp, 1, ttl)
    }

    async fn count_messages_since(
        &self,
        group_id: &MessengerGroupId,
        user_id: &UserId,
        since: DateTime<Utc>,
        now: DateTime<Utc>,
    ) -> Result<u32, Err> {
        self.total(&(*group_id, *user_id), since, now)
    }
}

#[async_trait]
impl UserCharacterActivityRepository for Counter<(MessengerGroupId, UserId)> {
    async fn record_characters(
        &self,
        group_id: &MessengerGroupId,
        user_id: &UserId,
        timestamp: DateTime<Utc>,
        character_count: u32,
        ttl: Duration,
    ) -> Result<(), Err> {
        self.add((*group_id, *user_id), timestamp, character_count, ttl)
    }

    async fn sum_characters_since(
        &self,
        group_id: &MessengerGroupId,
        user_id: &UserId,
        since: DateTime<Utc>,
        now: DateTime<Utc>,
    ) -> Result<u32, Err> {
        self.total(&(*group_id, *user_id), since, now)
    }
}

#[async_trait]
impl UserLineActivityRepository for Counter<(MessengerGroupId, UserId)> {
    async fn record_lines(
        &self,
        group_id: &MessengerGroupId,
        user_id: &UserId,
        timestamp: DateTime<Utc>,
        line_count: u32,
        ttl: Duration,
    ) -> Result<(), Err> {
        self.add((*group_id, *user_id), timestamp, line_count, ttl)
    }

    async fn sum_lines_since(
        &self,
        group_id: &MessengerGroupId,
        user_id: &UserId,
        since: DateTime<Utc>,
        now: DateTime<Utc>,
    ) -> Result<u32, Err> {
        self.total(&(*group_id, *user_id), since, now)
    }
}

#[async_trait]
impl UserModerationActivityRepository for Counter<(MessengerGroupId, UserId)> {
    async fn record_moderated_message(
        &self,
        group_id: &MessengerGroupId,
        user_id: &UserId,
        timestamp: DateTime<Utc>,
        ttl: Duration,
    ) -> Result<(), Err> {
        self.add((*group_id, *user_id), timestamp, 1, ttl)
    }

    async fn count_moderated_messages_since(
        &self,
        group_id: &MessengerGroupId,
        user_id: &UserId,
        since: DateTime<Utc>,
        now: DateTime<Utc>,
    ) -> Result<u32, Err> {
        self.total(&(*group_id, *user_id), since, now)
    }
}

#[async_trait]
impl GroupMessageActivityRepository for Counter<MessengerGroupId> {
    async fn record_message(
        &self,
        group_id: &MessengerGroupId,
        timestamp: DateTime<Utc>,
        ttl: Duration,
    ) -> Result<(), Err> {
        self.add(*group_id, timestamp, 1, ttl)
    }

    async fn count_messages_since(
        &self,
        group_id: &MessengerGroupId,
        since: DateTime<Utc>,
        now: DateTime<Utc>,
    ) -> Result<u32, Err> {
        self.total(group_id, since, now)
    }
}

#[async_trait]
impl GroupCharacterActivityRepository for Counter<MessengerGroupId> {
    async fn record_characters(
        &self,
        group_id: &MessengerGroupId,
        timestamp: DateTime<Utc>,
        character_count: u32,
        ttl: Duration,
    ) -> Result<(), Err> {
        self.add(*group_id, timestamp, character_count, ttl)
    }

    async fn sum_characters_since(
        &self,
        group_id: &MessengerGroupId,
        since: DateTime<Utc>,
        now: DateTime<Utc>,
    ) -> Result<u32, Err> {
        self.total(group_id, since, now)
    }
}

#[async_trait]
impl GroupLineActivityRepository for Counter<MessengerGroupId> {
    async fn record_lines(
        &self,
        group_id: &MessengerGroupId,
        timestamp: DateTime<Utc>,
        line_count: u32,
        ttl: Duration,
    ) -> Result<(), Err> {
        self.add(*group_id, timestamp, line_count, ttl)
    }

    async fn sum_lines_since(
        &self,
        group_id: &MessengerGroupId,
        since: DateTime<Utc>,
        now: DateTime<Utc>,
    ) -> Result<u32, Err> {
        self.total(group_id, since, now)
    }
}

/// How long a kept message is read as context.
const RETENTION: chrono::Duration = chrono::Duration::hours(24);

fn expired(message: &RecentGroupMessage, now: DateTime<Utc>) -> bool {
    now - message.timestamp >= RETENTION
}

/// Each group's latest messages, at most as many as the last `keep` asked for.
#[derive(Default)]
pub struct FakeGroupMessageHistory {
    groups: Mutex<HashMap<MessengerGroupId, VecDeque<RecentGroupMessage>>>,
}

impl FakeGroupMessageHistory {
    pub fn new() -> Self {
        Self::default()
    }

    /// How many groups have a message kept.
    pub fn active_group_count(&self) -> usize {
        self.groups
            .lock()
            .map(|groups| groups.values().filter(|kept| !kept.is_empty()).count())
            .unwrap_or_default()
    }
}

#[async_trait]
impl GroupMessageHistoryRepository for FakeGroupMessageHistory {
    async fn record_message(
        &self,
        group_id: &MessengerGroupId,
        message: RecentGroupMessage,
        keep: u32,
    ) -> Result<(), Err> {
        let mut groups = self.groups.lock().map_err(|e| e.to_string())?;
        let messages = groups.entry(*group_id).or_default();
        let now = message.timestamp;
        messages.retain(|kept| !expired(kept, now));
        messages.push_back(message);
        while messages.len() > keep as usize {
            messages.pop_front();
        }
        Ok(())
    }

    async fn record_edit(
        &self,
        group_id: &MessengerGroupId,
        message: RecentGroupMessage,
    ) -> Result<(), Err> {
        let mut groups = self.groups.lock().map_err(|e| e.to_string())?;
        if let Some(kept) = groups.get_mut(group_id).and_then(|messages| {
            messages
                .iter_mut()
                .find(|kept| kept.message_id == message.message_id)
        }) {
            *kept = message;
        }
        Ok(())
    }

    async fn forget_message(
        &self,
        group_id: &MessengerGroupId,
        message_id: &MessageId,
    ) -> Result<(), Err> {
        let mut groups = self.groups.lock().map_err(|e| e.to_string())?;
        if let Some(messages) = groups.get_mut(group_id) {
            messages.retain(|kept| kept.message_id != *message_id);
        }
        Ok(())
    }

    async fn messages_before(
        &self,
        group_id: &MessengerGroupId,
        message_id: &MessageId,
        count: u32,
        now: DateTime<Utc>,
    ) -> Result<Vec<RecentGroupMessage>, Err> {
        let groups = self.groups.lock().map_err(|e| e.to_string())?;
        let Some(messages) = groups.get(group_id) else {
            return Ok(Vec::new());
        };
        let end = messages
            .iter()
            .position(|kept| kept.message_id == *message_id)
            .unwrap_or(messages.len());
        let earlier: Vec<&RecentGroupMessage> = messages
            .range(..end)
            .filter(|kept| !expired(kept, now))
            .collect();
        let skip = earlier.len().saturating_sub(count as usize);
        Ok(earlier.into_iter().skip(skip).cloned().collect())
    }
}

// ---- the group, the rules and the restores ----

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PortCall {
    SetObserver(GroupId, UserId),
    DeleteMessage(GroupId, MessageId),
    KickMember(GroupId, UserId),
    SendMemberMessage(GroupId, UserId, String),
    NotifyAction(UserId, GroupId, Vec<ModerationAction>),
}

#[derive(Default)]
pub struct MockGroupModerator {
    pub deleted_messages: Arc<Mutex<Vec<(GroupId, MessageId)>>>,
    pub kicked_members: Arc<Mutex<Vec<(GroupId, UserId)>>>,
    pub observer_members: Arc<Mutex<Vec<(GroupId, UserId)>>>,
    pub restored_members: Arc<Mutex<Vec<(GroupId, UserId)>>>,
    pub call_log: Arc<Mutex<Vec<PortCall>>>,
    pub fail_role_change: bool,
    /// Every message sent to a member, in the group's chat with admins.
    pub sent_member_messages: Arc<Mutex<Vec<(GroupId, UserId, String)>>>,
    /// Whether a message to a member cannot be delivered.
    pub fail_member_message: bool,
}

#[async_trait]
impl GroupModerator for MockGroupModerator {
    async fn delete_message(&self, group_id: &GroupId, message_id: &MessageId) -> Result<(), Err> {
        self.deleted_messages
            .lock()
            .unwrap()
            .push((*group_id, *message_id));
        self.call_log
            .lock()
            .unwrap()
            .push(PortCall::DeleteMessage(*group_id, *message_id));
        Ok(())
    }

    async fn kick_member(
        &self,
        group_id: &GroupId,
        user_id: &UserId,
        _delete_all_messages: bool,
    ) -> Result<(), Err> {
        self.kicked_members
            .lock()
            .unwrap()
            .push((*group_id, *user_id));
        self.call_log
            .lock()
            .unwrap()
            .push(PortCall::KickMember(*group_id, *user_id));
        Ok(())
    }

    async fn send_member_message(
        &self,
        group_id: &GroupId,
        user_id: &UserId,
        text: &str,
    ) -> Result<(), Err> {
        // Written down even when it does not reach the member: the call was made.
        self.sent_member_messages
            .lock()
            .unwrap()
            .push((*group_id, *user_id, text.to_owned()));
        self.call_log
            .lock()
            .unwrap()
            .push(PortCall::SendMemberMessage(
                *group_id,
                *user_id,
                text.to_owned(),
            ));
        if self.fail_member_message {
            return Err("the message did not reach the member".into());
        }
        Ok(())
    }

    async fn set_member_role(
        &self,
        group_id: &GroupId,
        user_id: &UserId,
        role: GroupMemberRole,
    ) -> Result<(), Err> {
        if self.fail_role_change {
            return Err("role change failed".into());
        }
        match role {
            GroupMemberRole::Observer => {
                self.observer_members
                    .lock()
                    .unwrap()
                    .push((*group_id, *user_id));
                self.call_log
                    .lock()
                    .unwrap()
                    .push(PortCall::SetObserver(*group_id, *user_id));
            }
            GroupMemberRole::Member => {
                self.restored_members
                    .lock()
                    .unwrap()
                    .push((*group_id, *user_id));
            }
        }
        Ok(())
    }

    async fn join_group(
        &self,
        messenger_group_id: MessengerGroupId,
    ) -> Result<MessengerGroupId, Err> {
        Ok(messenger_group_id)
    }
}

pub struct MockModerationRepository {
    pub group: Option<Group>,
    pub rules: Vec<RuleDraft>,
}

#[async_trait]
impl ModerationRepository for MockModerationRepository {
    async fn save_owner(
        &self,
        _m_gid: &MessengerGroupId,
        _name: &str,
        _owner_id: &UserId,
    ) -> Result<GroupId, Err> {
        Ok(1)
    }
    async fn get_owner_by_messenger_id(
        &self,
        _m_gid: &MessengerGroupId,
    ) -> Result<Option<UserId>, Err> {
        Ok(self.group.as_ref().map(|g| g.owner_id))
    }
    async fn get_groups_by_owner_id(&self, _owner_id: &UserId) -> Result<Vec<Group>, Err> {
        Ok(self.group.clone().into_iter().collect())
    }
    async fn get_owner_by_id(&self, _group_id: &GroupId) -> Result<Option<UserId>, Err> {
        Ok(self.group.as_ref().map(|g| g.owner_id))
    }
    async fn set_group_name(&self, _m_gid: &MessengerGroupId, _name: &str) -> Result<(), Err> {
        Ok(())
    }
    async fn get_group_config(&self, _group_id: &GroupId) -> Result<GroupConfig, Err> {
        Ok(GroupConfig {
            rules: self.rules.clone(),
        })
    }
    async fn get_group_rules_by_messenger_id(
        &self,
        _m_gid: &MessengerGroupId,
    ) -> Result<Vec<RuleDraft>, Err> {
        Ok(self.rules.clone())
    }
    async fn set_group_config(
        &self,
        _group_id: &GroupId,
        _config: &GroupConfig,
    ) -> Result<(), Err> {
        Ok(())
    }
    async fn delete_group_data(&self, _m_gid: &MessengerGroupId) -> Result<(), Err> {
        Ok(())
    }
    async fn get_group_by_messenger_id(
        &self,
        _m_gid: &MessengerGroupId,
    ) -> Result<Option<Group>, Err> {
        Ok(self.group.clone())
    }
}

#[derive(Default)]
pub struct MockMemberRestoreRepository {
    pub saved: Arc<Mutex<Vec<(MessengerGroupId, UserId, DateTime<Utc>)>>>,
    pub cancelled: Arc<Mutex<Vec<(MessengerGroupId, UserId)>>>,
    pub due: Arc<Mutex<Vec<ScheduledMemberRestore>>>,
    pub deleted: Arc<Mutex<Vec<i64>>>,
    pub fail_writes: bool,
}

#[async_trait]
impl MemberRestoreRepository for MockMemberRestoreRepository {
    async fn save(
        &self,
        messenger_group_id: &MessengerGroupId,
        member_id: &UserId,
        execute_at: DateTime<Utc>,
    ) -> Result<(), Err> {
        self.saved
            .lock()
            .unwrap()
            .push((*messenger_group_id, *member_id, execute_at));
        self.write_result()
    }

    async fn delete_for_member(
        &self,
        messenger_group_id: &MessengerGroupId,
        member_id: &UserId,
    ) -> Result<(), Err> {
        self.cancelled
            .lock()
            .unwrap()
            .push((*messenger_group_id, *member_id));
        self.write_result()
    }

    async fn list_due(&self, now: DateTime<Utc>) -> Result<Vec<ScheduledMemberRestore>, Err> {
        Ok(self
            .due
            .lock()
            .unwrap()
            .iter()
            .filter(|r| r.execute_at <= now)
            .cloned()
            .collect())
    }

    async fn delete(&self, id: i64, execute_at: DateTime<Utc>) -> Result<(), Err> {
        self.deleted.lock().unwrap().push(id);
        self.due
            .lock()
            .unwrap()
            .retain(|r| r.id != id || r.execute_at != execute_at);
        self.write_result()
    }
}

impl MockMemberRestoreRepository {
    fn write_result(&self) -> Result<(), Err> {
        if self.fail_writes {
            return Err("restore bookkeeping failed".into());
        }
        Ok(())
    }
}
