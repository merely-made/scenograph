use super::*;

fn one_rule() -> RuleSetDraft {
    let mut draft = RuleSetDraft::default();
    draft.add(PrimitiveKind::Node);
    draft
}

#[test]
fn an_added_rule_validates_and_reads_back_as_the_same_draft() {
    let draft = one_rule();
    let rules = draft.validate().unwrap();
    assert_eq!(RuleSetDraft::from(&rules), draft);
}

#[test]
fn unknown_nested_fields_and_malformed_json_are_refused_with_their_path() {
    let mut draft = one_rule();
    draft.rules[0].condition =
        r#"{"kind":"not","condition":{"kind":"always","surprise":true}}"#.into();
    let issues = draft.validate().unwrap_err();
    assert!(
        issues
            .iter()
            .any(|issue| issue.field == "rules[0].condition.condition.surprise"),
        "{issues:?}"
    );
    draft.rules[0].condition = "{".into();
    assert_eq!(draft.validate().unwrap_err()[0].field, "rules[0].condition");
}

#[test]
fn added_rules_take_the_next_free_id() {
    let mut draft = one_rule();
    draft.add(PrimitiveKind::Node);
    draft.rules.remove(0);
    draft.add(PrimitiveKind::Node);
    let ids: Vec<_> = draft.rules.iter().map(|rule| rule.id.as_str()).collect();
    assert_eq!(ids, ["node-2", "node-1"]);
}

#[test]
fn a_draft_past_its_size_or_rule_count_is_out_of_limits() {
    let mut draft = one_rule();
    assert!(draft.within_limits());
    draft.rules[0].label = "x".repeat(RECORD_LIMIT);
    assert!(!draft.within_limits());
    let rule = one_rule().rules.remove(0);
    let many = RuleSetDraft {
        rules: vec![rule; MAX_RULES + 1],
    };
    assert!(!many.within_limits());
}
