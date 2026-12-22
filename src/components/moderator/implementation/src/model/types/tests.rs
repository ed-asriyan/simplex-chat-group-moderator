use super::{CategoryTrigger, GroupConfig, OpenAiCategory, OpenAiCategoryTriggers};

fn only(category: OpenAiCategory, trigger: CategoryTrigger) -> OpenAiCategoryTriggers {
    let mut triggers = OpenAiCategoryTriggers::default();
    triggers.set(category, trigger);
    triggers
}

// ---------------------------------------------------------------------------
// Category names
// ---------------------------------------------------------------------------

#[test]
fn test_api_names_are_the_ones_openai_uses() {
    let expected = [
        (OpenAiCategory::Sexual, "sexual"),
        (OpenAiCategory::SexualMinors, "sexual/minors"),
        (OpenAiCategory::Harassment, "harassment"),
        (
            OpenAiCategory::HarassmentThreatening,
            "harassment/threatening",
        ),
        (OpenAiCategory::Hate, "hate"),
        (OpenAiCategory::HateThreatening, "hate/threatening"),
        (OpenAiCategory::Illicit, "illicit"),
        (OpenAiCategory::IllicitViolent, "illicit/violent"),
        (OpenAiCategory::SelfHarm, "self-harm"),
        (OpenAiCategory::SelfHarmIntent, "self-harm/intent"),
        (
            OpenAiCategory::SelfHarmInstructions,
            "self-harm/instructions",
        ),
        (OpenAiCategory::Violence, "violence"),
        (OpenAiCategory::ViolenceGraphic, "violence/graphic"),
    ];
    assert_eq!(expected.len(), OpenAiCategory::ALL.len());
    for (category, api_name) in expected {
        assert_eq!(category.api_name(), api_name);
        assert_eq!(OpenAiCategory::from_api_name(api_name), Some(category));
    }
}

#[test]
fn test_name_is_the_json_field_name_and_the_serde_name() {
    // The editor's field, the database row and serde must all agree, or a
    // category silently turns into "off" somewhere between the three.
    let fields = serde_json::to_value(OpenAiCategoryTriggers::default()).unwrap();
    let fields = fields.as_object().unwrap();
    assert_eq!(fields.len(), OpenAiCategory::ALL.len());
    for category in OpenAiCategory::ALL {
        let name = category.name();
        assert!(fields.contains_key(name), "no JSON field named {name}");
        assert_eq!(serde_json::to_value(category).unwrap(), name);
        assert_eq!(OpenAiCategory::from_name(name), Some(category));
    }
}

#[test]
fn test_unknown_names_are_not_categories() {
    // OpenAI may add categories; they must be ignored rather than misread.
    assert_eq!(OpenAiCategory::from_api_name("new-category/sub"), None);
    assert_eq!(OpenAiCategory::from_api_name("hate_threatening"), None);
    assert_eq!(OpenAiCategory::from_name("hate/threatening"), None);
    assert_eq!(OpenAiCategory::from_name(""), None);
}

// ---------------------------------------------------------------------------
// Triggers
// ---------------------------------------------------------------------------

#[test]
fn test_all_sets_every_category() {
    let triggers = OpenAiCategoryTriggers::all(CategoryTrigger::OpenAiDecides);
    for category in OpenAiCategory::ALL {
        assert_eq!(triggers.get(category), CategoryTrigger::OpenAiDecides);
    }
}

#[test]
fn test_set_changes_only_its_own_category() {
    for target in OpenAiCategory::ALL {
        let triggers = only(target, CategoryTrigger::MinScorePercent(42));
        for category in OpenAiCategory::ALL {
            let expected = if category == target {
                CategoryTrigger::MinScorePercent(42)
            } else {
                CategoryTrigger::Off
            };
            assert_eq!(triggers.get(category), expected, "{category:?}");
        }
    }
}

#[test]
fn test_default_triggers_are_all_off() {
    assert_eq!(OpenAiCategoryTriggers::default().hate, CategoryTrigger::Off);
    assert_eq!(
        OpenAiCategoryTriggers::default().violence_graphic,
        CategoryTrigger::Off
    );
}

