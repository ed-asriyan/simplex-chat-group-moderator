//! The groups, their owners and their rules: every condition and action comes back as it was saved, in its order, with both switches, and a forgotten group takes its rules with it. [US-B6, US-C1, US-G13, US-G19]

use crate::db::*;
use storage::ports::RuleDraft;
use storage::ports::*;
use storage::ports::{
    AuthorHitsCharacterRateLimit, AuthorHitsLineRateLimit, AuthorHitsMessageRateLimit,
    AuthorHitsModerationRateLimit, AuthorJoinedRecently, ContainsFile, ContainsImage,
    ContainsInvisibleCharacters, ContainsLinksInList, ContainsLinksOutsideList,
    ContainsLinksOutsideTop100, ContainsRepeatedSequence, ContainsVideo, ContainsVoiceMessage,
    ContainsWords, ExceedsMaxCharacters, ExceedsMaxLines, ExceedsMaxWords, FlaggedByOmniModeration,
    FlaggedByOpenRouterInstruction, GroupHitsCharacterRateLimit, GroupHitsLineRateLimit,
    GroupHitsMessageRateLimit, IsBlank, MatchesExactMessage, MatchesRegex,
};
use storage::ports::{KickAuthor, ModerateMessage, SendMemberMessage, SetAuthorObserver};

// ---------------------------------------------------------------------------
// Persistence round-trips
//
// Condition limits and normalization are `moderator`'s job; what matters here is that a condition survives
// a save/load cycle unchanged, including its child-table entries.
// ---------------------------------------------------------------------------

async fn repo_with_group(messenger_group_id: i64) -> (Repo, i64) {
    let db = db().await;
    let repo = Repo(db.clone());
    let group_id = repo
        .save_owner(&messenger_group_id, "Round Trip Test Group", &42)
        .await
        .unwrap();
    (repo, group_id)
}

async fn assert_round_trips(messenger_group_id: i64, condition: ModerationCondition) {
    let (repo, group_id) = repo_with_group(messenger_group_id).await;
    let rules = vec![message_rule(
        vec![ModerationAction::ModerateMessage(ModerateMessage {})],
        condition,
    )];

    repo.set_group_rules(&group_id, &rules).await.unwrap();

    let loaded = repo.get_group_rules(&group_id).await.unwrap();
    assert_eq!(loaded.len(), 1);
    assert_eq!(loaded[0], rules[0]);
}

// ---------------------------------------------------------------------------
// FlaggedByOmniModeration
// ---------------------------------------------------------------------------

use storage::ports::{CategoryTrigger, OpenAiCategoryTriggers};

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

use storage::ports::Trigger;
use storage::ports::{MemberNameContainsLinksOutsideList, MemberNameContainsWords};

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

#[tokio::test]
async fn test_save_and_load_rate_limit_rules() {
    let db = db().await;

    let repo = Repo(db.clone());
    let messenger_group_id = 1001;
    let owner_id = 456;
    let group_id = repo
        .save_owner(&messenger_group_id, "Rate Limit Test Group", &owner_id)
        .await
        .unwrap();

    let rules = vec![
        message_rule(
            vec![ModerationAction::ModerateMessage(ModerateMessage {})],
            ModerationCondition::AuthorHitsMessageRateLimit(AuthorHitsMessageRateLimit {
                message_count: 3,
                time_window_minutes: 1,
            }),
        ),
        message_rule(
            vec![
                ModerationAction::ModerateMessage(ModerateMessage {}),
                ModerationAction::KickAuthor(KickAuthor {
                    delete_all_messages: false,
                }),
            ],
            ModerationCondition::AuthorHitsMessageRateLimit(AuthorHitsMessageRateLimit {
                message_count: 10,
                time_window_minutes: 60,
            }),
        ),
    ];

    repo.set_group_rules(&group_id, &rules).await.unwrap();

    let loaded = repo.get_group_rules(&group_id).await.unwrap();
    assert_eq!(loaded.len(), 2);
    assert_eq!(loaded[0], rules[0]);
    assert_eq!(loaded[1], rules[1]);
}

