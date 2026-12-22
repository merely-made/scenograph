use super::*;
use crate::arrangement::with_option;

fn field(draft: &mut ProjectionDraft, field: &str, value: &str) -> Result<(), String> {
    DraftEdit::for_field(draft, field, value, &SolverRegistry::new())?.apply(draft);
    Ok(())
}

#[test]
fn a_named_field_edits_the_draft_and_an_unknown_one_is_refused() {
    let mut draft = ProjectionDraft::new();
    field(&mut draft, "appearance.title", "Retained title").unwrap();
    assert_eq!(draft.appearance.title, "Retained title");
    let before = draft.clone();
    assert!(field(&mut draft, "appearance.unknown", "ignored").is_err());
    assert!(field(&mut draft, "marks", "invalid").is_err());
    assert_eq!(draft, before);
}

#[test]
fn switching_the_arrangement_keeps_only_its_declared_options() {
    let mut draft = ProjectionDraft::new();
    DraftEdit::SetArrangement(with_option(&draft.arrangement, "columns", "3")).apply(&mut draft);
    field(&mut draft, "arrangement.kind", "spiral").unwrap();
    assert!(!draft.arrangement.options.contains_key("columns"));
}

#[test]
fn a_dynamics_field_keeps_unreadable_text_for_correction_and_clears_when_empty() {
    let mut draft = ProjectionDraft::new();
    field(&mut draft, "dynamics.spec", "not JSON").unwrap();
    assert_eq!(draft.dynamics.as_ref().unwrap().spec, "not JSON");
    field(&mut draft, "dynamics.spec", "").unwrap();
    assert_eq!(draft.dynamics, None);
}
