//! `simplex`'s boundary: the bot's SimpleX profile — its direct chats and the
//! groups it is in. Its events come in two kinds: what happens in a direct chat
//! with a person, and what happens in a group.

use std::error::Error;

use async_trait::async_trait;
use chrono::{DateTime, Utc};

pub type Err = Box<dyn Error + Send + Sync>;
pub type UserId = i64;
pub type MessageId = i64;
/// A group, by SimpleX's id for it.
pub type MessengerGroupId = i64;

/// The SimpleX CLI to connect to, and the bot's profile.
pub struct Config {
    pub simplex_uri: String,
    pub display_name: String,
    pub full_name: String,
    pub short_description: String,
}

/// What happened in a person's direct chat with the bot. A person who
/// connects sends `/start`. [US-A1]
#[derive(Debug)]
pub enum DirectEvent {
    Message {
        user_id: UserId,
        message: Message,
    },
    GroupInvitation {
        user_id: UserId,
        invitation: GroupInvitation,
    },
}

#[derive(Debug)]
pub struct Message {
    pub text: String,
    /// The text of the message this one replies to.
    pub reply_to_message: Option<String>,
}

#[derive(Debug)]
pub struct GroupInvitation {
    pub group_id: MessengerGroupId,
    pub group_name: String,
    /// Whether the bot is invited as a moderator, an admin or an owner.
    pub is_moderator_or_higher: bool,
}

/// What happened in a group the bot is in.
#[derive(Clone, Debug)]
pub enum GroupEvent {
    /// A member — not a moderator, an admin or an owner — posted a message,
    /// or edited one.
    MessagePosted(GroupMessage),
    /// A member or an observer joined.
    MemberJoined(MemberJoin),
    /// The bot was removed from the group, or the group was deleted.
    RemovedFromGroup { group_id: MessengerGroupId },
}

#[derive(Clone, Debug)]
pub struct MessengerGroup {
    pub id: MessengerGroupId,
    pub name: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MessageAttachment {
    Image,
    Video,
    Voice,
    File,
}

#[derive(Clone, Debug)]
pub struct GroupMessage {
    pub group: MessengerGroup,
    pub message_id: MessageId,
    pub author_id: UserId,
    pub author_name: String,
    pub author_full_name: String,
    pub text: String,
    pub attachment: Option<MessageAttachment>,
    pub timestamp: DateTime<Utc>,
    pub author_joined_at: Option<DateTime<Utc>>,
    pub is_edit: bool,
}

#[derive(Clone, Debug)]
pub struct MemberJoin {
    pub group: MessengerGroup,
    pub member_id: UserId,
    pub display_name: String,
    pub full_name: String,
    pub timestamp: DateTime<Utc>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GroupMemberRole {
    Member,
    Observer,
}

#[async_trait]
pub trait Inbound: Send + Sync {
    /// The direct chats' events waiting at the head of the events, in the
    /// order they came: none while a group's event came before them, so the
    /// two takes, called in turn, hand every event out in the order it came.
    /// Fails once SimpleX is gone and nothing is left.
    async fn take_direct_events(&self) -> Result<Vec<DirectEvent>, Err>;
    /// The groups' events waiting at the head of the events, in the order they
    /// came: none while a direct chat's event came before them. Fails once
    /// SimpleX is gone and nothing is left.
    async fn take_group_events(&self) -> Result<Vec<GroupEvent>, Err>;

    async fn send_dm(&self, user_id: UserId, text: String) -> Result<(), Err>;

    /// Deletes the message for every member, marked as moderated.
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
    /// A message in the member's chat with the group's admins.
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
    /// Accepts the invitation to the group.
    async fn join_group(&self, group_id: MessengerGroupId) -> Result<MessengerGroupId, Err>;
}