/// The line rate limit carries a third setting, the wrap width, which must come
/// back with the rest of it — including from inside a composite.
#[tokio::test]
async fn test_round_trips_line_rate_limit_settings() {
    let db = db().await;

    let repo = Repo(db.clone());
    let group_id = repo
        .save_owner(&1002, "Line Rate Limit Group", &456)
        .await
        .unwrap();

    let rules = vec![message_rule(
        vec![ModerationAction::ModerateMessage(ModerateMessage {})],
        ModerationCondition::All {
            conditions: vec![
                ModerationCondition::AuthorHitsLineRateLimit(AuthorHitsLineRateLimit {
                    line_count: 30,
                    time_window_minutes: 5,
                    chars_per_line: 40,
                }),
                ModerationCondition::Not {
                    condition: Box::new(ModerationCondition::AuthorHitsLineRateLimit(
                        AuthorHitsLineRateLimit {
                            line_count: 100,
                            time_window_minutes: 60,
                            chars_per_line: 0,
                        },
                    )),
                },
            ],
        },
    )];

    repo.set_group_rules(&group_id, &rules).await.unwrap();

    let loaded = repo.get_group_rules(&group_id).await.unwrap();
    assert_eq!(loaded.len(), 1);
    assert_eq!(loaded[0], rules[0]);
}

/// The group-wide rate limits have tables of their own, apart from the
/// author's; each has to come back with its settings, nested or not.
#[tokio::test]
async fn test_round_trips_group_rate_limit_settings() {
    let db = db().await;

    let repo = Repo(db.clone());
    let group_id = repo
        .save_owner(&1003, "Group Rate Limit Group", &456)
        .await
        .unwrap();

    let rules = vec![
        message_rule(
            vec![ModerationAction::ModerateMessage(ModerateMessage {})],
            ModerationCondition::GroupHitsMessageRateLimit(GroupHitsMessageRateLimit {
                message_count: 50,
                time_window_minutes: 1,
            }),
        ),
        message_rule(
            vec![ModerationAction::ModerateMessage(ModerateMessage {})],
            ModerationCondition::Any {
                conditions: vec![
                    ModerationCondition::GroupHitsCharacterRateLimit(GroupHitsCharacterRateLimit {
                        character_count: 10000,
                        time_window_minutes: 5,
                    }),
                    ModerationCondition::GroupHitsLineRateLimit(GroupHitsLineRateLimit {
                        line_count: 200,
                        time_window_minutes: 10,
                        chars_per_line: 40,
                    }),
                ],
            },
        ),
    ];

    repo.set_group_rules(&group_id, &rules).await.unwrap();

    let loaded = repo.get_group_rules(&group_id).await.unwrap();
    assert_eq!(loaded.len(), 2);
    assert_eq!(loaded[0], rules[0]);
    assert_eq!(loaded[1], rules[1]);
}

#[tokio::test]
async fn test_round_trips_condition_with_a_child_table() {
    assert_round_trips(
        2001,
        ModerationCondition::ContainsWords(ContainsWords {
            keywords: vec!["alpha".to_string(), "beta".to_string()],
        }),
    )
    .await;
}

#[tokio::test]
async fn test_round_trips_condition_with_settings_columns() {
    assert_round_trips(
        2002,
        ModerationCondition::ExceedsMaxLines(ExceedsMaxLines {
            max_lines: 5,
            chars_per_line: 35,
        }),
    )
    .await;
}

#[tokio::test]
async fn test_round_trips_every_message_shape_condition() {
    // Two of them have no parameters and so no table of their own: the type
    // tag in the registry has to be enough to bring them back.
    assert_round_trips(
        2008,
        ModerationCondition::Any {
            conditions: vec![
                ModerationCondition::IsBlank(IsBlank {}),
                ModerationCondition::ContainsInvisibleCharacters(ContainsInvisibleCharacters {}),
                ModerationCondition::ExceedsMaxCharacters(ExceedsMaxCharacters {
                    max_characters: 100,
                }),
                ModerationCondition::ExceedsMaxWords(ExceedsMaxWords { max_words: 20 }),
                ModerationCondition::ExceedsMaxLines(ExceedsMaxLines {
                    max_lines: 5,
                    chars_per_line: 0,
                }),
            ],
        },
    )
    .await;
}

#[tokio::test]
async fn test_round_trips_every_attachment_condition() {
    // None of them has parameters, so the type tag in the registry is all
    // there is to tell the four apart.
    assert_round_trips(
        2012,
        ModerationCondition::Any {
            conditions: vec![
                ModerationCondition::ContainsImage(ContainsImage {}),
                ModerationCondition::ContainsVideo(ContainsVideo {}),
                ModerationCondition::ContainsVoiceMessage(ContainsVoiceMessage {}),
                ModerationCondition::ContainsFile(ContainsFile {}),
            ],
        },
    )
    .await;
}

