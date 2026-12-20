//! `GroupHitsLineRateLimit`: the whole group has been busier than the owner allows.

mod filter;

#[cfg(test)]
mod tests;

use super::{Condition, ConditionContext, Needs, ConditionOn};
use crate::model::{Err, GroupMessage};
use crate::rules::common::{checks, rate_limit};
use async_trait::async_trait;
use crate::ports::GroupHitsLineRateLimit;

impl Condition for GroupHitsLineRateLimit {
    fn normalize_and_validate(&mut self) -> Result<(), Err> {
        // Unlike their author counterparts, which predate this check and read 0
        // as "disabled", these never had a disabled state to keep.
        checks::check_nonzero(
            self.line_count,
            "'Group Hits Line Rate Limit' needs at least 1 line",
        )?;
        rate_limit::check_window(self.time_window_minutes, "Group Hits Line Rate Limit")
    }

    fn describe(&self) -> String {
        format!(
            "group received at least {} lines in {} min",
            self.line_count, self.time_window_minutes
        )
    }
    fn needs(&self) -> Needs {
        Needs::group_lines(self.time_window_minutes, self.chars_per_line)
    }
}

#[async_trait]
impl ConditionOn<GroupMessage> for GroupHitsLineRateLimit {
    async fn should_moderate(&self, ctx: &ConditionContext<'_, GroupMessage>) -> Result<Option<String>, Err> {
        filter::check(
            ctx.ports.group_line_activity_repo,
            &ctx.subject.group.id,
            self.line_count,
            self.time_window_minutes,
            ctx.subject.timestamp,
        )
        .await
    }
}
