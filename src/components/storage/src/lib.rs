//! What the bot keeps across restarts, in one SQLite database: the groups,
//! their owners and rules, and the members owed a restore.

mod member_restore_repo_sqlite;
mod migrations;
mod moderator_repo_sqlite;
mod moderator_repo_sqlite_rules;
mod storage;
#[cfg(test)]
mod test_db;
#[cfg(test)]
mod test_support;
mod types;

pub use storage_ports as ports;

/// The database at `path`, created if there is none, brought to the latest
/// migration.
pub async fn new(path: &str) -> Result<impl ports::Inbound + use<>, ports::Err> {
    storage::Storage::open(path).await
}
