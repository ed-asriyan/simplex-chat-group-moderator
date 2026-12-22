//! `ContainsImage`: what the message carries besides its text.

#[cfg(test)]
mod tests;

use super::{Condition, ConditionContext, ConditionOn};
use crate::model::{Err, GroupMessage};
use crate::model::MessageAttachment;
use async_trait::async_trait;
use crate::ports::ContainsImage;

impl Condition for ContainsImage {
    fn normalize_and_validate(&mut self) -> Result<(), Err> {
        Ok(())
    }

    fn describe(&self) -> String {
        "contains an image".into()
    }
}

#[async_trait]
impl ConditionOn<GroupMessage> for ContainsImage {
    async fn should_moderate(&self, ctx: &ConditionContext<'_, GroupMessage>) -> Result<Option<String>, Err> {
        Ok(carries(ctx.subject.attachment))
    }
}

/// Whether the message carries an image. A message has at most one attachment.
fn carries(attachment: Option<MessageAttachment>) -> Option<String> {
    (attachment == Some(MessageAttachment::Image)).then(|| "contains an image".to_string())
}
