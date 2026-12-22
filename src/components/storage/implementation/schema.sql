-- user_version 39

CREATE TABLE "moderation_action__kick_author" (
    action_id           INTEGER PRIMARY KEY
        REFERENCES moderation_actions(id) ON DELETE CASCADE,
    delete_all_messages BOOLEAN NOT NULL DEFAULT 0
);

CREATE TABLE moderation_action__moderate_message (
    action_id INTEGER PRIMARY KEY
        REFERENCES moderation_actions(id) ON DELETE CASCADE
);

CREATE TABLE moderation_action__send_member_message (
    action_id INTEGER PRIMARY KEY
        REFERENCES moderation_actions(id) ON DELETE CASCADE,
    text      TEXT NOT NULL CHECK (length(text) BETWEEN 1 AND 1000)
);

CREATE TABLE "moderation_action__set_author_observer" (
    action_id INTEGER PRIMARY KEY
        REFERENCES moderation_actions(id) ON DELETE CASCADE
, duration_minutes INTEGER NOT NULL DEFAULT 0);

CREATE TABLE moderation_actions (
    id   INTEGER PRIMARY KEY,
    type TEXT NOT NULL
, rule_id INTEGER REFERENCES moderation_rules(id) ON DELETE CASCADE, rank INTEGER NOT NULL DEFAULT 0);

CREATE UNIQUE INDEX idx_moderation_actions_rule_id_rank ON moderation_actions (rule_id, rank);

CREATE TABLE moderation_condition__author_hits_character_rate_limit (
    condition_id        INTEGER PRIMARY KEY REFERENCES moderation_conditions(id) ON DELETE CASCADE,
    character_count     INTEGER NOT NULL,
    time_window_minutes INTEGER NOT NULL
);

CREATE TABLE moderation_condition__author_hits_line_rate_limit (
    condition_id        INTEGER PRIMARY KEY REFERENCES moderation_conditions(id) ON DELETE CASCADE,
    line_count          INTEGER NOT NULL,
    time_window_minutes INTEGER NOT NULL,
    chars_per_line      INTEGER NOT NULL
);

CREATE TABLE "moderation_condition__author_hits_message_rate_limit" (
    condition_id        INTEGER PRIMARY KEY REFERENCES moderation_conditions(id) ON DELETE CASCADE,
    message_count       INTEGER NOT NULL,
    time_window_minutes INTEGER NOT NULL
);

CREATE TABLE "moderation_condition__author_hits_moderation_rate_limit" (
    condition_id        INTEGER PRIMARY KEY REFERENCES moderation_conditions(id) ON DELETE CASCADE,
    message_count       INTEGER NOT NULL,
    time_window_minutes INTEGER NOT NULL
);

CREATE TABLE "moderation_condition__author_joined_recently" (
    condition_id        INTEGER PRIMARY KEY REFERENCES moderation_conditions(id) ON DELETE CASCADE,
    time_window_minutes INTEGER NOT NULL
);

CREATE TABLE "moderation_condition__contains_links_in_list__domains" (
    condition_id INTEGER NOT NULL REFERENCES moderation_conditions(id) ON DELETE CASCADE,
    domain       TEXT    NOT NULL,
    PRIMARY KEY (condition_id, domain)
);

CREATE TABLE "moderation_condition__contains_links_outside_list__domains" (
    condition_id INTEGER NOT NULL REFERENCES moderation_conditions(id) ON DELETE CASCADE,
    domain       TEXT    NOT NULL,
    PRIMARY KEY (condition_id, domain)
);

CREATE TABLE "moderation_condition__contains_links_outside_top100__domains" (
    condition_id INTEGER NOT NULL REFERENCES moderation_conditions(id) ON DELETE CASCADE,
    domain       TEXT    NOT NULL,
    PRIMARY KEY (condition_id, domain)
);

