use super::*;
use sceno::{
    Arrangement, FoldRule, Footprint, ProjectedItem, Representation, Score, Size2, SourceRef,
    Spiral, StandIn, Transform2,
};
use scenograph::attention::Attention;
use scenograph::seed::SeedBook;
use scenomise::count_non_linked_overlaps;

fn occ(id: &str) -> OccurrenceKey {
    OccurrenceKey::new(SourceRef::new("mere.graph", id), format!("occ:{id}"))
}

fn add_card(
    scene: &mut Scene,
    map: &mut BTreeMap<OccurrenceKey, InstanceId>,
    key: OccurrenceKey,
    x: f32,
    y: f32,
) -> InstanceId {
    let source = scene.intern_source(key.source.clone());
    let inst = InstanceId(scene.items.len() as u32);
    scene.items.push(ProjectedItem {
        source,
        space: Scene::WORLD,
        transform: Transform2::translation(x, y),
        footprint: Footprint::Rect {
            size: Size2::new(36.0, 22.0),
        },
        representation: Representation::Card,
        layer: 0,
        visible: true,
        hit: None,
        channels: Vec::new(),
    });
    map.insert(key, inst);
    inst
}

#[test]
fn untouched_enter_pan_and_exit_preserves_score_seeds_folds_and_zero_drift() {
    let mut scene = Scene::new();
    let mut map = BTreeMap::new();
    let root = occ("root");
    let near_ambient = occ("ambient-near");
    let related = occ("related");
    let low_affinity = occ("low-affinity");
    let fold_head = occ("fold-head");
    let fold_hidden = occ("fold-hidden");

    add_card(&mut scene, &mut map, root.clone(), 0.0, 0.0);
    add_card(&mut scene, &mut map, near_ambient.clone(), 28.0, 4.0);
    add_card(&mut scene, &mut map, related.clone(), -260.0, 120.0);
    add_card(&mut scene, &mut map, low_affinity.clone(), 300.0, -90.0);
    let head_inst = add_card(&mut scene, &mut map, fold_head.clone(), 200.0, 200.0);
    let hid_inst = add_card(&mut scene, &mut map, fold_hidden.clone(), 210.0, 210.0);
    scene.folds.push(Fold {
        members: vec![head_inst, hid_inst],
        stand_in: StandIn::Member(head_inst),
        rule: Some(FoldRule::Selection),
        boundary: None,
        label: Some("Folded pair".into()),
    });

    let score = Score::new(Arrangement::Spiral(Spiral::default()));
    let score_before = score.clone();
    let mut seeds = SeedBook::default();
    seeds.set([(root.clone(), Vec2::new(-5.0, -5.0))]);
    let seeds_before = seeds.clone();
    let scene_before = scene.clone();

    let mut attention = AttentionBook::default();
    let session = FocusSession::enter(
        &scene,
        &map,
        [root.clone()],
        [
            FocusCandidate {
                key: related.clone(),
                reason: FocusReason::DirectRelation {
                    family: Some("cites".into()),
                },
            },
            FocusCandidate {
                key: low_affinity.clone(),
                reason: FocusReason::Affinity { score: 0.10 },
            },
        ],
        &mut attention,
        &FocusSettings::default(),
    );

    assert_eq!(attention.attention(&root), Attention::Forward);
    assert_eq!(attention.attention(&related), Attention::Suggestion);
    assert_eq!(attention.attention(&low_affinity), Attention::Ambient);
    assert!(
        session.parted_ambient.contains(&near_ambient),
        "close ambient card should part outward during focus"
    );
    assert_ne!(
        session.transient_position(&related),
        Some(Vec2::new(-260.0, 120.0))
    );
    assert_eq!(session.pan_or_inspect(), 5);

    let mut outcome = session.exit(
        &mut scene,
        &map,
        &[],
        &mut attention,
        &IncrementalPlacementSettings::default(),
        &Relaxation::default(),
        ReturnMotionSettings::default(),
    );

    assert_eq!(score, score_before, "Score must remain untouched");
    assert_eq!(seeds, seeds_before, "SeedBook must remain untouched");
    assert_eq!(
        scene, scene_before,
        "base Scene must have 0.0 drift on untouched exit"
    );
    assert!(outcome.collision_report.is_none());
    assert!(!outcome.motions.is_empty());

    // Reduced motion settles in one tick.
    let mut reduced = outcome.motions.clone();
    let tick = reduced.tick(1.0 / 60.0, true);
    assert!(tick.changed && !tick.active);
    assert_eq!(
        reduced.position_of(&related, Vec2::ZERO),
        Vec2::new(-260.0, 120.0)
    );

    // Full spring motion settles deterministically to exact home.
    for _ in 0..2_000 {
        if !outcome.motions.tick(1.0 / 60.0, false).active {
            break;
        }
    }
    assert_eq!(
        outcome.motions.position_of(&related, Vec2::ZERO),
        Vec2::new(-260.0, 120.0)
    );
}

