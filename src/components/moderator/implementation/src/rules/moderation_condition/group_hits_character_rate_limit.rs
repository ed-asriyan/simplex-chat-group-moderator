//! `GroupHitsCharacterRateLimit`: the whole group has been busier than the owner allows.

mod filter;

#[cfg(test)]
mod tests;

use super::{Condition, ConditionContext, Needs, ConditionOn};
use crate::model::{Err, GroupMessage};
use crate::rules::common::{checks, rate_limit};
use async_trait::async_trait;
use crate::ports::GroupHitsCharacterRateLimit;

impl Condition for GroupHitsCharacterRateLimit {
    fn normalize_and_validate(&mut self) -> Result<(), Err> {
        // Unlike their author counterparts, which predate this check and read 0
        // as "disabled", these never had a disabled state to keep.
        checks::check_nonzero(
            self.character_count,
            "'Group Hits Character Rate Limit' needs at least 1 character",
        )?;
        rate_limit::check_window(self.time_window_minutes, "Group Hits Character Rate Limit")
    }

    fn describe(&self) -> String {
        format!(
            "group received at least {} characters in {} min",
            self.character_count, self.time_window_minutes
        )
    }
    fn needs(&self) -> Needs {
        Needs::group_characters(self.time_window_minutes)
    }
}

#[async_trait]
impl ConditionOn<GroupMessage> for GroupHitsCharacterRateLimit {
    async fn should_moderate(&self, ctx: &ConditionContext<'_, GroupMessage>) -> Result<Option<String>, Err> {
        filter::check(
            ctx.ports.group_character_activity_repo,
            &ctx.subject.group.id,
            self.character_count,
            self.time_window_minutes,
            ctx.subject.timestamp,
        )
        .await
    }
}
