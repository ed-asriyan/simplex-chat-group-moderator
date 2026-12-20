//! `AuthorHitsLineRateLimit`: the author has been busier than the owner allows.

mod filter;

#[cfg(test)]
mod tests;

use super::{Condition, ConditionContext, Needs, ConditionOn};
use crate::model::{Err, GroupMessage};
use async_trait::async_trait;
use crate::ports::AuthorHitsLineRateLimit;

impl Condition for AuthorHitsLineRateLimit {
    fn normalize_and_validate(&mut self) -> Result<(), Err> {
        Ok(())
    }

    fn describe(&self) -> String {
        format!(
            "author sent at least {} lines in {} min",
            self.line_count, self.time_window_minutes
        )
    }
    fn needs(&self) -> Needs {
        Needs::author_lines(self.time_window_minutes, self.chars_per_line)
    }
}

#[async_trait]
impl ConditionOn<GroupMessage> for AuthorHitsLineRateLimit {
    async fn should_moderate(&self, ctx: &ConditionContext<'_, GroupMessage>) -> Result<Option<String>, Err> {
        // The wrap width is not read here: it did its work when the message was
        // counted into the window.
        filter::check(
            ctx.ports.line_activity_repo,
            &ctx.subject.group.id,
            &ctx.subject.author_id,
            self.line_count,
            self.time_window_minutes,
            ctx.subject.timestamp,
        )
        .await
    }
}
