//! What the schema keeps below the port: replacing a group's rules or
//! forgetting the group leaves no row of them behind.

use super::*;
use crate::migrations;
use crate::test_support::message_rule;
use crate::types::{
    AuthorHitsMessageRateLimit, ContainsInvisibleCharacters, ContainsLinksInList,
    ContainsLinksOutsideList, ContainsLinksOutsideTop100, ContainsWords, ExceedsMaxCharacters,
    ExceedsMaxLines, ExceedsMaxWords, FlaggedByOmniModeration, FlaggedByOpenRouterInstruction,
    IsBlank, MatchesExactMessage, MatchesRegex,
};
use crate::types::{KickAuthor, ModerateMessage, SendMemberMessage, SetAuthorObserver};

// ---------------------------------------------------------------------------
// Persistence round-trips
//
// Condition limits and normalization are `moderator`'s job; what matters here is that a condition survives
// a save/load cycle unchanged, including its child-table entries.
// ---------------------------------------------------------------------------

async fn repo_with_group(messenger_group_id: i64) -> (SqliteModerationRepository, i64) {
    let conn = Arc::new(Mutex::new(Connection::open_in_memory().unwrap()));
    migrations::run(conn.clone()).await.unwrap();
    let repo = SqliteModerationRepository::new(conn);
    let group_id = repo
        .save_owner(&messenger_group_id, "Round Trip Test Group", &42)
        .await
        .unwrap();
    (repo, group_id)
}

// ---------------------------------------------------------------------------
// FlaggedByOmniModeration
// ---------------------------------------------------------------------------

use crate::types::{CategoryTrigger, OpenAiCategoryTriggers};

fn openai_condition(api_key: &str) -> ModerationCondition {
    ModerationCondition::FlaggedByOmniModeration(FlaggedByOmniModeration {
        retry: Default::default(),
        api_key: api_key.to_string(),
        triggers: OpenAiCategoryTriggers {
            hate: CategoryTrigger::OpenAiDecides,
            violence: CategoryTrigger::MinScorePercent(80),
            self_harm_intent: CategoryTrigger::MinScorePercent(1),
            sexual_minors: CategoryTrigger::MinScorePercent(100),
            ..Default::default()
        },
    })
}

async fn openai_repo(
    messenger_group_id: i64,
) -> (Arc<Mutex<Connection>>, SqliteModerationRepository, i64) {
    let conn = Arc::new(Mutex::new(Connection::open_in_memory().unwrap()));
    migrations::run(conn.clone()).await.unwrap();
    let repo = SqliteModerationRepository::new(conn.clone());
    let group_id = repo
        .save_owner(&messenger_group_id, "OpenAI Group", &42)
        .await
        .unwrap();
    (conn, repo, group_id)
}

fn count(conn: &Arc<Mutex<Connection>>, table: &str) -> i64 {
    conn.lock()
        .unwrap()
        .query_row(&format!("SELECT COUNT(*) FROM {table}"), [], |row| {
            row.get(0)
        })
        .unwrap()
}

// ---------------------------------------------------------------------------
// FlaggedByOpenRouterInstruction
// ---------------------------------------------------------------------------

fn instructed(api_key: &str, model: &str) -> ModerationCondition {
    ModerationCondition::FlaggedByOpenRouterInstruction(FlaggedByOpenRouterInstruction {
        retry: Default::default(),
        api_key: api_key.to_string(),
        model: model.to_string(),
        instruction: "Block crypto ads.\nAllow \"quotes\" and ünïcode — всё.".to_string(),
        context_messages: 3,
    })
}

// ---------------------------------------------------------------------------
// Triggers, names and switches; the conditions on a member's name
// ---------------------------------------------------------------------------

use crate::test_support::{join_rule, named};
use crate::types::{MemberNameContainsLinksOutsideList, MemberNameContainsWords};

fn kick() -> ModerationAction {
    ModerationAction::KickAuthor(KickAuthor {
        delete_all_messages: false,
    })
}

fn casino() -> ModerationCondition {
    ModerationCondition::MemberNameContainsWords(MemberNameContainsWords {
        keywords: vec!["casino".to_string(), "bonus".to_string()],
    })
}

// ---------------------------------------------------------------------------
// A message to the member (US-F4, US-F5, US-B6)
// ---------------------------------------------------------------------------

fn sending(text: &str) -> ModerationAction {
    ModerationAction::SendMemberMessage(SendMemberMessage {
        text: text.to_string(),
    })
}

