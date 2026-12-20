pub use crate::ports::{
    Err, GroupId, GroupInvitation, GroupSummary, KickAuthor, Message, MessengerGroup,
    ModerationAction, ModerationReport, RuleReason, SetAuthorObserver, TriggerEvent, UserId,
};
use async_trait::async_trait;
use std::error::Error;

pub type JoinError = Box<dyn Error + Send + Sync>;

/// Inbound port: entry point for direct messages addressed to the bot.
#[async_trait]
pub trait BotDmReceiver: Send + Sync {
    async fn handle_dm(&self, user_id: UserId, message: &Message) -> Result<(), Err>;

    async fn handle_group_invitation(
        &self,
        user_id: UserId,
        invitation: &GroupInvitation,
    ) -> Result<(), Err>;
}

/// Outbound port: send direct messages back to a user.
#[async_trait]
pub trait BotMessenger: Send + Sync {
    async fn send_dm(&self, user_id: &UserId, text: &str) -> Result<(), Err>;
}

/// Inbound port: deliver a notification to a group owner of the moderation
/// actions the bot carried out in their group, and of those it would have
/// carried out (US-D2, US-D4, US-D6).
#[async_trait]
pub trait ModerationNotificationReceiver: Send + Sync {
    async fn send_moderation_notification(
        &self,
        user_id: UserId,
        group: &GroupSummary,
        notification: &ModerationReport,
    ) -> Result<(), Err>;
}

/// Outbound port: group lifecycle operations the bot triggers from DMs.
#[async_trait]
pub trait GroupOperations: Send + Sync {
    /// Attempt to join the group identified by the given invitation
    async fn try_join_group(
        &self,
        user_id: UserId,
        group: &MessengerGroup,
    ) -> Result<GroupSummary, JoinError>;

    /// The groups the user owns, each with its current name, which the
    /// editor link carries (US-B4).
    async fn get_groups(&self, user_id: UserId) -> Result<Vec<GroupSummary>, Err>;

    /// Replace the group's whole configuration — its rules, each with its
    /// switches — with the one in `json` (US-C1).
    async fn set_config_json(
        &self,
        user_id: UserId,
        group_id: GroupId,
        json: &str,
    ) -> Result<(), Err>;

    /// The group's whole configuration as JSON, its rules that are off
    /// included (US-B4).
    async fn get_config_json(&self, user_id: UserId, group_id: GroupId) -> Result<String, Err>;
}
