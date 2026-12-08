use super::*;
use crate::domain::moderator::ports::RuleDraft;
use crate::domain::moderator::ports::actions::{KickAuthor, ModerateMessage, SetAuthorObserver};
use crate::domain::moderator::ports::conditions::{
    AuthorHitsMessageRateLimit, AuthorHitsModerationRateLimit, AuthorJoinedRecently,
    ContainsInvisibleCharacters, ContainsLinksInList, ContainsLinksOutsideList,
    ContainsLinksOutsideTop100, ContainsRepeatedSequence, ContainsWords, ExceedsMaxCharacters,
    ExceedsMaxLines, ExceedsMaxWords, FlaggedByOmniModeration, FlaggedByOpenRouterInstruction,
    GroupHitsCharacterRateLimit, GroupHitsLineRateLimit, GroupHitsMessageRateLimit, IsBlank,
    MatchesExactMessage, MatchesRegex,
};
use crate::domain::moderator::rules::test_support::message_rule;

#[tokio::test]
async fn test_migrations_apply_successfully() {
    let conn = Arc::new(Mutex::new(Connection::open_in_memory().unwrap()));
    run(conn.clone()).await.unwrap();

    let guard = conn.lock().unwrap();
    let version: i64 = guard
        .query_row("PRAGMA user_version", [], |row| row.get(0))
        .unwrap();
    assert_eq!(version, 40);
}

/// 0037 gives every rule a trigger, an optional name and a switch. A rule stored
/// before it was checked on every message, was on and had no name: that is what
/// it keeps being (US-D1, US-G13).
#[tokio::test]
async fn test_0037_keeps_existing_rules_as_message_rules_that_are_on() {
    let mut conn = Connection::open_in_memory().unwrap();
    conn.execute_batch("PRAGMA foreign_keys = ON;").unwrap();
    apply_through(&mut conn, 36).unwrap();
    conn.execute_batch(
        "INSERT INTO moderation_groups (group_id, messenger_group_id, owner_id, group_name)
         VALUES (1, 100, 10, 'Old');
         INSERT INTO moderation_rules (id, group_id, rank) VALUES (1, 1, 0), (2, 1, 1);",
    )
    .unwrap();
    apply(&mut conn).unwrap();

    let rows: Vec<(i64, Option<String>, String, bool)> = conn
        .prepare("SELECT id, name, trigger, enabled FROM moderation_rules ORDER BY id")
        .unwrap()
        .query_map([], |row| {
            Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?))
        })
        .unwrap()
        .collect::<Result<_, _>>()
        .unwrap();
    assert_eq!(
        rows,
        vec![
            (1, None, "message_posted".to_string(), true),
            (2, None, "message_posted".to_string(), true),
        ]
    );
}

/// A rule's trigger is one of the two the bot knows, and its name, if it has
/// one, is 1 to 60 characters: the schema holds this even if a writer does not
/// (US-C2; a rule the bot checks must have a trigger it can check).
#[tokio::test]
async fn test_0037_constrains_the_trigger_and_the_name() {
    let conn = Arc::new(Mutex::new(Connection::open_in_memory().unwrap()));
    run(conn.clone()).await.unwrap();
    let guard = conn.lock().unwrap();
    guard
        .execute_batch(
            "INSERT INTO moderation_groups (group_id, messenger_group_id, owner_id, group_name)
             VALUES (1, 100, 10, 'G');",
        )
        .unwrap();
    let insert = |name: Option<&str>, trigger: &str, enabled: i64| {
        guard.execute(
            "INSERT INTO moderation_rules (group_id, rank, name, trigger, enabled)
             VALUES (1, (SELECT COALESCE(MAX(rank) + 1, 0) FROM moderation_rules), ?1, ?2, ?3)",
            rusqlite::params![name, trigger, enabled],
        )
    };
    assert!(insert(Some("Banned words"), "message_posted", 1).is_ok());
    assert!(insert(None, "member_joined", 0).is_ok());
    assert!(insert(Some(&"a".repeat(60)), "member_joined", 1).is_ok());
    assert!(insert(Some(&"a".repeat(61)), "member_joined", 1).is_err());
    assert!(insert(Some(""), "member_joined", 1).is_err());
    assert!(insert(None, "someone_leaves", 1).is_err());
    assert!(insert(None, "member_joined", 2).is_err());
}

/// The two conditions on a member's name keep their lists in tables of their
/// own, which go with the condition (US-E31, US-E32).
#[tokio::test]
async fn test_0037_adds_the_lists_of_the_name_conditions_under_their_conditions() {
    let conn = Arc::new(Mutex::new(Connection::open_in_memory().unwrap()));
    run(conn.clone()).await.unwrap();
    let guard = conn.lock().unwrap();
    guard
        .execute_batch(
            "INSERT INTO moderation_groups (group_id, messenger_group_id, owner_id, group_name)
             VALUES (1, 100, 10, 'G');
             INSERT INTO moderation_rules (id, group_id, rank, trigger) VALUES (1, 1, 0, 'member_joined');
             INSERT INTO moderation_conditions (id, rule_id, parent_id, rank, type)
             VALUES (1, 1, NULL, 0, 'MemberNameContainsWords'),
                    (2, 1, NULL, 1, 'MemberNameContainsLinksOutsideList');
             INSERT INTO moderation_condition__member_name_contains_words__keywords
             VALUES (1, 'casino');
             INSERT INTO moderation_condition__member_name_contains_links_outside_list__domains
             VALUES (2, 'simplex.chat');
             DELETE FROM moderation_rules WHERE id = 1;",
        )
        .unwrap();
    for table in [
        "moderation_condition__member_name_contains_words__keywords",
        "moderation_condition__member_name_contains_links_outside_list__domains",
    ] {
        let rows: i64 = guard
            .query_row(&format!("SELECT COUNT(*) FROM {table}"), [], |row| {
                row.get(0)
            })
            .unwrap();
        assert_eq!(rows, 0, "{table}");
    }
}