#[tokio::test]
async fn test_round_trips_every_link_condition() {
    assert_round_trips(
        2009,
        ModerationCondition::Any {
            conditions: vec![
                ModerationCondition::ContainsLinksInList(ContainsLinksInList {
                    domains: vec!["spam.com".to_string()],
                }),
                ModerationCondition::ContainsLinksOutsideList(ContainsLinksOutsideList {
                    domains: vec!["ok.com".to_string()],
                }),
                ModerationCondition::ContainsLinksOutsideTop100(ContainsLinksOutsideTop100 {
                    domains: vec!["extra.com".to_string()],
                }),
            ],
        },
    )
    .await;
}

#[tokio::test]
async fn test_round_trips_author_activity_conditions() {
    assert_round_trips(
        2010,
        ModerationCondition::All {
            conditions: vec![
                ModerationCondition::AuthorHitsMessageRateLimit(AuthorHitsMessageRateLimit {
                    message_count: 5,
                    time_window_minutes: 2,
                }),
                ModerationCondition::AuthorHitsCharacterRateLimit(AuthorHitsCharacterRateLimit {
                    character_count: 2000,
                    time_window_minutes: 5,
                }),
                ModerationCondition::AuthorHitsModerationRateLimit(AuthorHitsModerationRateLimit {
                    message_count: 3,
                    time_window_minutes: 60,
                }),
            ],
        },
    )
    .await;
}

/// The two rate limits are different conditions with different tables: a rule
/// using both must come back with both, not with one read into the other.
#[tokio::test]
async fn test_round_trips_both_rate_limits_side_by_side() {
    assert_round_trips(
        2011,
        ModerationCondition::Any {
            conditions: vec![
                ModerationCondition::AuthorHitsMessageRateLimit(AuthorHitsMessageRateLimit {
                    message_count: 10,
                    time_window_minutes: 1,
                }),
                ModerationCondition::AuthorHitsCharacterRateLimit(AuthorHitsCharacterRateLimit {
                    character_count: 10,
                    time_window_minutes: 1,
                }),
            ],
        },
    )
    .await;
}

#[tokio::test]
async fn test_round_trips_regex_patterns() {
    assert_round_trips(
        2003,
        ModerationCondition::MatchesRegex(MatchesRegex {
            patterns: vec![r" {5,}".to_string(), r"\d{3}-\d{4}".to_string()],
        }),
    )
    .await;
}

#[tokio::test]
async fn test_round_trips_repeated_sequence_settings() {
    assert_round_trips(
        2006,
        ModerationCondition::ContainsRepeatedSequence(ContainsRepeatedSequence {
            min_repeats: 5,
            min_length: 2,
        }),
    )
    .await;
}

#[tokio::test]
async fn test_round_trips_author_joined_recently_settings() {
    assert_round_trips(
        2007,
        ModerationCondition::AuthorJoinedRecently(AuthorJoinedRecently {
            time_window_minutes: 45,
        }),
    )
    .await;
}

#[tokio::test]
async fn test_round_trips_a_nested_condition_tree() {
    assert_round_trips(
        2004,
        ModerationCondition::All {
            conditions: vec![
                ModerationCondition::Any {
                    conditions: vec![
                        ModerationCondition::ContainsWords(ContainsWords {
                            keywords: vec!["alpha".to_string()],
                        }),
                        ModerationCondition::MatchesRegex(MatchesRegex {
                            patterns: vec![r"\d{3}".to_string()],
                        }),
                    ],
                },
                ModerationCondition::Not {
                    condition: Box::new(ModerationCondition::ContainsLinksOutsideList(
                        ContainsLinksOutsideList {
                            domains: vec!["ok.com".to_string()],
                        },
                    )),
                },
                ModerationCondition::AuthorHitsMessageRateLimit(AuthorHitsMessageRateLimit {
                    message_count: 5,
                    time_window_minutes: 2,
                }),
            ],
        },
    )
    .await;
}

