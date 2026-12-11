//! SimpleX as the bot's messenger: sends through the driver, and hands its
//! events out as the direct chats' and the groups'. They wait in one queue, in
//! the order they came, and a take hands out only the events of its kind at
//! the head of the queue: an owner's new rules never reach the bot before a
//! join that came first, nor a join before them. A person
//! who connects is a `/start`, since SimpleX has no such command [US-A1]; a
//! person who deletes the chat is only logged.

use std::collections::VecDeque;

use async_trait::async_trait;
use futures::FutureExt as _;
use futures::StreamExt as _;
use futures::stream::{BoxStream, Fuse};
use tokio::sync::Mutex;

use crate::driver::{MemberRole, SimplexDriver, SimplexEvent};
use crate::ports::{
    Config, DirectEvent, Err, GroupEvent, GroupInvitation, GroupMemberRole, GroupMessage, Inbound,
    MemberJoin, Message, MessageId, MessengerGroup, MessengerGroupId, UserId,
};

enum Queued {
    Direct(DirectEvent),
    Group(GroupEvent),
}

#[derive(Default)]
struct Queues {
    events: VecDeque<Queued>,
    ended: bool,
}

impl Queues {
    fn direct(&mut self, event: DirectEvent) {
        self.events.push_back(Queued::Direct(event));
    }

    fn group(&mut self, event: GroupEvent) {
        self.events.push_back(Queued::Group(event));
    }

    fn ended(&self) -> Result<(), Err> {
        if self.ended && self.events.is_empty() {
            return Err("SimpleX's event stream ended".into());
        }
        Ok(())
    }

    /// The direct chats' events at the head of the queue.
    fn take_direct(&mut self) -> Result<Vec<DirectEvent>, Err> {
        self.ended()?;
        let mut taken = Vec::new();
        while let Some(Queued::Direct(_)) = self.events.front() {
            if let Some(Queued::Direct(event)) = self.events.pop_front() {
                taken.push(event);
            }
        }
        Ok(taken)
    }

    /// The groups' events at the head of the queue.
    fn take_group(&mut self) -> Result<Vec<GroupEvent>, Err> {
        self.ended()?;
        let mut taken = Vec::new();
        while let Some(Queued::Group(_)) = self.events.front() {
            if let Some(Queued::Group(event)) = self.events.pop_front() {
                taken.push(event);
            }
        }
        Ok(taken)
    }
}

pub struct SimplexAdapter {
    driver: SimplexDriver,
    events: Mutex<Fuse<BoxStream<'static, SimplexEvent>>>,
    queues: Mutex<Queues>,
}

impl SimplexAdapter {
    /// Connects to the SimpleX CLI, sets the bot's profile and logs its
    /// address, which is how a person finds the bot.
    pub async fn new(config: Config) -> Result<Self, Err> {
        let (driver, events) = SimplexDriver::new(config)
            .await
            .map_err(|e| -> Err { e.to_string().into() })?;
        let address = driver
            .get_or_create_bot_address()
            .await
            .map_err(|e| -> Err { e.to_string().into() })?;
        println!("Bot address: {address}");
        Ok(Self {
            driver,
            events: Mutex::new(events.boxed().fuse()),
            queues: Mutex::new(Queues::default()),
        })
    }