/// 0036 folds the two toggles into one mode (which 0038 later moves onto the
/// rules): checked as it stood after 0036. Dry mode used to switch
/// notifications on, but the owner could switch them off again; such a
/// group stays dry, since doing nothing is what its owner asked for.
#[tokio::test]
async fn test_0036_folds_the_toggles_into_a_mode() {
    let mut conn = Connection::open_in_memory().unwrap();
    conn.execute_batch("PRAGMA foreign_keys = ON;").unwrap();
    apply_through(&mut conn, 35).unwrap();

    conn.execute_batch(
        "INSERT INTO moderation_groups
              (group_id, messenger_group_id, owner_id, group_name, notifications_enabled, dry_mode_enabled)
         VALUES (1, 100, 10, 'Notified', 1, 0),
                (2, 200, 10, 'Silent', 0, 0),
                (3, 300, 10, 'Dry', 1, 1),
                (4, 400, 10, 'Dry, unnotified', 0, 1);",
    )
    .unwrap();
    apply_through(&mut conn, 36).unwrap();

    let modes: Vec<(i64, String)> = conn
        .prepare("SELECT group_id, mode FROM moderation_groups ORDER BY group_id")
        .unwrap()
        .query_map([], |row| Ok((row.get(0)?, row.get(1)?)))
        .unwrap()
        .collect::<Result<_, _>>()
        .unwrap();
    assert_eq!(
        modes,
        vec![
            (1, "notifications".to_string()),
            (2, "silent".to_string()),
            (3, "dry".to_string()),
            (4, "dry".to_string()),
        ]
    );

    // A group registered from now on starts out notifying its owner.
    conn.execute(
        "INSERT INTO moderation_groups (group_id, messenger_group_id, owner_id, group_name)
         VALUES (5, 500, 10, 'New')",
        [],
    )
    .unwrap();
    let mode: String = conn
        .query_row(
            "SELECT mode FROM moderation_groups WHERE group_id = 5",
            [],
            |row| row.get(0),
        )
        .unwrap();
    assert_eq!(mode, "notifications");
}

/// 0022 rebuilds every rule as a `moderation_rules` row plus a condition
/// tree, and flips the rule/action foreign key. Seed the schema it replaces
/// with real rows and check they come out the other side intact, in order,
/// still attached to their actions.
#[tokio::test]
async fn test_0022_migrates_existing_rules_into_condition_trees() {
    let mut conn = Connection::open_in_memory().unwrap();
    conn.execute_batch("PRAGMA foreign_keys = ON;").unwrap();
    apply_through(&mut conn, 21).unwrap();

    conn.execute_batch(
        "INSERT INTO moderation_groups (group_id, messenger_group_id, owner_id, group_name)
              VALUES (7, 700, 70, 'Legacy Group');

         -- rank 0: banned words, kept on the default action (action_id NULL)
         INSERT INTO moderation_rule__contains_banned_words (id, group_id, rank, action_id)
              VALUES (1, 7, 0, NULL);
         INSERT INTO moderation_rule__contains_banned_words__keywords (rule_id, keyword)
              VALUES (1, 'alpha'), (1, 'beta');

         -- rank 1: exact message with a settings column and a KickAuthor action
         INSERT INTO moderation_actions (id, type) VALUES (500, 'KickAuthor');
         INSERT INTO moderation_action__kick_author (action_id, delete_messages)
              VALUES (500, 2);
         INSERT INTO moderation_rule__matches_exact_message (id, group_id, rank, case_sensitive, action_id)
              VALUES (1, 7, 1, 1, 500);
         INSERT INTO moderation_rule__matches_exact_message__messages (rule_id, message)
              VALUES (1, 'spam');

         -- rank 2: rate limit, settings only
         INSERT INTO moderation_rule__user_exceeds_messages_rate_limit
              (id, group_id, rank, message_count, time_window_minutes, action_id)
              VALUES (1, 7, 2, 5, 3, NULL);

         -- An action that already lost its rule under the old schema.
         INSERT INTO moderation_actions (id, type) VALUES (900, 'ModerateMessage');
         INSERT INTO moderation_action__moderate_message (action_id) VALUES (900);",
    )
    .unwrap();

    // Through the latest migration, not just 0022: the repository below
    // reads the current schema, so every later table must exist too.
    apply(&mut conn).unwrap();

    let conn = Arc::new(Mutex::new(conn));
    let repo =
        crate::infrastructure::adapters::moderator_repo_sqlite::SqliteModerationRepository::new(
            conn.clone(),
        );
    let loaded = repo.get_group_rules(&7).await.unwrap();

    use crate::domain::moderator::ports::{ModerationAction, ModerationCondition};
    assert_eq!(
        loaded,
        vec![
            message_rule(
                vec![ModerationAction::ModerateMessage(ModerateMessage {})],
                ModerationCondition::ContainsWords(ContainsWords {
                    keywords: vec!["alpha".to_string(), "beta".to_string()],
                })
            ),
            message_rule(
                vec![ModerationAction::KickAuthor(KickAuthor {
                    delete_all_messages: true,
                })],
                ModerationCondition::MatchesExactMessage(MatchesExactMessage {
                    messages: vec!["spam".to_string()],
                    case_sensitive: true,
                })
            ),
            message_rule(
                vec![ModerationAction::ModerateMessage(ModerateMessage {})],
                ModerationCondition::AuthorHitsMessageRateLimit(AuthorHitsMessageRateLimit {
                    message_count: 5,
                    time_window_minutes: 3,
                })
            ),
        ]
    );

    let guard = conn.lock().unwrap();
    // The pre-existing orphan is gone, and every surviving action now
    // belongs to a rule.
    let orphans: i64 = guard
        .query_row(
            "SELECT COUNT(*) FROM moderation_actions WHERE rule_id IS NULL",
            [],
            |r| r.get(0),
        )
        .unwrap();
    assert_eq!(orphans, 0);
    let settings: i64 = guard
        .query_row(
            "SELECT COUNT(*) FROM moderation_action__moderate_message",
            [],
            |r| r.get(0),
        )
        .unwrap();
    assert_eq!(
        settings, 0,
        "the orphan action's settings row should be gone"
    );
}