#[tokio::test]
async fn test_preserves_sibling_order_within_a_composite() {
    // Children of a composite are ordered by `rank`, not by id or type, so a
    // composite whose children would sort differently under any other key still
    // comes back in the order it was written.
    assert_round_trips(
        2005,
        ModerationCondition::All {
            conditions: vec![
                ModerationCondition::MatchesRegex(MatchesRegex {
                    patterns: vec!["z".to_string()],
                }),
                ModerationCondition::ContainsWords(ContainsWords {
                    keywords: vec!["a".to_string()],
                }),
                ModerationCondition::MatchesExactMessage(MatchesExactMessage {
                    messages: vec!["m".to_string()],
                    case_sensitive: false,
                }),
            ],
        },
    )
    .await;
}

// US-B1, US-C1, US-B4, US-G13, US-G13d, US-G19, US-G19c: a new group has no rules, a rule is stored with its two switches, every
// combination of them comes back as it went in, and a rule with none turned off
// is stored as one that is on and tells.
#[tokio::test]
async fn test_round_trips_each_rules_two_switches() {
    let (repo, group_id) = repo_with_group(2010).await;
    let rule = || {
        message_rule(
            vec![ModerationAction::ModerateMessage(ModerateMessage {})],
            ModerationCondition::IsBlank(IsBlank {}),
        )
    };

    // A new group has no rules.
    assert!(repo.get_group_rules(&group_id).await.unwrap().is_empty());

    let rules = vec![
        switched(rule(), true, true),
        switched(rule(), false, true),
        switched(rule(), true, false),
        switched(rule(), false, false),
    ];
    repo.set_group_rules(&group_id, &rules).await.unwrap();

    let loaded = repo.get_group_rules(&group_id).await.unwrap();
    assert_eq!(loaded, rules);
    let flags: Vec<(bool, bool)> = loaded.iter().map(|r| (r.enabled, r.notify)).collect();
    assert_eq!(
        flags,
        vec![(true, true), (false, true), (true, false), (false, false)]
    );
    // The group is there, with no mode of its own to read.
    let group = repo
        .get_group_by_messenger_id(&2010)
        .await
        .unwrap()
        .unwrap();
    assert_eq!(group.id, group_id);
}

#[tokio::test]
async fn test_preserves_rule_order() {
    let (repo, group_id) = repo_with_group(2006).await;
    let rules: Vec<RuleDraft> = ["first", "second", "third", "fourth"]
        .iter()
        .map(|keyword| {
            message_rule(
                vec![ModerationAction::ModerateMessage(ModerateMessage {})],
                ModerationCondition::ContainsWords(ContainsWords {
                    keywords: vec![(*keyword).to_string()],
                }),
            )
        })
        .collect();

    repo.set_group_rules(&group_id, &rules).await.unwrap();

    let loaded = repo.get_group_rules(&group_id).await.unwrap();
    assert_eq!(loaded, rules);
}

#[tokio::test]
async fn test_preserves_action_order_within_a_rule() {
    let (repo, group_id) = repo_with_group(2008).await;
    let rules = vec![message_rule(
        vec![
            ModerationAction::SetAuthorObserver(SetAuthorObserver {
                duration_minutes: 0,
            }),
            ModerationAction::ModerateMessage(ModerateMessage {}),
            ModerationAction::KickAuthor(KickAuthor {
                delete_all_messages: false,
            }),
        ],
        ModerationCondition::ContainsWords(ContainsWords {
            keywords: vec!["alpha".to_string()],
        }),
    )];

    repo.set_group_rules(&group_id, &rules).await.unwrap();

    let loaded = repo.get_group_rules(&group_id).await.unwrap();
    assert_eq!(loaded.len(), 1);
    // The rank column, not the insertion order of the rows, is what restores
    // the order the actions are executed in.
    assert_eq!(loaded[0], rules[0]);
}

