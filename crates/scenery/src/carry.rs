//! What a reference from an earlier scene means in a later one.

use std::collections::BTreeMap;

use sceno::{InstanceId, SourceRef};
use scenograph::OccurrenceKey;
use scenotime::SceneTables;

/// Finds the same item in a scene that arrived under a new epoch, with only its source to go
/// by. The answer is certain only when the source occurs exactly once on each side, so any
/// other case gives `None`. Folded and hidden items count as occurrences.
pub fn same_source(
    before: &SceneTables,
    instance: InstanceId,
    after: &SceneTables,
) -> Option<InstanceId> {
    let source = source_of(before, instance)?;
    only_occurrence(before, source)?;
    only_occurrence(after, source)
}

pub fn source_of(tables: &SceneTables, instance: InstanceId) -> Option<&SourceRef> {
    let item = tables.items.get(instance.0 as usize)?.as_ref()?;
    tables.sources.get(item.source.0 as usize)?.as_ref()
}

/// The one item showing a source, or `None` when there are none or several.
pub fn only_occurrence(tables: &SceneTables, source: &SourceRef) -> Option<InstanceId> {
    let mut found = tables
        .items
        .iter()
        .enumerate()
        .filter(|(_, item)| item.is_some())
        .map(|(index, _)| InstanceId(index as u32))
        .filter(|&instance| source_of(tables, instance) == Some(source));
    let only = found.next()?;
    found.next().is_none().then_some(only)
}

/// Finds the same item after a recompile that names its occurrences.
pub fn same_occurrence(
    before: &BTreeMap<OccurrenceKey, InstanceId>,
    instance: InstanceId,
    after: &BTreeMap<OccurrenceKey, InstanceId>,
) -> Option<InstanceId> {
    let (key, _) = before.iter().find(|(_, held)| **held == instance)?;
    after.get(key).copied()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_scenes::{SceneBuilder, tables};

    fn two(first: &str, second: &str) -> SceneTables {
        let mut scene = SceneBuilder::new();
        scene.card(first, 0.0, 0.0);
        scene.card(second, 50.0, 0.0);
        tables(scene.build())
    }

    #[test]
    fn a_source_seen_once_on_both_sides_carries_over() {
        let before = two("a", "b");
        let after = two("b", "a");
        assert_eq!(
            same_source(&before, InstanceId(0), &after),
            Some(InstanceId(1))
        );
    }

    #[test]
    fn a_repeated_source_on_either_side_does_not() {
        let once = two("a", "b");
        let twice = two("a", "a");
        assert_eq!(same_source(&once, InstanceId(0), &twice), None);
        assert_eq!(same_source(&twice, InstanceId(0), &once), None);
        let mut hidden = twice.clone();
        hidden.items[1].as_mut().unwrap().visible = false;
        assert_eq!(
            same_source(&once, InstanceId(0), &hidden),
            None,
            "a hidden copy still makes the source ambiguous"
        );
    }

    #[test]
    fn a_missing_item_or_source_does_not() {
        let before = two("a", "b");
        assert_eq!(same_source(&before, InstanceId(9), &before), None);
        assert_eq!(same_source(&before, InstanceId(0), &two("c", "b")), None);
    }

    #[test]
    fn a_named_occurrence_carries_over_beside_its_twin() {
        let key = |place: &str| OccurrenceKey::new(SourceRef::new("test", "a"), place);
        let before = BTreeMap::from([(key("left"), InstanceId(0)), (key("right"), InstanceId(1))]);
        let after = BTreeMap::from([(key("right"), InstanceId(0))]);
        assert_eq!(
            same_occurrence(&before, InstanceId(1), &after),
            Some(InstanceId(0))
        );
        assert_eq!(same_occurrence(&before, InstanceId(0), &after), None);
    }
}