/// 0025 renames most condition types and their tables, and splits
/// `FloodsChatOrExceedsLimits` into one condition per check. Seed the
/// schema it replaces with one rule per case and check every rule reads
/// back as the condition it now is, in order, with its settings.
#[tokio::test]
async fn test_0025_renames_conditions_and_splits_floods() {
    let mut conn = Connection::open_in_memory().unwrap();
    conn.execute_batch("PRAGMA foreign_keys = ON;").unwrap();
    apply_through(&mut conn, 24).unwrap();

    conn.execute_batch(
        "INSERT INTO moderation_groups (group_id, messenger_group_id, owner_id, group_name)
              VALUES (9, 900, 90, 'Renamed Group');

         INSERT INTO moderation_rules (id, group_id, rank) VALUES
             (1, 9, 0), (2, 9, 1), (3, 9, 2), (4, 9, 3), (5, 9, 4), (6, 9, 5),
             (7, 9, 6), (8, 9, 7), (9, 9, 8), (10, 9, 9), (11, 9, 10), (12, 9, 11);

         -- Plain renames, each with its settings or list rows.
         INSERT INTO moderation_conditions (id, rule_id, parent_id, rank, type) VALUES
             (1, 1, NULL, 0, 'ContainsBannedWords'),
             (2, 2, NULL, 0, 'ContainsLinksToForbiddenWebsites'),
             (3, 3, NULL, 0, 'ContainsLinksOutsideAllowedList'),
             (4, 4, NULL, 0, 'ContainsLinksOutsideTop100'),
             (5, 5, NULL, 0, 'UserExceedsMessagesRateLimit'),
             (6, 6, NULL, 0, 'UserExceedsModerationRateLimit'),
             (7, 7, NULL, 0, 'UserJoinedRecently');
         INSERT INTO moderation_condition__contains_banned_words__keywords
              VALUES (1, 'alpha'), (1, 'beta');
         INSERT INTO moderation_condition__contains_links_to_forbidden_websites__domains
              VALUES (2, 'spam.com');
         INSERT INTO moderation_condition__contains_links_outside_allowed_list__domains
              VALUES (3, 'ok.com');
         INSERT INTO moderation_condition__contains_links_outside_top100__allowed
              VALUES (4, 'extra.com');
         INSERT INTO moderation_condition__user_exceeds_messages_rate_limit VALUES (5, 5, 2);
         INSERT INTO moderation_condition__user_exceeds_moderation_rate_limit VALUES (6, 3, 60);
         INSERT INTO moderation_condition__user_joined_recently VALUES (7, 30);

         -- Floods with every check on: becomes an Any of all five, in order.
         INSERT INTO moderation_conditions (id, rule_id, parent_id, rank, type)
              VALUES (8, 8, NULL, 0, 'FloodsChatOrExceedsLimits');
         INSERT INTO moderation_condition__floods_chat_or_exceeds_limits
              (condition_id, max_characters, max_words, max_lines, chars_per_line,
               disallow_invisible_chars, disallow_empty_messages)
              VALUES (8, 100, 20, 5, 35, 1, 1);

         -- Floods with a single check: replaced in place by that check,
         -- keeping its position inside the surrounding tree.
         INSERT INTO moderation_conditions (id, rule_id, parent_id, rank, type) VALUES
             (9, 9, NULL, 0, 'All'),
             (10, 9, 9, 0, 'ContainsBannedWords'),
             (11, 9, 9, 1, 'FloodsChatOrExceedsLimits');
         INSERT INTO moderation_condition__contains_banned_words__keywords VALUES (10, 'gamma');
         INSERT INTO moderation_condition__floods_chat_or_exceeds_limits
              (condition_id, max_characters, max_words, max_lines, chars_per_line,
               disallow_invisible_chars, disallow_empty_messages)
              VALUES (11, 0, 0, 3, 0, 0, 0);

         -- Floods with two checks under a Not: the Not keeps a single
         -- child, which is now an Any.
         INSERT INTO moderation_conditions (id, rule_id, parent_id, rank, type) VALUES
             (12, 10, NULL, 0, 'Not'),
             (13, 10, 12, 0, 'FloodsChatOrExceedsLimits');
         INSERT INTO moderation_condition__floods_chat_or_exceeds_limits
              (condition_id, max_characters, max_words, max_lines, chars_per_line,
               disallow_invisible_chars, disallow_empty_messages)
              VALUES (13, 0, 7, 0, 40, 1, 0);

         -- Floods with every check off: never matched, and still doesn't.
         INSERT INTO moderation_conditions (id, rule_id, parent_id, rank, type)
              VALUES (14, 11, NULL, 0, 'FloodsChatOrExceedsLimits');
         INSERT INTO moderation_condition__floods_chat_or_exceeds_limits
              (condition_id, max_characters, max_words, max_lines, chars_per_line,
               disallow_invisible_chars, disallow_empty_messages)
              VALUES (14, 0, 0, 0, 40, 0, 0);

         -- Floods without its settings row: the defaults the reader used to
         -- fall back to matched blank messages only.
         INSERT INTO moderation_conditions (id, rule_id, parent_id, rank, type)
              VALUES (15, 12, NULL, 0, 'FloodsChatOrExceedsLimits');",
    )
    .unwrap();

    apply(&mut conn).unwrap();

    use crate::domain::moderator::ports::ModerationCondition as C;
    let conn = Arc::new(Mutex::new(conn));
    let repo =
        crate::infrastructure::adapters::moderator_repo_sqlite::SqliteModerationRepository::new(
            conn.clone(),
        );
    let loaded: Vec<C> = repo
        .get_group_rules(&9)
        .await
        .unwrap()
        .into_iter()
        .map(|rule| RuleDraft::from(rule).condition.unwrap())
        .collect();

    let strings = |values: &[&str]| values.iter().map(|v| v.to_string()).collect();
    assert_eq!(
        loaded,
        vec![
            C::ContainsWords(ContainsWords {
                keywords: strings(&["alpha", "beta"]),
            }),
            C::ContainsLinksInList(ContainsLinksInList {
                domains: strings(&["spam.com"]),
            }),
            C::ContainsLinksOutsideList(ContainsLinksOutsideList {
                domains: strings(&["ok.com"]),
            }),
            C::ContainsLinksOutsideTop100(ContainsLinksOutsideTop100 {
                domains: strings(&["extra.com"]),
            }),
            C::AuthorHitsMessageRateLimit(AuthorHitsMessageRateLimit {
                message_count: 5,
                time_window_minutes: 2,
            }),
            C::AuthorHitsModerationRateLimit(AuthorHitsModerationRateLimit {
                message_count: 3,
                time_window_minutes: 60,
            }),
            C::AuthorJoinedRecently(AuthorJoinedRecently {
                time_window_minutes: 30,
            }),
            C::Any {
                conditions: vec![
                    C::IsBlank(IsBlank {}),
                    C::ContainsInvisibleCharacters(ContainsInvisibleCharacters {}),
                    C::ExceedsMaxCharacters(ExceedsMaxCharacters {
                        max_characters: 100,
                    }),
                    C::ExceedsMaxWords(ExceedsMaxWords { max_words: 20 }),
                    C::ExceedsMaxLines(ExceedsMaxLines {
                        max_lines: 5,
                        chars_per_line: 35,
                    }),
                ],
            },
            C::All {
                conditions: vec![
                    C::ContainsWords(ContainsWords {
                        keywords: strings(&["gamma"]),
                    }),
                    C::ExceedsMaxLines(ExceedsMaxLines {
                        max_lines: 3,
                        chars_per_line: 0,
                    }),
                ],
            },
            C::Not {
                condition: Box::new(C::Any {
                    conditions: vec![
                        C::ContainsInvisibleCharacters(ContainsInvisibleCharacters {}),
                        C::ExceedsMaxWords(ExceedsMaxWords { max_words: 7 }),
                    ],
                }),
            },
            C::Any { conditions: vec![] },
            C::IsBlank(IsBlank {}),
        ]
    );

    let guard = conn.lock().unwrap();
    let leftovers: i64 = guard
        .query_row(
            "SELECT COUNT(*) FROM sqlite_master
              WHERE type = 'table'
                AND name IN (
                    'moderation_condition__contains_banned_words__keywords',
                    'moderation_condition__contains_links_to_forbidden_websites__domains',
                    'moderation_condition__contains_links_outside_allowed_list__domains',
                    'moderation_condition__contains_links_outside_top100__allowed',
                    'moderation_condition__floods_chat_or_exceeds_limits',
                    'moderation_condition__user_exceeds_messages_rate_limit',
                    'moderation_condition__user_exceeds_moderation_rate_limit',
                    'moderation_condition__user_joined_recently'
                )",
            [],
            |r| r.get(0),
        )
        .unwrap();
    assert_eq!(leftovers, 0, "every old table should be renamed or dropped");
    let temp_tables: i64 = guard
        .query_row("SELECT COUNT(*) FROM sqlite_temp_master", [], |r| r.get(0))
        .unwrap();
    assert_eq!(
        temp_tables, 0,
        "the migration's scratch tables should be gone"
    );
}

