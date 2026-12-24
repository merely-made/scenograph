use std::collections::BTreeMap;

use sceno::{Size2, SourceRef};
use scenograph::{
    Appearance, Arrangement as DefArrangement, Channel, Encoding, IncrementalPlacementSettings,
    Interaction, PROJECTION_DEFINITION_VERSION, ProjectionDefinition, Provenance,
    PublicSourceRevision, Reading, SelectionMode, SourceBinding,
};

use crate::projection::{
    DisclosedRelationship, ItemSizes, ProjectionCompiler, ProjectionDataset, ProjectionFieldType,
    ProjectionOccurrence, ProjectionValue, RelationshipProvenance,
};
use crate::relax::Relaxation;

fn spiral_notes_fixture() -> (SourceBinding, ProjectionDataset, ProjectionDefinition) {
    let binding = SourceBinding {
        authority: "test.local".into(),
        domain: "notes".into(),
        resource: "notes:1".into(),
    };
    let occurrences = (0..20)
        .map(|i| {
            let id = format!("n-{i:02}");
            ProjectionOccurrence::new(
                &id,
                SourceRef::new("test.local", &id),
                BTreeMap::from([
                    ("occurrence_id".into(), ProjectionValue::Text(id.clone())),
                    ("label".into(), ProjectionValue::Text(format!("Note {id}"))),
                    ("y".into(), ProjectionValue::Number(i as f64)),
                ]),
            )
        })
        .collect();
    let revision = PublicSourceRevision::new("r1");
    let dataset = ProjectionDataset {
        source: binding.clone(),
        revision: revision.clone(),
        fields: BTreeMap::from([
            ("occurrence_id".into(), ProjectionFieldType::Text),
            ("label".into(), ProjectionFieldType::Text),
            ("y".into(), ProjectionFieldType::Number),
        ]),
        occurrences,
    };
    let definition = ProjectionDefinition {
        version: PROJECTION_DEFINITION_VERSION,
        id: "notes-spiral".into(),
        label: "Notes".into(),
        source: binding.clone(),
        reading: Reading {
            kind: "nodes".into(),
            key: "occurrence_id".into(),
            value: None,
            ..Reading::default()
        },
        encoding: Encoding {
            x: Channel::Field("occurrence_id".into()),
            y: Channel::Field("y".into()),
            color: None,
            label: Some(Channel::Field("label".into())),
        },
        arrangement: DefArrangement {
            kind: "spiral".into(),
            direction: "coordinates".into(),
            spacing: 56,
            options: BTreeMap::new(),
        },
        frame: None,
        marks: Default::default(),
        fields: Vec::new(),
        dynamics: None,
        interaction: Interaction {
            selection: SelectionMode::Single,
            pan: false,
            zoom: false,
        },
        appearance: Appearance {
            realization: "canvas".into(),
            title: "Notes".into(),
            theme: "slate".into(),
        },
        provenance: Provenance {
            author: "author".into(),
            source_revision: Some(revision),
            ..Provenance::default()
        },
    };
    (binding, dataset, definition)
}

#[test]
fn refresh_incremental_preserves_surviving_occurrences_while_compile_does_full_rearrangement() {
    let (binding, mut dataset, mut definition) = spiral_notes_fixture();
    let compiler = ProjectionCompiler::new(ItemSizes {
        card: Size2::new(32.0, 20.0),
    });
    let initial = compiler.compile(&definition, &dataset).unwrap();

    dataset.revision = PublicSourceRevision::new("r2");
    definition.provenance.source_revision = Some(dataset.revision.clone());
    dataset.occurrences.push(ProjectionOccurrence::new(
        "n-00a",
        SourceRef::new("test.local", "n-00a"),
        BTreeMap::from([
            ("occurrence_id".into(), ProjectionValue::Text("n-00a".into())),
            ("label".into(), ProjectionValue::Text("Note n-00a".into())),
            ("y".into(), ProjectionValue::Number(0.5)),
        ]),
    ));
    let rels = vec![DisclosedRelationship {
        id: "rel:1".into(),
        from_occurrence: "n-00".into(),
        to_occurrence: "n-00a".into(),
        kind: "links_to".into(),
        label: "Links".into(),
        explanation: "Direct link".into(),
        provenance: RelationshipProvenance {
            source: binding,
            source_revision: PublicSourceRevision::new("r2"),
            method: "test".into(),
            method_version: 1,
            provider: "test".into(),
            evidence: vec![SourceRef::new("test.local", "n-00")],
        },
    }];

    let fresh = compiler.compile(&definition, &dataset).unwrap();
    let fresh_shifted = initial
        .instance_by_occurrence
        .iter()
        .filter(|(occ_id, old_inst)| {
            let new_inst = fresh.instance_by_occurrence[*occ_id];
            let a = initial.scene.items[old_inst.0 as usize].transform.translate;
            let b = fresh.scene.items[new_inst.0 as usize].transform.translate;
            crate::math::hypot(a.x - b.x, a.y - b.y) > 1.0
        })
        .count();
    assert!(
        fresh_shifted >= 18,
        "fresh compile shifts spiral ranks: {fresh_shifted}/20"
    );

    let (inc, report) = compiler
        .refresh_incremental(
            &initial,
            &definition,
            &dataset,
            &rels,
            &IncrementalPlacementSettings::default(),
            &Relaxation::default(),
        )
        .unwrap();
    assert!(report.displaced_fraction <= 0.25);
    let tail_old = initial.scene.items[initial.instance_by_occurrence["n-19"].0 as usize]
        .transform
        .translate;
    let tail_inc = inc.scene.items[inc.instance_by_occurrence["n-19"].0 as usize]
        .transform
        .translate;
    assert_eq!(
        tail_inc, tail_old,
        "distant surviving occurrence has 0.0 drift"
    );
}
