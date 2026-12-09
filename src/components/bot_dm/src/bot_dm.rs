//! The component: the use case on one `Outbound`, behind one `Inbound`.

use std::sync::Arc;

use async_trait::async_trait;

use crate::application::BotDmApplication;
use crate::model::{
    BotDmReceiver, Err, GroupSummary, ModerationNotificationReceiver, ModerationReport, UserId,
};
use crate::out::Out;
use crate::ports::{Event, Inbound, Outbound};

pub struct BotDm(BotDmApplication);

impl BotDm {
    pub fn new<O: Outbound + 'static>(out: O, webeditor_base_url: String) -> Self {
        let out = Arc::new(Out(Arc::new(out)));
        BotDm(BotDmApplication::new(out.clone(), out, webeditor_base_url))
    }
}

#[async_trait]
impl Inbound for BotDm {
    async fn handle_event(&self, event: Event) -> Result<(), Err> {
        match event {
            Event::Message { user_id, message } => self.0.handle_dm(user_id, &message).await,
            Event::GroupInvitation {
                user_id,
                invitation,
            } => self.0.handle_group_invitation(user_id, &invitation).await,
        }
    }

    async fn send_moderation_notification(
        &self,
        owner_id: UserId,
        group: GroupSummary,
        report: ModerationReport,
    ) -> Result<(), Err> {
        self.0
            .send_moderation_notification(owner_id, &group, &report)
            .await
    }
}