/// 0026 turns the single action per rule into a list and flattens the two
/// actions that carried a "...and what about the message?" setting. Seed the
/// schema it replaces with one rule per old case and check each reads back as
/// the sequence of actions that means the same thing, in execution order.
#[tokio::test]
async fn test_0026_splits_tri_state_actions_into_action_lists() {
    let mut conn = Connection::open_in_memory().unwrap();
    conn.execute_batch("PRAGMA foreign_keys = ON;").unwrap();
    apply_through(&mut conn, 25).unwrap();

    conn.execute_batch(
        "INSERT INTO moderation_groups (group_id, messenger_group_id, owner_id, group_name)
              VALUES (11, 1100, 110, 'Action Group');

         INSERT INTO moderation_rules (id, group_id, rank) VALUES
             (1, 11, 0), (2, 11, 1), (3, 11, 2), (4, 11, 3), (5, 11, 4), (6, 11, 5),
             (7, 11, 6);

         -- One condition per rule; the conditions are irrelevant here, they
         -- only make the rules loadable.
         INSERT INTO moderation_conditions (id, rule_id, parent_id, rank, type) VALUES
             (1, 1, NULL, 0, 'ContainsWords'),
             (2, 2, NULL, 0, 'ContainsWords'),
             (3, 3, NULL, 0, 'ContainsWords'),
             (4, 4, NULL, 0, 'ContainsWords'),
             (5, 5, NULL, 0, 'ContainsWords'),
             (6, 6, NULL, 0, 'ContainsWords'),
             (7, 7, NULL, 0, 'ContainsWords');
         INSERT INTO moderation_condition__contains_words__keywords VALUES
             (1, 'one'), (2, 'two'), (3, 'three'), (4, 'four'), (5, 'five'), (6, 'six'),
             (7, 'seven');

         -- ModerateMessage, the only action that was already flat.
         INSERT INTO moderation_actions (id, rule_id, type) VALUES (1, 1, 'ModerateMessage');
         INSERT INTO moderation_action__moderate_message (action_id) VALUES (1);

         -- KickAuthor, all three message settings.
         INSERT INTO moderation_actions (id, rule_id, type) VALUES
             (2, 2, 'KickAuthor'), (3, 3, 'KickAuthor'), (4, 4, 'KickAuthor');
         INSERT INTO moderation_action__kick_author (action_id, delete_messages) VALUES
             (2, 0), (3, 1), (4, 2);

         -- SetAuthorObserver, both message settings.
         INSERT INTO moderation_actions (id, rule_id, type) VALUES
             (5, 5, 'SetAuthorObserver'), (6, 6, 'SetAuthorObserver');
         INSERT INTO moderation_action__set_author_observer (action_id, delete_message) VALUES
             (5, 0), (6, 1);

         -- A value outside the three the writer produced. The reader being
         -- replaced treated anything but 0 and 2 as \"also moderate the
         -- message\", so the migration has to as well.
         INSERT INTO moderation_actions (id, rule_id, type) VALUES (7, 7, 'KickAuthor');
         INSERT INTO moderation_action__kick_author (action_id, delete_messages)
              VALUES (7, 7);",
    )
    .unwrap();

    apply(&mut conn).unwrap();

    let conn = Arc::new(Mutex::new(conn));
    let repo =
        crate::infrastructure::adapters::moderator_repo_sqlite::SqliteModerationRepository::new(
            conn.clone(),
        );
    use crate::domain::moderator::ports::ModerationAction;
    let loaded = repo.get_group_rules(&11).await.unwrap();
    let actions: Vec<Vec<ModerationAction>> = loaded
        .into_iter()
        .map(|rule| RuleDraft::from(rule).actions)
        .collect();

    assert_eq!(
        actions,
        vec![
            // ModerationAction::ModerateMessage(ModerateMessage {}) is unchanged.
            vec![ModerationAction::ModerateMessage(ModerateMessage {})],
            // KickAuthor / None: nothing happens to the messages.
            vec![ModerationAction::KickAuthor(KickAuthor {
                delete_all_messages: false
            })],
            // KickAuthor / TriggeredMessage: the message deletion becomes its
            // own action, running before the kick.
            vec![
                ModerationAction::ModerateMessage(ModerateMessage {}),
                ModerationAction::KickAuthor(KickAuthor {
                    delete_all_messages: false
                })
            ],
            // KickAuthor / AllMessages: the kick keeps doing the deleting.
            vec![ModerationAction::KickAuthor(KickAuthor {
                delete_all_messages: true
            })],
            // SetAuthorObserver / None.
            vec![ModerationAction::SetAuthorObserver(SetAuthorObserver {
                duration_minutes: 0
            })],
            // SetAuthorObserver / TriggeredMessage: observer first, then the
            // message is moderated.
            vec![
                ModerationAction::SetAuthorObserver(SetAuthorObserver {
                    duration_minutes: 0
                }),
                ModerationAction::ModerateMessage(ModerateMessage {})
            ],
            // An out-of-range setting keeps the meaning the old reader gave
            // it, which was the same as TriggeredMessage.
            vec![
                ModerationAction::ModerateMessage(ModerateMessage {}),
                ModerationAction::KickAuthor(KickAuthor {
                    delete_all_messages: false
                })
            ],
        ]
    );

    let guard = conn.lock().unwrap();
    // The three split rules gained an action each; nothing else did.
    let action_count: i64 = guard
        .query_row("SELECT COUNT(*) FROM moderation_actions", [], |r| r.get(0))
        .unwrap();
    assert_eq!(action_count, 10);
    // Every action belongs to a rule and has its settings row, including the
    // two rows the backfill created.
    let unowned: i64 = guard
        .query_row(
            "SELECT COUNT(*) FROM moderation_actions WHERE rule_id IS NULL",
            [],
            |r| r.get(0),
        )
        .unwrap();
    assert_eq!(unowned, 0);
    let moderate_settings: i64 = guard
        .query_row(
            "SELECT COUNT(*) FROM moderation_action__moderate_message",
            [],
            |r| r.get(0),
        )
        .unwrap();
    assert_eq!(moderate_settings, 4);
    let temp_tables: i64 = guard
        .query_row("SELECT COUNT(*) FROM sqlite_temp_master", [], |r| r.get(0))
        .unwrap();
    assert_eq!(
        temp_tables, 0,
        "the migration's scratch tables should be gone"
    );
}

