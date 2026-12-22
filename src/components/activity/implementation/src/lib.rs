//! What the members and the groups did lately, and each group's latest
//! messages, kept in memory for the moderator's rules to count and read.

mod activity;
mod group_character_activity_repo_in_memory;
mod group_line_activity_repo_in_memory;
mod group_message_activity_repo_in_memory;
mod group_message_history_repo_in_memory;
mod sliding_window_counter;
mod user_character_activity_repo_in_memory;
mod user_line_activity_repo_in_memory;
mod user_message_activity_repo_in_memory;
mod user_moderation_activity_repo_in_memory;

pub use activity_ports as ports;

/// The activity, empty.
pub fn new() -> impl ports::Inbound {
    activity::Activity::default()
}