CREATE TABLE moderation_condition__contains_repeated_sequence (
    condition_id INTEGER PRIMARY KEY REFERENCES moderation_conditions(id) ON DELETE CASCADE,
    min_repeats  INTEGER NOT NULL,
    min_length   INTEGER NOT NULL
);

CREATE TABLE "moderation_condition__contains_words__keywords" (
    condition_id INTEGER NOT NULL REFERENCES moderation_conditions(id) ON DELETE CASCADE,
    keyword      TEXT    NOT NULL,
    PRIMARY KEY (condition_id, keyword)
);

CREATE TABLE moderation_condition__exceeds_max_characters (
    condition_id   INTEGER PRIMARY KEY REFERENCES moderation_conditions(id) ON DELETE CASCADE,
    max_characters INTEGER NOT NULL
);

CREATE TABLE moderation_condition__exceeds_max_lines (
    condition_id   INTEGER PRIMARY KEY REFERENCES moderation_conditions(id) ON DELETE CASCADE,
    max_lines      INTEGER NOT NULL,
    chars_per_line INTEGER NOT NULL
);

CREATE TABLE moderation_condition__exceeds_max_words (
    condition_id INTEGER PRIMARY KEY REFERENCES moderation_conditions(id) ON DELETE CASCADE,
    max_words    INTEGER NOT NULL
);

CREATE TABLE "moderation_condition__flagged_by_omni_moderation" (
    condition_id INTEGER PRIMARY KEY REFERENCES moderation_conditions(id) ON DELETE CASCADE,
    api_key      TEXT    NOT NULL
, max_attempts INTEGER NOT NULL DEFAULT 3 CHECK (max_attempts BETWEEN 1 AND 5), retry_delay_seconds INTEGER NOT NULL DEFAULT 1 CHECK (retry_delay_seconds BETWEEN 0 AND 10));

CREATE TABLE "moderation_condition__flagged_by_omni_moderation__categories" (
    condition_id      INTEGER NOT NULL REFERENCES moderation_conditions(id) ON DELETE CASCADE,
    category          TEXT    NOT NULL,
    min_score_percent INTEGER NULL CHECK (min_score_percent BETWEEN 1 AND 100),
    PRIMARY KEY (condition_id, category)
);

CREATE TABLE "moderation_condition__flagged_by_openrouter_instruction" (
    condition_id INTEGER PRIMARY KEY REFERENCES moderation_conditions(id) ON DELETE CASCADE,
    api_key      TEXT    NOT NULL,
    model        TEXT    NOT NULL,
    instruction  TEXT    NOT NULL
, max_attempts INTEGER NOT NULL DEFAULT 3 CHECK (max_attempts BETWEEN 1 AND 5), retry_delay_seconds INTEGER NOT NULL DEFAULT 1 CHECK (retry_delay_seconds BETWEEN 0 AND 10), context_messages INTEGER NOT NULL DEFAULT 0 CHECK (context_messages >= 0));

CREATE TABLE moderation_condition__group_hits_character_rate_limit (
    condition_id        INTEGER PRIMARY KEY REFERENCES moderation_conditions(id) ON DELETE CASCADE,
    character_count     INTEGER NOT NULL,
    time_window_minutes INTEGER NOT NULL
);

CREATE TABLE moderation_condition__group_hits_line_rate_limit (
    condition_id        INTEGER PRIMARY KEY REFERENCES moderation_conditions(id) ON DELETE CASCADE,
    line_count          INTEGER NOT NULL,
    time_window_minutes INTEGER NOT NULL,
    chars_per_line      INTEGER NOT NULL
);

CREATE TABLE moderation_condition__group_hits_message_rate_limit (
    condition_id        INTEGER PRIMARY KEY REFERENCES moderation_conditions(id) ON DELETE CASCADE,
    message_count       INTEGER NOT NULL,
    time_window_minutes INTEGER NOT NULL
);

