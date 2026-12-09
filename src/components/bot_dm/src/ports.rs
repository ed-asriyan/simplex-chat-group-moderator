//! `bot_dm`'s boundary: `Inbound`, what a person writes to the bot in a direct
//! chat and what the moderator tells an owner, and `Outbound`, what it needs
//! from outside: the direct chat itself, and the moderator, for an owner's
//! groups and their configuration.

use async_trait::async_trait;

pub use crate::model::{
    Err, GroupId, GroupInvitation, GroupSummary, KickAuthor, Message, MessengerGroup,
    ModerateMessage, ModerationAction, ModerationReport, RuleReason, SendMemberMessage,
    SetAuthorObserver, TriggerEvent, UserId,
};

/// What happened in a person's direct chat with the bot.
#[derive(Debug)]
pub enum Event {
    /// The person wrote to the bot. [US-A*, US-B4, US-C*]
    Message { user_id: UserId, message: Message },
    /// The person invited the bot to a group. [US-B1, US-B2, US-B3]
    GroupInvitation {
        user_id: UserId,
        invitation: GroupInvitation,
    },
}

#[async_trait]
pub trait Inbound: Send + Sync {
    /// Answers the person.
    async fn handle_event(&self, event: Event) -> Result<(), Err>;

    /// Tells the owner what the rules of their group matched, and what was or
    /// would have been done about it. [US-D2, US-D4, US-D6]
    async fn send_moderation_notification(
        &self,
        owner_id: UserId,
        group: GroupSummary,
        report: ModerationReport,
    ) -> Result<(), Err>;
}

#[async_trait]
pub trait Outbound: Send + Sync {
    async fn send_dm(&self, user_id: UserId, text: String) -> Result<(), Err>;

    /// Joins `group` and registers it to `owner_id`.
    async fn try_join_group(
        &self,
        owner_id: UserId,
        group: MessengerGroup,
    ) -> Result<GroupSummary, Err>;
    async fn get_groups(&self, owner_id: UserId) -> Result<Vec<GroupSummary>, Err>;
    /// The group's configuration, as the editor link carries it.
    async fn get_config_json(&self, owner_id: UserId, group_id: GroupId) -> Result<String, Err>;
    /// Saves the configuration the editor link carried, or refuses it with
    /// what is wrong, in the owner's words.
    async fn set_config_json(
        &self,
        owner_id: UserId,
        group_id: GroupId,
        json: String,
    ) -> Result<(), Err>;
}