    /// Moves every event that came into the queue.
    async fn sort(&self) -> tokio::sync::MutexGuard<'_, Queues> {
        let mut events = self.events.lock().await;
        let mut queues = self.queues.lock().await;
        loop {
            match events.next().now_or_never() {
                Some(Some(event)) => match event {
                    SimplexEvent::Message {
                        user_id,
                        text,
                        reply_message_text,
                    } => queues.direct(DirectEvent::Message {
                        user_id,
                        message: Message {
                            text,
                            reply_to_message: reply_message_text,
                        },
                    }),
                    SimplexEvent::Connected { user_id } => queues.direct(DirectEvent::Message {
                        user_id,
                        message: Message {
                            text: "/start".to_string(),
                            reply_to_message: None,
                        },
                    }),
                    SimplexEvent::Disconnected { user_id } => {
                        log::info!("user disconnected: {user_id}");
                    }
                    SimplexEvent::GroupInvitation {
                        user_id,
                        group_id,
                        group_name,
                        is_moderator_or_higher,
                    } => queues.direct(DirectEvent::GroupInvitation {
                        user_id,
                        invitation: GroupInvitation {
                            group_id,
                            group_name,
                            is_moderator_or_higher,
                        },
                    }),
                    SimplexEvent::GroupMessage {
                        group_id,
                        group_name,
                        author_id,
                        author_name,
                        author_full_name,
                        message_id,
                        timestamp,
                        text,
                        attachment,
                        author_joined_at,
                        is_edit,
                    } => queues.group(GroupEvent::MessagePosted(GroupMessage {
                        group: MessengerGroup {
                            id: group_id,
                            name: group_name,
                        },
                        message_id,
                        author_id,
                        author_name,
                        author_full_name,
                        text,
                        attachment,
                        timestamp,
                        author_joined_at,
                        is_edit,
                    })),
                    SimplexEvent::MemberJoined {
                        group_id,
                        group_name,
                        member_id,
                        display_name,
                        full_name,
                        timestamp,
                    } => queues.group(GroupEvent::MemberJoined(MemberJoin {
                        group: MessengerGroup {
                            id: group_id,
                            name: group_name,
                        },
                        member_id,
                        display_name,
                        full_name,
                        timestamp,
                    })),
                    SimplexEvent::RemovedFromGroup { group_id } => {
                        queues.group(GroupEvent::RemovedFromGroup { group_id })
                    }
                },
                Some(None) => {
                    queues.ended = true;
                    return queues;
                }
                None => return queues,
            }
        }
    }
}

#[cfg(test)]
mod tests;

fn failed(e: impl std::fmt::Display) -> Err {
    e.to_string().into()
}

#[async_trait]
impl Inbound for SimplexAdapter {
    async fn take_direct_events(&self) -> Result<Vec<DirectEvent>, Err> {
        self.sort().await.take_direct()
    }

    async fn take_group_events(&self) -> Result<Vec<GroupEvent>, Err> {
        self.sort().await.take_group()
    }

    async fn send_dm(&self, user_id: UserId, text: String) -> Result<(), Err> {
        self.driver
            .send_message_text(user_id, text, None)
            .await
            .map_err(failed)?;
        Ok(())
    }

    async fn delete_message(
        &self,
        group_id: MessengerGroupId,
        message_id: MessageId,
    ) -> Result<(), Err> {
        self.driver
            .moderate_group_message(group_id, message_id)
            .await
            .map_err(failed)?;
        Ok(())
    }

    async fn kick_member(
        &self,
        group_id: MessengerGroupId,
        member_id: UserId,
        delete_all_messages: bool,
    ) -> Result<(), Err> {
        self.driver
            .kick_group_member(group_id, member_id, delete_all_messages)
            .await
            .map_err(failed)?;
        Ok(())
    }

    async fn send_member_message(
        &self,
        group_id: MessengerGroupId,
        member_id: UserId,
        text: String,
    ) -> Result<(), Err> {
        self.driver
            .send_group_member_message(group_id, member_id, &text)
            .await
            .map_err(|e| {
                log::warn!("a message to member {member_id} of group {group_id} was not sent: {e}");
                failed(e)
            })
    }

    async fn set_member_role(
        &self,
        group_id: MessengerGroupId,
        member_id: UserId,
        role: GroupMemberRole,
    ) -> Result<(), Err> {
        let role = match role {
            GroupMemberRole::Member => MemberRole::Member,
            GroupMemberRole::Observer => MemberRole::Observer,
        };
        self.driver
            .set_group_member_role(group_id, member_id, role)
            .await
            .map_err(failed)?;
        Ok(())
    }

    async fn join_group(&self, group_id: MessengerGroupId) -> Result<MessengerGroupId, Err> {
        self.driver.join_group(group_id).await.map_err(failed)?;
        Ok(group_id)
    }
}