/// The invariant the schema is shaped around: the group is the root, so one
/// delete empties everything, with no manual sweeping anywhere.
#[tokio::test]
async fn test_deleting_a_group_row_cascades_through_the_whole_schema() {
    let conn = Arc::new(Mutex::new(Connection::open_in_memory().unwrap()));
    run(conn.clone()).await.unwrap();

    let repo =
        crate::infrastructure::adapters::moderator_repo_sqlite::SqliteModerationRepository::new(
            conn.clone(),
        );
    use crate::domain::moderator::ports::{
        ModerationAction, ModerationCondition, ModerationRepository,
    };
    let group_id = repo.save_owner(&800, "Cascade Group", &80).await.unwrap();
    repo.set_group_rules(
        &group_id,
        &[message_rule(
            vec![ModerationAction::ModerateMessage(ModerateMessage {})],
            ModerationCondition::All {
                conditions: vec![
                    ModerationCondition::ContainsWords(ContainsWords {
                        keywords: vec!["alpha".to_string()],
                    }),
                    ModerationCondition::Not {
                        condition: Box::new(ModerationCondition::MatchesRegex(MatchesRegex {
                            patterns: vec!["z".to_string()],
                        })),
                    },
                    ModerationCondition::ContainsRepeatedSequence(ContainsRepeatedSequence {
                        min_repeats: 5,
                        min_length: 1,
                    }),
                    ModerationCondition::AuthorJoinedRecently(AuthorJoinedRecently {
                        time_window_minutes: 10,
                    }),
                    ModerationCondition::GroupHitsMessageRateLimit(GroupHitsMessageRateLimit {
                        message_count: 50,
                        time_window_minutes: 1,
                    }),
                    ModerationCondition::GroupHitsCharacterRateLimit(GroupHitsCharacterRateLimit {
                        character_count: 5000,
                        time_window_minutes: 1,
                    }),
                    ModerationCondition::GroupHitsLineRateLimit(GroupHitsLineRateLimit {
                        line_count: 100,
                        time_window_minutes: 1,
                        chars_per_line: 40,
                    }),
                ],
            },
        )],
    )
    .await
    .unwrap();

    // Pending restores hang off the group rather than off the rules, so the
    // cascade has to reach them from here too.
    use crate::domain::moderator::ports::MemberRestoreRepository;
    crate::infrastructure::adapters::member_restore_repo_sqlite::SqliteMemberRestoreRepository::new(
        conn.clone(),
    )
    .save(&800, &81, chrono::Utc::now())
    .await
    .unwrap();

    let guard = conn.lock().unwrap();
    guard
        .execute(
            "DELETE FROM moderation_groups WHERE group_id = ?1",
            [group_id],
        )
        .unwrap();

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
    for table in tables {
        let count: i64 = guard
            .query_row(&format!("SELECT COUNT(*) FROM {table}"), [], |r| r.get(0))
            .unwrap();
        assert_eq!(
            count, 0,
            "{table} should be empty after the group is deleted"
        );
    }
}