fn spam_words() -> ModerationCondition {
    ModerationCondition::ContainsWords(ContainsWords {
        keywords: vec!["spam".to_string()],
    })
}

// US-B6: forgetting a group removes its rules, with their conditions, actions and
// both switches, so the group is no longer in the owner's groups.
#[tokio::test]
async fn test_delete_group_data_removes_all_conditions_and_actions() {
    let conn = Arc::new(Mutex::new(Connection::open_in_memory().unwrap()));
    migrations::run(conn.clone()).await.unwrap();

    let repo = SqliteModerationRepository::new(conn.clone());
    let messenger_group_id = 999;
    let owner_id = 123;
    let group_id = repo
        .save_owner(&messenger_group_id, "Test Group", &owner_id)
        .await
        .unwrap();

    let rules = vec![
        message_rule(
            vec![ModerationAction::ModerateMessage(ModerateMessage {})],
            ModerationCondition::ContainsWords(ContainsWords {
                keywords: vec!["word1".to_string()],
            }),
        ),
        message_rule(
            vec![
                ModerationAction::ModerateMessage(ModerateMessage {}),
                ModerationAction::KickAuthor(KickAuthor {
                    delete_all_messages: false,
                }),
            ],
            ModerationCondition::MatchesExactMessage(MatchesExactMessage {
                messages: vec!["msg1".to_string()],
                case_sensitive: true,
            }),
        ),
        message_rule(
            vec![ModerationAction::ModerateMessage(ModerateMessage {})],
            ModerationCondition::MatchesRegex(MatchesRegex {
                patterns: vec![r" {5,}".to_string()],
            }),
        ),
        message_rule(
            vec![ModerationAction::SetAuthorObserver(SetAuthorObserver {
                duration_minutes: 0,
            })],
            ModerationCondition::ContainsLinksInList(ContainsLinksInList {
                domains: vec!["spam.com".to_string()],
            }),
        ),
        message_rule(
            vec![ModerationAction::ModerateMessage(ModerateMessage {})],
            ModerationCondition::ContainsLinksOutsideList(ContainsLinksOutsideList {
                domains: vec!["ok.com".to_string()],
            }),
        ),
        message_rule(
            vec![ModerationAction::KickAuthor(KickAuthor {
                delete_all_messages: true,
            })],
            ModerationCondition::ContainsLinksOutsideTop100(ContainsLinksOutsideTop100 {
                domains: vec!["extra.com".to_string()],
            }),
        ),
        message_rule(
            vec![
                ModerationAction::SetAuthorObserver(SetAuthorObserver {
                    duration_minutes: 0,
                }),
                ModerationAction::ModerateMessage(ModerateMessage {}),
            ],
            ModerationCondition::Any {
                conditions: vec![
                    ModerationCondition::IsBlank(IsBlank {}),
                    ModerationCondition::ContainsInvisibleCharacters(
                        ContainsInvisibleCharacters {},
                    ),
                    ModerationCondition::ExceedsMaxCharacters(ExceedsMaxCharacters {
                        max_characters: 100,
                    }),
                    ModerationCondition::ExceedsMaxWords(ExceedsMaxWords { max_words: 20 }),
                    ModerationCondition::ExceedsMaxLines(ExceedsMaxLines {
                        max_lines: 5,
                        chars_per_line: 40,
                    }),
                ],
            },
        ),
        message_rule(
            vec![ModerationAction::KickAuthor(KickAuthor {
                delete_all_messages: true,
            })],
            ModerationCondition::AuthorHitsMessageRateLimit(AuthorHitsMessageRateLimit {
                message_count: 5,
                time_window_minutes: 2,
            }),
        ),
    ];

    repo.set_group_rules(&group_id, &rules).await.unwrap();

    // Verify data exists before deletion
    {
        let guard = conn.lock().unwrap();
        let action_count: i64 = guard
            .query_row("SELECT COUNT(*) FROM moderation_actions", [], |r| r.get(0))
            .unwrap();
        // Eight rules, two of which carry two actions each.
        assert_eq!(action_count, 10);
    }

    // Delete group data
    repo.delete_group_data(&messenger_group_id).await.unwrap();

    // Deleting the group must leave nothing behind anywhere. The table list
    // comes from the schema rather than being written out here, so a future
    // table hung off something other than the group fails this test instead of
    // being silently missed.
    {
        let guard = conn.lock().unwrap();
        let tables: Vec<String> = {
            let mut stmt = guard
                .prepare(
                    "SELECT name FROM sqlite_master
                      WHERE type = 'table' AND name LIKE 'moderation%'
                      ORDER BY name",
                )
                .unwrap();
            stmt.query_map([], |row| row.get::<_, String>(0))
                .unwrap()
                .collect::<Result<_, _>>()
                .unwrap()
        };
        assert!(
            tables.len() > 10,
            "expected the moderation schema to be discovered, found {tables:?}"
        );
        for table in tables {
            let count: i64 = guard
                .query_row(&format!("SELECT COUNT(*) FROM {table}"), [], |r| r.get(0))
                .unwrap();
            assert_eq!(
                count, 0,
                "Table {table} should be empty after delete_group_data"
            );
        }
    }
}

