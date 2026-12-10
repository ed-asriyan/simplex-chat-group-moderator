//! `storage` through its port, on a database in memory: what the bot keeps
//! across restarts.
#![allow(clippy::unwrap_used)]

#[path = "db/tests.rs"]
mod db;

#[path = "groups/tests.rs"]
mod groups;
#[path = "owners/tests.rs"]
mod owners;
#[path = "restores/tests.rs"]
mod restores;