/// 0031 renames `FlaggedByOpenAiModeration` to `FlaggedByOmniModeration`.
/// A stored condition has to come back under the new name with its key and
/// every category trigger intact.
#[tokio::test]
async fn test_0031_renames_the_openai_moderation_condition_to_omni() {
    let mut conn = Connection::open_in_memory().unwrap();
    conn.execute_batch("PRAGMA foreign_keys = ON;").unwrap();
    apply_through(&mut conn, 30).unwrap();

    conn.execute_batch(
        "INSERT INTO moderation_groups (group_id, messenger_group_id, owner_id, group_name)
              VALUES (7, 700, 70, 'Omni Group');
         INSERT INTO moderation_rules (id, group_id, rank) VALUES (1, 7, 0);
         INSERT INTO moderation_actions (id, rule_id, rank, type)
              VALUES (1, 1, 0, 'ModerateMessage');
         INSERT INTO moderation_action__moderate_message (action_id) VALUES (1);
         INSERT INTO moderation_conditions (id, rule_id, parent_id, rank, type)
              VALUES (1, 1, NULL, 0, 'FlaggedByOpenAiModeration');
         INSERT INTO moderation_condition__flagged_by_openai_moderation
              VALUES (1, 'sk-proj-abc');
         INSERT INTO moderation_condition__flagged_by_openai_moderation__categories
              VALUES (1, 'hate', NULL), (1, 'violence', 80);",
    )
    .unwrap();

    apply_through(&mut conn, usize::MAX).unwrap();
    let conn = Arc::new(Mutex::new(conn));
    let repo =
        crate::infrastructure::adapters::moderator_repo_sqlite::SqliteModerationRepository::new(
            conn.clone(),
        );
    use crate::domain::moderator::ports::{
        CategoryTrigger, ModerationCondition, OpenAiCategoryTriggers,
    };
    let rules = repo.get_group_rules(&7).await.unwrap();
    assert_eq!(
        RuleDraft::from(rules[0].clone()).condition.unwrap(),
        ModerationCondition::FlaggedByOmniModeration(FlaggedByOmniModeration {
            triggers: OpenAiCategoryTriggers {
                hate: CategoryTrigger::OpenAiDecides,
                violence: CategoryTrigger::MinScorePercent(80),
                ..Default::default()
            },
        })
    );

    // Deleting the group still reaches the renamed tables.
    let guard = conn.lock().unwrap();
    guard
        .execute("DELETE FROM moderation_groups WHERE group_id = 7", [])
        .unwrap();
    let left: i64 = guard
        .query_row(
            "SELECT COUNT(*) FROM moderation_condition__flagged_by_omni_moderation__categories",
            [],
            |row| row.get(0),
        )
        .unwrap();
    assert_eq!(left, 0);
}

/// 0033 renames `FlaggedByOpenAiInstruction` to
/// `FlaggedByOpenRouterInstruction`. A stored condition has to come back
/// under the new name, with its OpenAI model under OpenRouter's name for it
/// and every other setting intact.
#[tokio::test]
async fn test_0033_moves_the_openai_instruction_condition_to_openrouter() {
    let mut conn = Connection::open_in_memory().unwrap();
    conn.execute_batch("PRAGMA foreign_keys = ON;").unwrap();
    apply_through(&mut conn, 32).unwrap();

    conn.execute_batch(
        "INSERT INTO moderation_groups (group_id, messenger_group_id, owner_id, group_name)
              VALUES (8, 800, 80, 'Instruction Group');
         INSERT INTO moderation_rules (id, group_id, rank) VALUES (1, 8, 0);
         INSERT INTO moderation_actions (id, rule_id, rank, type)
              VALUES (1, 1, 0, 'ModerateMessage');
         INSERT INTO moderation_action__moderate_message (action_id) VALUES (1);
         INSERT INTO moderation_conditions (id, rule_id, parent_id, rank, type)
              VALUES (1, 1, NULL, 0, 'FlaggedByOpenAiInstruction');
         INSERT INTO moderation_condition__flagged_by_openai_instruction
              (condition_id, api_key, model, instruction, max_attempts, retry_delay_seconds)
              VALUES (1, 'sk-proj-abc', 'gpt-4.1-mini', 'Match ads.', 2, 4);",
    )
    .unwrap();

    apply_through(&mut conn, usize::MAX).unwrap();
    let conn = Arc::new(Mutex::new(conn));
    let repo =
        crate::infrastructure::adapters::moderator_repo_sqlite::SqliteModerationRepository::new(
            conn.clone(),
        );
    use crate::domain::moderator::ports::ModerationCondition;
    let rules = repo.get_group_rules(&8).await.unwrap();
    assert_eq!(
        RuleDraft::from(rules[0].clone()).condition.unwrap(),
        ModerationCondition::FlaggedByOpenRouterInstruction(FlaggedByOpenRouterInstruction {
            api_key: "sk-proj-abc".to_string(),
            model: "openai/gpt-4.1-mini".to_string(),
            instruction: "Match ads.".to_string(),
            context_messages: 0,
        })
    );

    // Deleting the group still reaches the renamed table.
    let guard = conn.lock().unwrap();
    guard
        .execute("DELETE FROM moderation_groups WHERE group_id = 8", [])
        .unwrap();
    let left: i64 = guard
        .query_row(
            "SELECT COUNT(*) FROM moderation_condition__flagged_by_openrouter_instruction",
            [],
            |row| row.get(0),
        )
        .unwrap();
    assert_eq!(left, 0);
}