CREATE TABLE moderation_condition__matches_exact_message (
    condition_id   INTEGER PRIMARY KEY REFERENCES moderation_conditions(id) ON DELETE CASCADE,
    case_sensitive BOOLEAN NOT NULL DEFAULT 0
);

CREATE TABLE moderation_condition__matches_exact_message__messages (
    condition_id INTEGER NOT NULL REFERENCES moderation_conditions(id) ON DELETE CASCADE,
    message      TEXT    NOT NULL,
    PRIMARY KEY (condition_id, message)
);

CREATE TABLE moderation_condition__matches_regex__patterns (
    condition_id INTEGER NOT NULL REFERENCES moderation_conditions(id) ON DELETE CASCADE,
    pattern      TEXT    NOT NULL,
    PRIMARY KEY (condition_id, pattern)
);

CREATE TABLE moderation_condition__member_name_contains_links_outside_list__domains (
    condition_id INTEGER NOT NULL REFERENCES moderation_conditions(id) ON DELETE CASCADE,
    domain       TEXT    NOT NULL,
    PRIMARY KEY (condition_id, domain)
);

CREATE TABLE moderation_condition__member_name_contains_words__keywords (
    condition_id INTEGER NOT NULL REFERENCES moderation_conditions(id) ON DELETE CASCADE,
    keyword      TEXT    NOT NULL,
    PRIMARY KEY (condition_id, keyword)
);

CREATE TABLE moderation_conditions (
    id        INTEGER PRIMARY KEY,
    rule_id   INTEGER NOT NULL REFERENCES moderation_rules(id) ON DELETE CASCADE,
    parent_id INTEGER          REFERENCES moderation_conditions(id) ON DELETE CASCADE,
    rank      INTEGER NOT NULL,
    type      TEXT    NOT NULL
);

CREATE INDEX idx_moderation_conditions_parent_id ON moderation_conditions (parent_id);

CREATE INDEX idx_moderation_conditions_rule_id   ON moderation_conditions (rule_id);

CREATE TABLE moderation_groups (
    group_id           INTEGER PRIMARY KEY,
    messenger_group_id INTEGER NOT NULL UNIQUE,
    owner_id           INTEGER NOT NULL,
    group_name         TEXT NOT NULL DEFAULT ''
);

CREATE INDEX idx_moderation_groups_owner_id
    ON moderation_groups (owner_id);

CREATE TABLE moderation_rules (
    id       INTEGER PRIMARY KEY,
    group_id INTEGER NOT NULL REFERENCES moderation_groups(group_id) ON DELETE CASCADE,
    rank     INTEGER NOT NULL
, name TEXT
        CHECK (name IS NULL OR length(name) BETWEEN 1 AND 60), trigger TEXT NOT NULL DEFAULT 'message_posted'
        CHECK (trigger IN ('message_posted', 'member_joined')), enabled BOOLEAN NOT NULL DEFAULT 1
        CHECK (enabled IN (0, 1)), notify BOOLEAN NOT NULL DEFAULT 1
        CHECK (notify IN (0, 1)));

CREATE INDEX idx_moderation_rules_group_id ON moderation_rules (group_id);

CREATE TABLE moderation_set_author_observer_restores (
    id         INTEGER PRIMARY KEY AUTOINCREMENT,
    group_id   INTEGER NOT NULL REFERENCES moderation_groups(group_id) ON DELETE CASCADE,
    member_id  INTEGER NOT NULL,
    -- Unix seconds, UTC. Nobody reads this column by eye, and an integer
    -- compares and sorts without a text format to agree on first
    -- (`datetime(execute_at, 'unixepoch')` renders it when someone does look).
    execute_at INTEGER NOT NULL,
    -- One deadline per member: a later restriction of the same member replaces
    -- the pending restore instead of adding a second one.
    UNIQUE (group_id, member_id)
);

CREATE INDEX idx_moderation_set_author_observer_restores_execute_at
    ON moderation_set_author_observer_restores (execute_at);