#[tokio::test]
async fn test_round_trips_observer_duration() {
    let (repo, group_id) = repo_with_group(2008).await;
    let rules = vec![
        message_rule(
            vec![ModerationAction::SetAuthorObserver(SetAuthorObserver {
                duration_minutes: 90,
            })],
            ModerationCondition::ContainsWords(ContainsWords {
                keywords: vec!["alpha".to_string()],
            }),
        ),
        message_rule(
            vec![ModerationAction::SetAuthorObserver(SetAuthorObserver {
                duration_minutes: 0,
            })],
            ModerationCondition::ContainsWords(ContainsWords {
                keywords: vec!["beta".to_string()],
            }),
        ),
    ];
    repo.set_group_rules(&group_id, &rules).await.unwrap();

    let loaded = repo.get_group_rules(&group_id).await.unwrap();
    let actions: Vec<Vec<ModerationAction>> = loaded.into_iter().map(|r| r.actions).collect();
    assert_eq!(
        actions,
        vec![
            vec![ModerationAction::SetAuthorObserver(SetAuthorObserver {
                duration_minutes: 90
            })],
            vec![ModerationAction::SetAuthorObserver(SetAuthorObserver {
                duration_minutes: 0
            })],
        ]
    );
}

#[tokio::test]
async fn test_round_trips_openai_moderation_condition() {
    assert_round_trips(2101, openai_condition("sk-proj-abc")).await;
}

#[tokio::test]
async fn test_round_trips_openai_moderation_condition_with_every_category_on() {
    assert_round_trips(
        2102,
        ModerationCondition::FlaggedByOmniModeration(FlaggedByOmniModeration {
            retry: Default::default(),
            api_key: "sk-proj-abc".to_string(),
            triggers: every_category(CategoryTrigger::OpenAiDecides),
        }),
    )
    .await;
}

#[tokio::test]
async fn test_round_trips_two_openai_conditions_with_different_keys_in_one_tree() {
    assert_round_trips(
        2103,
        ModerationCondition::Any {
            conditions: vec![
                openai_condition("sk-one"),
                ModerationCondition::Not {
                    condition: Box::new(openai_condition("sk-two")),
                },
            ],
        },
    )
    .await;
}

#[tokio::test]
async fn test_round_trips_openrouter_instruction_condition() {
    assert_round_trips(2201, instructed("sk-or-v1-abc", "openai/gpt-4o-mini")).await;
}

#[tokio::test]
async fn test_round_trips_openrouter_instruction_beside_omni_moderation_in_one_tree() {
    assert_round_trips(
        2202,
        ModerationCondition::All {
            conditions: vec![
                openai_condition("sk-one"),
                ModerationCondition::Not {
                    condition: Box::new(instructed("sk-or-two", "google/gemini-2.5-flash-lite")),
                },
            ],
        },
    )
    .await;
}

// US-E31b, US-E31c
#[tokio::test]
async fn test_round_trips_the_condition_on_words_in_a_name() {
    assert_round_trips(3001, casino()).await;
}

// US-E32b, US-E32c
#[tokio::test]
async fn test_round_trips_the_condition_on_links_in_a_name() {
    assert_round_trips(
        3002,
        ModerationCondition::MemberNameContainsLinksOutsideList(
            MemberNameContainsLinksOutsideList {
                domains: vec!["simplex.chat".to_string(), "example.org".to_string()],
            },
        ),
    )
    .await;
    // An empty list is a rule too: any link matches.
    assert_round_trips(
        3003,
        ModerationCondition::MemberNameContainsLinksOutsideList(
            MemberNameContainsLinksOutsideList { domains: vec![] },
        ),
    )
    .await;
}

// US-C1, US-G13, US-G13d: a rule's name, its trigger and its switch are stored with it.
#[tokio::test]
async fn test_round_trips_a_rules_name_trigger_and_switch() {
    let (repo, group_id) = repo_with_group(3004).await;
    let rules = vec![
        named(
            message_rule(
                vec![ModerationAction::ModerateMessage(ModerateMessage {})],
                ModerationCondition::ContainsWords(ContainsWords {
                    keywords: vec!["spam".to_string()],
                }),
            ),
            "Banned words",
            true,
        ),
        named(join_rule(vec![kick()], Some(casino())), "Spam names", false),
        message_rule(
            vec![ModerationAction::ModerateMessage(ModerateMessage {})],
            ModerationCondition::IsBlank(IsBlank {}),
        ),
    ];
    repo.set_group_rules(&group_id, &rules).await.unwrap();

    let loaded = repo.get_group_rules(&group_id).await.unwrap();
    assert_eq!(loaded, rules);
    assert_eq!(loaded[0].name.as_deref(), Some("Banned words"));
    assert_eq!(loaded[1].trigger, Trigger::MemberJoined);
    assert!(!loaded[1].enabled);
    assert_eq!(loaded[2].name, None);
    assert!(loaded[2].enabled);
}

