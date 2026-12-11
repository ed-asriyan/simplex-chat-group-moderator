//! `moderator` through its port, made by `moderator::new` on a fake
//! `Outbound`: what it does when a member posts or joins, an owner's groups and
//! their configuration, and the restores it owes.
#![allow(clippy::unwrap_used)]

#[path = "world/tests.rs"]
mod world;

#[path = "groups/tests.rs"]
mod groups;
#[path = "moderation/tests.rs"]
mod moderation;
#[path = "restores/tests.rs"]
mod restores;