#[tokio::test]
async fn test_replacing_rules_leaves_no_orphan_actions() {
    let (repo, group_id) = repo_with_group(2007).await;
    let first = vec![message_rule(
        vec![ModerationAction::KickAuthor(KickAuthor {
            delete_all_messages: true,
        })],
        ModerationCondition::ContainsWords(ContainsWords {
            keywords: vec!["alpha".to_string()],
        }),
    )];
    repo.set_group_rules(&group_id, &first).await.unwrap();
    repo.set_group_rules(&group_id, &first).await.unwrap();
    repo.set_group_rules(&group_id, &first).await.unwrap();

    let guard = repo.conn.lock().unwrap();
    for table in [
        "moderation_actions",
        "moderation_action__kick_author",
        "moderation_rules",
    ] {
        let count: i64 = guard
            .query_row(&format!("SELECT COUNT(*) FROM {table}"), [], |r| r.get(0))
            .unwrap();
        assert_eq!(count, 1, "{table} should hold exactly one row");
    }
}

#[tokio::test]
async fn test_openai_categories_store_one_row_per_category_that_is_not_off() {
    let (conn, repo, group_id) = openai_repo(2104).await;
    repo.set_group_rules(
        &group_id,
        &[message_rule(
            vec![ModerationAction::ModerateMessage(ModerateMessage {})],
            openai_condition("sk-proj-abc"),
        )],
    )
    .await
    .unwrap();

    let guard = conn.lock().unwrap();
    let api_key: String = guard
        .query_row(
            "SELECT api_key FROM moderation_condition__flagged_by_omni_moderation",
            [],
            |row| row.get(0),
        )
        .unwrap();
    assert_eq!(api_key, "sk-proj-abc");

    let mut stmt = guard
        .prepare(
            "SELECT category, min_score_percent
               FROM moderation_condition__flagged_by_omni_moderation__categories
              ORDER BY category",
        )
        .unwrap();
    let rows: Vec<(String, Option<i64>)> = stmt
        .query_map([], |row| Ok((row.get(0)?, row.get(1)?)))
        .unwrap()
        .collect::<Result<_, _>>()
        .unwrap();
    // NULL is "OpenAI decides"; a category that is off has no row at all.
    assert_eq!(
        rows,
        vec![
            ("hate".to_string(), None),
            ("self_harm_intent".to_string(), Some(1)),
            ("sexual_minors".to_string(), Some(100)),
            ("violence".to_string(), Some(80)),
        ]
    );
}

#[tokio::test]
async fn test_openai_rows_go_with_replaced_rules_and_with_the_group() {
    let (conn, repo, group_id) = openai_repo(2105).await;
    let with_openai = [message_rule(
        vec![ModerationAction::ModerateMessage(ModerateMessage {})],
        openai_condition("sk-proj-abc"),
    )];

    repo.set_group_rules(&group_id, &with_openai).await.unwrap();
    repo.set_group_rules(&group_id, &with_openai).await.unwrap();
    assert_eq!(
        count(&conn, "moderation_condition__flagged_by_omni_moderation"),
        1
    );
    assert_eq!(
        count(
            &conn,
            "moderation_condition__flagged_by_omni_moderation__categories"
        ),
        4
    );

    repo.delete_group_data(&2105).await.unwrap();
    assert_eq!(
        count(&conn, "moderation_condition__flagged_by_omni_moderation"),
        0
    );
    assert_eq!(
        count(
            &conn,
            "moderation_condition__flagged_by_omni_moderation__categories"
        ),
        0
    );
}