#[test]
fn test_trigger_wire_format() {
    let parse = |json: &str| serde_json::from_str::<CategoryTrigger>(json);
    assert_eq!(parse(r#""off""#).unwrap(), CategoryTrigger::Off);
    assert_eq!(
        parse(r#""openai""#).unwrap(),
        CategoryTrigger::OpenAiDecides
    );
    assert_eq!(parse("80").unwrap(), CategoryTrigger::MinScorePercent(80));

    assert_eq!(
        serde_json::to_string(&CategoryTrigger::Off).unwrap(),
        r#""off""#
    );
    assert_eq!(
        serde_json::to_string(&CategoryTrigger::OpenAiDecides).unwrap(),
        r#""openai""#
    );
    assert_eq!(
        serde_json::to_string(&CategoryTrigger::MinScorePercent(80)).unwrap(),
        "80"
    );
}

#[test]
fn test_trigger_wire_format_rejects_anything_else() {
    let parse = |json: &str| serde_json::from_str::<CategoryTrigger>(json);
    for bad in [
        r#""maybe""#,
        r#""OpenAI""#,
        r#""""#,
        "-1",
        "256",
        "42.5",
        "true",
        "null",
    ] {
        assert!(parse(bad).is_err(), "{bad} should not parse");
    }
}

#[test]
fn test_missing_category_field_is_off() {
    let triggers: OpenAiCategoryTriggers = serde_json::from_str(r#"{ "hate": "openai" }"#).unwrap();
    assert_eq!(triggers.hate, CategoryTrigger::OpenAiDecides);
    assert_eq!(triggers.violence, CategoryTrigger::Off);
}

/// The editor writes and reads this exact shape: the hash, the schema root and
/// `GroupConfig` must agree on it. The group has no setting of its own: a
/// configuration is its rules.
// US-B4, US-C1
#[test]
fn test_group_config_json_is_the_rules_alone() {
    let config: GroupConfig = serde_json::from_str(r#"{"rules":[]}"#).unwrap();
    assert!(config.rules.is_empty());
    assert_eq!(serde_json::to_string(&config).unwrap(), r#"{"rules":[]}"#);

    for json in [
        r#"{"mode":"dry","rules":[]}"#,
        r#"{"rules":[],"notifications":true}"#,
        r#"{}"#,
        r#"[]"#,
    ] {
        assert!(serde_json::from_str::<GroupConfig>(json).is_err(), "{json}");
    }
}

// ---------------------------------------------------------------------------
// The configuration with rules for both triggers (US-C1, US-C2)
// ---------------------------------------------------------------------------

use super::TriggerEvent;
use crate::ports::Trigger;
use crate::model::types::TriggerEventRules;
use crate::model::types::OpenAiCategoryTriggersRules;
use crate::model::types::OpenAiCategoryRules;

// US-C1, US-G13, US-G19: the link's JSON carries the rules of both triggers with
// their two switches, off ones included; a switch that is on is left out.
#[test]
fn test_a_configuration_with_rules_of_both_triggers_parses_and_comes_back_unchanged() {
    let json = serde_json::json!({
        "rules": [
            {
                "name": "Banned words", "trigger": "message_posted", "enabled": true,
                "condition": { "type": "ContainsWords", "keywords": ["spam"] },
                "actions": [{ "type": "ModerateMessage" }]
            },
            {
                "name": "Spam names", "trigger": "member_joined", "enabled": false,
                "notify": false,
                "condition": { "type": "MemberNameContainsWords", "keywords": ["casino"] },
                "actions": [{ "type": "KickAuthor", "delete_all_messages": false }]
            },
            {
                "trigger": "member_joined",
                "actions": [{ "type": "SetAuthorObserver", "duration_minutes": 60 }]
            }
        ]
    });
    let config: GroupConfig = serde_json::from_value(json.clone()).unwrap();
    assert_eq!(config.rules.len(), 3);
    assert_eq!(config.rules[1].trigger(), Trigger::MemberJoined);
    assert!(!config.rules[1].enabled);
    assert!(!config.rules[1].notify);
    assert!(config.rules[0].enabled && config.rules[0].notify);
    assert!(config.rules[2].enabled && config.rules[2].notify);
    // A switch that is on is written by neither, and one that is off by that
    // switch alone.
    let written = serde_json::to_value(&config).unwrap();
    assert_eq!(written["rules"][0].get("notify"), None);
    assert_eq!(written["rules"][1]["enabled"], false);
    assert_eq!(written["rules"][1]["notify"], false);
    let again: GroupConfig =
        serde_json::from_str(&serde_json::to_string(&config).unwrap()).unwrap();
    assert_eq!(again.rules, config.rules);
}

// US-C2: a rule a trigger cannot take refuses the whole configuration.
#[test]
fn test_a_configuration_with_a_rule_its_trigger_does_not_take_is_refused() {
    let err = serde_json::from_value::<GroupConfig>(serde_json::json!({
        "rules": [{
            "trigger": "member_joined",
            "actions": [{ "type": "ModerateMessage" }]
        }]
    }))
    .unwrap_err()
    .to_string();
    assert!(
        err.contains("'Moderate the message' does not work in a rule for when someone joins."),
        "{err}"
    );
}

// US-D1, US-D6: an event is checked against the rules of its own trigger.
#[test]
fn test_an_event_knows_its_trigger() {
    assert_eq!(
        TriggerEvent::MessagePosted {
            message: "hello".to_string()
        }
        .trigger(),
        Trigger::MessagePosted
    );
    assert_eq!(TriggerEvent::MemberJoined.trigger(), Trigger::MemberJoined);
}