// US-D1, US-D6: one order across both triggers, each trigger's rules keeping theirs.
#[tokio::test]
async fn test_preserves_the_order_of_rules_of_both_triggers() {
    let (repo, group_id) = repo_with_group(3006).await;
    let message = |keyword: &str| {
        message_rule(
            vec![ModerationAction::ModerateMessage(ModerateMessage {})],
            ModerationCondition::ContainsWords(ContainsWords {
                keywords: vec![keyword.to_string()],
            }),
        )
    };
    let rules = vec![
        message("a"),
        join_rule(vec![kick()], None),
        message("b"),
        named(join_rule(vec![kick()], Some(casino())), "Names", true),
    ];
    repo.set_group_rules(&group_id, &rules).await.unwrap();
    assert_eq!(repo.get_group_rules(&group_id).await.unwrap(), rules);
}

// US-B4, US-G13, US-G13d: the rules a group has are all handed back, those turned off
// included — the bot skips them when it checks, it does not forget them.
#[tokio::test]
async fn test_a_rule_that_is_off_is_still_in_the_configuration_and_in_the_rules() {
    let (repo, group_id) = repo_with_group(3007).await;
    let off = named(join_rule(vec![kick()], None), "Everyone out", false);
    repo.set_group_rules(&group_id, &[off.clone()])
        .await
        .unwrap();
    assert_eq!(
        repo.get_group_rules(&group_id).await.unwrap(),
        vec![off.clone()]
    );
    let owned = repo.get_group_rules_by_messenger_id(&3007).await.unwrap();
    assert_eq!(owned.len(), 1);
    assert_eq!(owned[0], off);
}

// US-F5: the text comes back exactly as the owner wrote it: lines, Markdown, quotes
// and non-Latin letters included, at the longest it may be.
#[tokio::test]
async fn test_round_trips_the_text_of_a_message_to_the_member() {
    let (repo, group_id) = repo_with_group(2100).await;
    let texts = [
        "Your message was removed: no spam here.\nPlease read the pinned rules.".to_string(),
        "  **Bold**, _italic_, 'quoted', \"double\", {name}, 100% \\ done  ".to_string(),
        "Привет! 🙂".to_string(),
        "я".repeat(1000),
    ];
    let rules: Vec<RuleDraft> = texts
        .iter()
        .map(|text| message_rule(vec![sending(text)], spam_words()))
        .collect();
    repo.set_group_rules(&group_id, &rules).await.unwrap();

    let loaded = repo.get_group_rules(&group_id).await.unwrap();
    assert_eq!(loaded, rules);
    let loaded_texts: Vec<Vec<ModerationAction>> = loaded.into_iter().map(|r| r.actions).collect();
    assert_eq!(
        loaded_texts,
        texts.iter().map(|t| vec![sending(t)]).collect::<Vec<_>>()
    );
}

// US-F4, US-F4b, US-F5: the actions of a rule come back in the order they were saved in, the
// message to the member first.
#[tokio::test]
async fn test_a_message_to_the_member_keeps_its_place_among_the_actions() {
    let (repo, group_id) = repo_with_group(2101).await;
    let rules = vec![message_rule(
        vec![
            sending("hi"),
            ModerationAction::SetAuthorObserver(SetAuthorObserver {
                duration_minutes: 10,
            }),
            ModerationAction::ModerateMessage(ModerateMessage {}),
            ModerationAction::KickAuthor(KickAuthor {
                delete_all_messages: true,
            }),
        ],
        spam_words(),
    )];
    repo.set_group_rules(&group_id, &rules).await.unwrap();

    let loaded = repo.get_group_rules(&group_id).await.unwrap();
    assert_eq!(loaded, rules);
    assert_eq!(loaded[0].actions[0], sending("hi"));
}

/// Every category set to `trigger`.
fn every_category(trigger: CategoryTrigger) -> OpenAiCategoryTriggers {
    OpenAiCategoryTriggers {
        sexual: trigger,
        sexual_minors: trigger,
        harassment: trigger,
        harassment_threatening: trigger,
        hate: trigger,
        hate_threatening: trigger,
        illicit: trigger,
        illicit_violent: trigger,
        self_harm: trigger,
        self_harm_intent: trigger,
        self_harm_instructions: trigger,
        violence: trigger,
        violence_graphic: trigger,
    }
}