#[tokio::test]
async fn test_openrouter_instruction_rows_go_with_replaced_rules_and_with_the_group() {
    let (conn, repo, group_id) = openai_repo(2203).await;
    let rules = [message_rule(
        vec![ModerationAction::ModerateMessage(ModerateMessage {})],
        instructed("sk-or-v1-abc", "openai/gpt-4o-mini"),
    )];

    repo.set_group_rules(&group_id, &rules).await.unwrap();
    repo.set_group_rules(&group_id, &rules).await.unwrap();
    assert_eq!(
        count(
            &conn,
            "moderation_condition__flagged_by_openrouter_instruction"
        ),
        1
    );

    repo.delete_group_data(&2203).await.unwrap();
    assert_eq!(
        count(
            &conn,
            "moderation_condition__flagged_by_openrouter_instruction"
        ),
        0
    );
}

// US-D6: a rule for joins may have no condition, which stores no condition row.
#[tokio::test]
async fn test_round_trips_a_join_rule_with_no_condition() {
    let (repo, group_id) = repo_with_group(3005).await;
    let rules = vec![named(
        join_rule(
            vec![ModerationAction::SetAuthorObserver(SetAuthorObserver {
                duration_minutes: 60,
            })],
            None,
        ),
        "Quarantine newcomers",
        true,
    )];
    repo.set_group_rules(&group_id, &rules).await.unwrap();
    assert_eq!(repo.get_group_rules(&group_id).await.unwrap(), rules);
    let conn = repo.conn.lock().unwrap();
    let conditions: i64 = conn
        .query_row("SELECT COUNT(*) FROM moderation_conditions", [], |row| {
            row.get(0)
        })
        .unwrap();
    assert_eq!(conditions, 0);
}

// US-C1: replacing the configuration replaces the name-condition rows too.
#[tokio::test]
async fn test_replacing_rules_leaves_no_orphan_name_conditions() {
    let (repo, group_id) = repo_with_group(3008).await;
    repo.set_group_rules(
        &group_id,
        &[
            join_rule(vec![kick()], Some(casino())),
            join_rule(
                vec![kick()],
                Some(ModerationCondition::MemberNameContainsLinksOutsideList(
                    MemberNameContainsLinksOutsideList {
                        domains: vec!["a.com".to_string()],
                    },
                )),
            ),
        ],
    )
    .await
    .unwrap();
    repo.set_group_rules(&group_id, &[]).await.unwrap();
    for table in [
        "moderation_condition__member_name_contains_words__keywords",
        "moderation_condition__member_name_contains_links_outside_list__domains",
    ] {
        let conn = repo.conn.lock().unwrap();
        let rows: i64 = conn
            .query_row(&format!("SELECT COUNT(*) FROM {table}"), [], |row| {
                row.get(0)
            })
            .unwrap();
        assert_eq!(rows, 0, "{table}");
    }
}

// US-F5: replacing the rules leaves no text of a rule that is gone.
#[tokio::test]
async fn test_replacing_rules_leaves_no_orphan_message_to_the_member() {
    let (repo, group_id) = repo_with_group(2102).await;
    let first = vec![message_rule(vec![sending("hi")], spam_words())];
    repo.set_group_rules(&group_id, &first).await.unwrap();
    repo.set_group_rules(&group_id, &first).await.unwrap();
    let second = vec![message_rule(vec![sending("another")], spam_words())];
    repo.set_group_rules(&group_id, &second).await.unwrap();

    let guard = repo.conn.lock().unwrap();
    let texts: Vec<String> = guard
        .prepare("SELECT text FROM moderation_action__send_member_message")
        .unwrap()
        .query_map([], |row| row.get(0))
        .unwrap()
        .collect::<Result<_, _>>()
        .unwrap();
    assert_eq!(texts, vec!["another".to_string()]);
}

// US-B6, US-F5: forgetting a group forgets its messages to members too.
#[tokio::test]
async fn test_forgetting_a_group_forgets_its_messages_to_members() {
    let (repo, group_id) = repo_with_group(2103).await;
    repo.set_group_rules(
        &group_id,
        &[message_rule(vec![sending("hi")], spam_words())],
    )
    .await
    .unwrap();
    repo.delete_group_data(&2103).await.unwrap();

    let guard = repo.conn.lock().unwrap();
    let left: i64 = guard
        .query_row(
            "SELECT COUNT(*) FROM moderation_action__send_member_message",
            [],
            |row| row.get(0),
        )
        .unwrap();
    assert_eq!(left, 0);
}