/// 0040 takes the owner's settings off the AI conditions (US-E25, US-E26): the
/// OpenAI key an owner entered is deleted, the categories stay, and the retry
/// settings go from both conditions while the rest of the OpenRouter condition,
/// its key included, stays.
#[tokio::test]
async fn test_0040_deletes_the_openai_keys_and_the_retry_settings_and_keeps_the_rest() {
    let mut conn = Connection::open_in_memory().unwrap();
    conn.execute_batch("PRAGMA foreign_keys = ON;").unwrap();
    apply_through(&mut conn, 39).unwrap();
    conn.execute_batch(
        "INSERT INTO moderation_groups (group_id, messenger_group_id, owner_id, group_name)
              VALUES (8, 800, 80, 'Group');
         INSERT INTO moderation_rules (id, group_id, rank) VALUES (1, 8, 0);
         INSERT INTO moderation_actions (id, rule_id, rank, type)
              VALUES (1, 1, 0, 'ModerateMessage');
         INSERT INTO moderation_action__moderate_message (action_id) VALUES (1);
         INSERT INTO moderation_conditions (id, rule_id, parent_id, rank, type)
              VALUES (1, 1, NULL, 0, 'All'),
                     (2, 1, 1, 0, 'FlaggedByOmniModeration'),
                     (3, 1, 1, 1, 'FlaggedByOpenRouterInstruction');
         INSERT INTO moderation_condition__flagged_by_omni_moderation
              (condition_id, api_key, max_attempts, retry_delay_seconds)
              VALUES (2, 'sk-proj-secret', 2, 4);
         INSERT INTO moderation_condition__flagged_by_omni_moderation__categories
              (condition_id, category, min_score_percent)
              VALUES (2, 'hate', NULL), (2, 'violence', 80);
         INSERT INTO moderation_condition__flagged_by_openrouter_instruction
              (condition_id, api_key, model, instruction, context_messages, max_attempts, retry_delay_seconds)
              VALUES (3, 'sk-or-v1-abc', 'openai/gpt-4o-mini', 'Match ads.', 2, 5, 7);",
    )
    .unwrap();

    apply(&mut conn).unwrap();

    let omni_tables: i64 = conn
        .query_row(
            "SELECT COUNT(*) FROM sqlite_master WHERE name = 'moderation_condition__flagged_by_omni_moderation'",
            [],
            |row| row.get(0),
        )
        .unwrap();
    assert_eq!(omni_tables, 0, "the OpenAI keys are deleted with their table");
    let categories: Vec<(String, Option<i64>)> = conn
        .prepare(
            "SELECT category, min_score_percent
               FROM moderation_condition__flagged_by_omni_moderation__categories
              ORDER BY category",
        )
        .unwrap()
        .query_map([], |row| Ok((row.get(0)?, row.get(1)?)))
        .unwrap()
        .collect::<Result<_, _>>()
        .unwrap();
    assert_eq!(
        categories,
        vec![("hate".to_string(), None), ("violence".to_string(), Some(80))]
    );
    let instruction: (String, String, String, i64) = conn
        .query_row(
            "SELECT api_key, model, instruction, context_messages
               FROM moderation_condition__flagged_by_openrouter_instruction",
            [],
            |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?)),
        )
        .unwrap();
    assert_eq!(
        instruction,
        (
            "sk-or-v1-abc".to_string(),
            "openai/gpt-4o-mini".to_string(),
            "Match ads.".to_string(),
            2
        )
    );
    let retry_columns: i64 = conn
        .query_row(
            "SELECT COUNT(*) FROM pragma_table_info('moderation_condition__flagged_by_openrouter_instruction')
              WHERE name IN ('max_attempts', 'retry_delay_seconds')",
            [],
            |row| row.get(0),
        )
        .unwrap();
    assert_eq!(retry_columns, 0);
}

/// 0027 gives `SetAuthorObserver` a duration. Restrictions saved before it
/// were indefinite, so they have to come out as `duration_minutes = 0`.
#[tokio::test]
async fn test_0027_keeps_existing_observer_restrictions_indefinite() {
    let mut conn = Connection::open_in_memory().unwrap();
    conn.execute_batch("PRAGMA foreign_keys = ON;").unwrap();
    apply_through(&mut conn, 26).unwrap();

    conn.execute_batch(
        "INSERT INTO moderation_groups (group_id, messenger_group_id, owner_id, group_name)
              VALUES (12, 1200, 120, 'Observer Group');
         INSERT INTO moderation_rules (id, group_id, rank) VALUES (1, 12, 0);
         INSERT INTO moderation_conditions (id, rule_id, parent_id, rank, type)
              VALUES (1, 1, NULL, 0, 'ContainsWords');
         INSERT INTO moderation_condition__contains_words__keywords VALUES (1, 'alpha');
         INSERT INTO moderation_actions (id, rule_id, rank, type)
              VALUES (1, 1, 0, 'SetAuthorObserver');
         INSERT INTO moderation_action__set_author_observer (action_id) VALUES (1);",
    )
    .unwrap();

    apply(&mut conn).unwrap();

    let conn = Arc::new(Mutex::new(conn));
    let repo =
        crate::infrastructure::adapters::moderator_repo_sqlite::SqliteModerationRepository::new(
            conn.clone(),
        );
    use crate::domain::moderator::ports::ModerationAction;
    let loaded = repo.get_group_rules(&12).await.unwrap();
    assert_eq!(
        RuleDraft::from(loaded[0].clone()).actions,
        vec![ModerationAction::SetAuthorObserver(SetAuthorObserver {
            duration_minutes: 0
        })]
    );
}

/// Every table, index and trigger, as `CREATE` statements, each table followed
/// by its indexes and triggers.
fn schema(conn: &Connection) -> String {
    let version: i64 = conn
        .query_row("PRAGMA user_version", [], |r| r.get(0))
        .expect("user_version");
    let mut statement = conn
        .prepare(
            "SELECT sql FROM sqlite_master
             WHERE sql IS NOT NULL AND name NOT LIKE 'sqlite_%'
             ORDER BY tbl_name,
                      CASE type WHEN 'table' THEN 0 WHEN 'index' THEN 1 ELSE 2 END,
                      name",
        )
        .expect("schema query");
    let statements = statement
        .query_map([], |row| row.get::<_, String>(0))
        .expect("schema rows")
        .map(|r| r.expect("schema row"))
        .collect::<Vec<_>>();
    format!(
        "-- user_version {version}\n\n{};\n",
        statements.join(";\n\n")
    )
}

const SCHEMA_BEGIN: &str = "<!-- schema:begin -->\n```sql\n";
const SCHEMA_END: &str = "```\n<!-- schema:end -->";

/// The *Schema* section of the design document is the whole schema the
/// migrations produce, so a change to the schema shows in review as a whole,
/// not only as the new migration's delta, and the document cannot fall behind.
#[tokio::test]
async fn the_design_shows_the_schema_the_migrations_produce() {
    let conn = crate::infrastructure::test_db::test_db().await;
    let actual = schema(&conn.lock().expect("lock"));
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../design/README.md");
    let design = std::fs::read_to_string(path).expect("design/README.md");
    let begin = design
        .find(SCHEMA_BEGIN)
        .expect("the schema's begin marker")
        + SCHEMA_BEGIN.len();
    let end = design.find(SCHEMA_END).expect("the schema's end marker");
    if std::env::var_os("UPDATE_SCHEMA").is_some() {
        let updated = format!("{}{actual}{}", &design[..begin], &design[end..]);
        std::fs::write(path, updated).expect("write design/README.md");
        return;
    }
    assert!(
        design[begin..end] == actual,
        "design/README.md *Schema* is not the schema the migrations produce: \
         run `UPDATE_SCHEMA=1 cargo test schema`"
    );
}