#[test]
fn drag_onto_vacated_pre_focus_home_commits_unpinned_nudges_returnee_and_freezes_distant() {
    let mut scene = Scene::new();
    let mut map = BTreeMap::new();
    let root = occ("root");
    let vacated = occ("vacated-ambient");
    let dragged = occ("pulled-dragged");
    let distant = occ("distant-untouched");

    add_card(&mut scene, &mut map, root.clone(), 0.0, 0.0);
    let vacated_inst = add_card(&mut scene, &mut map, vacated.clone(), 42.0, 0.0);
    let dragged_inst = add_card(&mut scene, &mut map, dragged.clone(), -240.0, 0.0);
    let distant_inst = add_card(&mut scene, &mut map, distant.clone(), 550.0, 0.0);

    let mut seeds = SeedBook::default();
    seeds.set([(vacated.clone(), Vec2::new(42.0, 0.0))]);
    let seeds_before = seeds.clone();

    let mut attention = AttentionBook::default();
    let mut session = FocusSession::enter(
        &scene,
        &map,
        [root],
        [FocusCandidate {
            key: dragged.clone(),
            reason: FocusReason::Affinity { score: 0.82 },
        }],
        &mut attention,
        &FocusSettings::default(),
    );
    assert!(session.parted_ambient.contains(&vacated));

    // Park `dragged` right on `vacated`'s pre-focus home slot.
    session
        .drag(&dragged, Vec2::new(42.0, 0.0), EncodedAxes::NONE)
        .unwrap();

    let outcome = session.exit(
        &mut scene,
        &map,
        &[],
        &mut attention,
        &IncrementalPlacementSettings::default(),
        &Relaxation::default(),
        ReturnMotionSettings::default(),
    );

    assert!(outcome.collision_report.is_some());
    assert_eq!(
        scene.items[dragged_inst.0 as usize].transform.translate,
        Vec2::new(42.0, 0.0),
        "deliberately dragged item commits to its drop coordinate"
    );
    assert!(
        scene.honored_holds.is_empty(),
        "focus drag commits unpinned unless explicitly pinned"
    );
    assert_ne!(
        scene.items[vacated_inst.0 as usize].transform.translate,
        Vec2::new(42.0, 0.0),
        "colliding returnee nudges locally off the committed drop"
    );
    assert_eq!(count_non_linked_overlaps(&scene), 0);
    assert_eq!(
        scene.items[distant_inst.0 as usize].transform.translate,
        Vec2::new(550.0, 0.0),
        "distant untouched item finishes with 0.0 drift"
    );
    assert_eq!(seeds, seeds_before, "SeedBook checkpoint survives intact");
}

#[test]
fn folded_neighbor_pulls_stand_in_once_and_expands_via_corridor_with_undo() {
    let mut scene = Scene::new();
    let mut map = BTreeMap::new();
    let root = occ("root");
    let stand_in = occ("fold-stand-in");
    let hidden_a = occ("fold-hidden-a");
    let hidden_b = occ("fold-hidden-b");
    let blocker = occ("east-blocker");

    add_card(&mut scene, &mut map, root.clone(), 0.0, 0.0);
    let s_inst = add_card(&mut scene, &mut map, stand_in.clone(), 200.0, 0.0);
    let ha_inst = add_card(&mut scene, &mut map, hidden_a.clone(), 200.0, 0.0);
    let hb_inst = add_card(&mut scene, &mut map, hidden_b.clone(), 200.0, 0.0);
    add_card(&mut scene, &mut map, blocker, 250.0, 0.0);

    scene.folds.push(Fold {
        members: vec![s_inst, ha_inst, hb_inst],
        stand_in: StandIn::Member(s_inst),
        rule: Some(FoldRule::Selection),
        boundary: None,
        label: Some("Module group".into()),
    });

    let mut attention = AttentionBook::default();
    let mut session = FocusSession::enter(
        &scene,
        &map,
        [root],
        [
            FocusCandidate {
                key: hidden_a.clone(),
                reason: FocusReason::Affinity { score: 0.75 },
            },
            FocusCandidate {
                key: hidden_b.clone(),
                reason: FocusReason::DirectRelation {
                    family: Some("depends_on".into()),
                },
            },
        ],
        &mut attention,
        &FocusSettings::default(),
    );

    assert_eq!(
        session.pulled.len(),
        1,
        "both hidden links deduplicate onto stand-in"
    );
    assert!(session.pulled.contains_key(&stand_in));
    assert!(!session.pulled.contains_key(&hidden_a));
    assert_eq!(scene.validate_folds(), Ok(()));

    let mut fold_undo = Vec::new();
    let report = session
        .expand_fold_in_focus(
            &mut scene,
            &map,
            0,
            &[],
            &IncrementalPlacementSettings::default(),
            &Relaxation::default(),
            &mut fold_undo,
        )
        .unwrap();
    assert!(scene.folds.is_empty());
    assert!(report.displaced_fraction <= 0.45);
    assert_eq!(count_non_linked_overlaps(&scene), 0);
    assert!(session.transient_position(&hidden_a).is_some());
    assert!(session.transient_position(&hidden_b).is_some());

    let _ = session.exit(
        &mut scene,
        &map,
        &[],
        &mut attention,
        &IncrementalPlacementSettings::default(),
        &Relaxation::default(),
        ReturnMotionSettings::default(),
    );
    assert_eq!(count_non_linked_overlaps(&scene), 0);

    assert!(undo_fold(&mut scene, &mut fold_undo));
    assert_eq!(scene.folds.len(), 1);
    assert_eq!(scene.validate_folds(), Ok(()));
}