/// 0038 moves what the group's mode said onto each rule's two switches, `enabled`
/// (its actions) and `notify` (its notifications), and drops the mode (US-G13,
/// US-G19). A group that notified keeps every rule as it was; one that was
/// silent has its rules act without telling; one that was dry has its rules only
/// tell; and a rule that was off, whatever the mode, stays fully off, as it was
/// never checked.
#[tokio::test]
async fn test_0038_moves_the_groups_mode_onto_its_rules() {
    let mut conn = Connection::open_in_memory().unwrap();
    conn.execute_batch("PRAGMA foreign_keys = ON;").unwrap();
    apply_through(&mut conn, 37).unwrap();
    conn.execute_batch(
        "INSERT INTO moderation_groups (group_id, messenger_group_id, owner_id, group_name, mode)
         VALUES (1, 100, 10, 'Notified', 'notifications'),
                (2, 200, 10, 'Silent', 'silent'),
                (3, 300, 10, 'Dry', 'dry');
         INSERT INTO moderation_rules (id, group_id, rank, enabled)
         VALUES (11, 1, 0, 1), (12, 1, 1, 0),
                (21, 2, 0, 1), (22, 2, 1, 0),
                (31, 3, 0, 1), (32, 3, 1, 0);",
    )
    .unwrap();
    apply(&mut conn).unwrap();

    let switches: Vec<(i64, bool, bool)> = conn
        .prepare("SELECT id, enabled, notify FROM moderation_rules ORDER BY id")
        .unwrap()
        .query_map([], |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)))
        .unwrap()
        .collect::<Result<_, _>>()
        .unwrap();
    assert_eq!(
        switches,
        vec![
            (11, true, true),
            (12, false, false),
            (21, true, false),
            (22, false, false),
            (31, false, true),
            (32, false, false),
        ]
    );

    // The group has no mode column any more.
    let columns: Vec<String> = conn
        .prepare("SELECT name FROM pragma_table_info('moderation_groups')")
        .unwrap()
        .query_map([], |row| row.get(0))
        .unwrap()
        .collect::<Result<_, _>>()
        .unwrap();
    assert!(!columns.contains(&"mode".to_string()), "{columns:?}");

    // A rule saved from now on is on and tells, until a switch is turned off.
    conn.execute(
        "INSERT INTO moderation_rules (id, group_id, rank) VALUES (41, 1, 2)",
        [],
    )
    .unwrap();
    let new: (bool, bool) = conn
        .query_row(
            "SELECT enabled, notify FROM moderation_rules WHERE id = 41",
            [],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .unwrap();
    assert_eq!(new, (true, true));
}

/// 0039 stores the text of a message to the member. No story states this constraint:
/// the text a rule may hold, 1 to 1000 characters (US-F5, US-C2), is held by the
/// database as well, so a row written by any other path cannot hold what a rule may
/// not, and the length is counted in characters, as the rule counts it.
#[tokio::test]
async fn test_0039_holds_a_message_to_the_member_of_1_to_1000_characters() {
    let mut conn = Connection::open_in_memory().unwrap();
    conn.execute_batch("PRAGMA foreign_keys = ON;").unwrap();
    apply(&mut conn).unwrap();
    conn.execute_batch(
        "INSERT INTO moderation_groups (group_id, messenger_group_id, owner_id, group_name)
         VALUES (1, 100, 10, 'Group');
         INSERT INTO moderation_rules (id, group_id, rank) VALUES (1, 1, 0);
         INSERT INTO moderation_actions (id, rule_id, rank, type)
         VALUES (1, 1, 0, 'SendMemberMessage'), (2, 1, 1, 'SendMemberMessage'),
                (3, 1, 2, 'SendMemberMessage'), (4, 1, 3, 'SendMemberMessage'),
                (5, 1, 4, 'SendMemberMessage');",
    )
    .unwrap();
    let insert = |id: i64, text: &str| {
        conn.execute(
            "INSERT INTO moderation_action__send_member_message (action_id, text) VALUES (?1, ?2)",
            rusqlite::params![id, text],
        )
    };
    insert(1, "x").unwrap();
    insert(2, &"я".repeat(1000)).unwrap();
    assert!(insert(3, "").is_err(), "an empty text");
    assert!(insert(4, &"x".repeat(1001)).is_err(), "1001 characters");
    assert!(
        conn.execute(
            "INSERT INTO moderation_action__send_member_message (action_id) VALUES (5)",
            [],
        )
        .is_err(),
        "no text"
    );
}

/// 0039 hangs the text off its action, so it goes with the rule and with the group
/// (US-B6).
#[tokio::test]
async fn test_0039_the_text_goes_with_its_action() {
    let mut conn = Connection::open_in_memory().unwrap();
    conn.execute_batch("PRAGMA foreign_keys = ON;").unwrap();
    apply(&mut conn).unwrap();
    conn.execute_batch(
        "INSERT INTO moderation_groups (group_id, messenger_group_id, owner_id, group_name)
         VALUES (1, 100, 10, 'Group');
         INSERT INTO moderation_rules (id, group_id, rank) VALUES (1, 1, 0);
         INSERT INTO moderation_actions (id, rule_id, rank, type) VALUES (1, 1, 0, 'SendMemberMessage');
         INSERT INTO moderation_action__send_member_message (action_id, text) VALUES (1, 'hi');",
    )
    .unwrap();
    conn.execute("DELETE FROM moderation_groups WHERE group_id = 1", [])
        .unwrap();
    let left: i64 = conn
        .query_row(
            "SELECT COUNT(*) FROM moderation_action__send_member_message",
            [],
            |row| row.get(0),
        )
        .unwrap();
    assert_eq!(left, 0);
}