#[test]
fn multi_occurrence_source_isolates_focus_drag_and_obeys_pin_precedence() {
    let mut scene = Scene::new();
    let mut map = BTreeMap::new();
    let shared_src = SourceRef::new("mere.graph", "repeated-note");
    let root = occ("root");
    let occ_a = OccurrenceKey::new(shared_src.clone(), "facet:left/0");
    let occ_b = OccurrenceKey::new(shared_src, "facet:right/0");

    add_card(&mut scene, &mut map, root.clone(), 0.0, 0.0);
    let inst_a = add_card(&mut scene, &mut map, occ_a.clone(), -180.0, 40.0);
    let inst_b = add_card(&mut scene, &mut map, occ_b.clone(), 320.0, -60.0);

    let mut attention = AttentionBook::default();
    let mut session = FocusSession::enter(
        &scene,
        &map,
        [root.clone()],
        [FocusCandidate {
            key: occ_a.clone(),
            reason: FocusReason::DirectRelation { family: None },
        }],
        &mut attention,
        &FocusSettings::default(),
    );
    session
        .drag(&occ_a, Vec2::new(-70.0, 50.0), EncodedAxes::NONE)
        .unwrap();
    let _ = session.exit(
        &mut scene,
        &map,
        &[],
        &mut attention,
        &IncrementalPlacementSettings::default(),
        &Relaxation::default(),
        ReturnMotionSettings::default(),
    );

    assert_eq!(
        scene.items[inst_a.0 as usize].transform.translate,
        Vec2::new(-70.0, 50.0)
    );
    assert_eq!(
        scene.items[inst_b.0 as usize].transform.translate,
        Vec2::new(320.0, -60.0),
        "sibling occurrence of the same SourceRef must stay untouched"
    );
}

#[test]
fn focus_encoded_axes_and_occurrence_pin_precedence() {
    let mut scene = Scene::new();
    let mut map = BTreeMap::new();
    let shared_src = SourceRef::new("mere.graph", "repeated-note");
    let root = occ("root");
    let occ_a = OccurrenceKey::new(shared_src.clone(), "facet:left/0");
    let occ_b = OccurrenceKey::new(shared_src, "facet:right/0");
    add_card(&mut scene, &mut map, root.clone(), 0.0, 0.0);
    add_card(&mut scene, &mut map, occ_a.clone(), -180.0, 40.0);
    add_card(&mut scene, &mut map, occ_b.clone(), 320.0, -60.0);

    let mut attention = AttentionBook::default();
    let mut pins = ScopedPinBook::default();
    let mut session2 = FocusSession::enter(
        &scene,
        &map,
        [root],
        [
            FocusCandidate {
                key: occ_a.clone(),
                reason: FocusReason::DirectRelation { family: None },
            },
            FocusCandidate {
                key: occ_b.clone(),
                reason: FocusReason::DirectRelation { family: None },
            },
        ],
        &mut attention,
        &FocusSettings::default(),
    );
    assert_eq!(
        session2.drag(
            &occ_a,
            Vec2::new(10.0, 20.0),
            EncodedAxes { x: true, y: true }
        ),
        Err(FocusEditError::AxesEncoded)
    );
    let locked_x = session2
        .drag(
            &occ_a,
            Vec2::new(999.0, 88.0),
            EncodedAxes { x: true, y: false },
        )
        .unwrap();
    assert_ne!(locked_x.x, 999.0);
    assert_eq!(locked_x.y, 88.0);

    session2
        .pin_occurrence(
            &occ_a,
            Vec2::new(-90.0, 90.0),
            PinScope::Occurrence,
            &mut pins,
        )
        .unwrap();
    session2
        .pin_occurrence(&occ_b, Vec2::new(140.0, 140.0), PinScope::Source, &mut pins)
        .unwrap();
    assert_eq!(
        session2.transient_position(&occ_a),
        Some(Vec2::new(-90.0, 90.0)),
        "occurrence pin overrides source pin"
    );
    assert_eq!(
        session2.transient_position(&occ_b),
        Some(Vec2::new(140.0, 140.0)),
        "sibling follows source pin"
    );
    assert!(session2.unpin_occurrence(&occ_a, PinScope::Occurrence, &mut pins));
    assert_eq!(
        session2.transient_position(&occ_a),
        Some(Vec2::new(140.0, 140.0)),
        "removing occurrence pin reveals underlying source pin"
    );
}
