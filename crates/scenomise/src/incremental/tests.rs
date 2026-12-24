use super::*;
use sceno::{
    Arrangement, Fold, FoldRule, Footprint, ProjectedItem, Representation, RoutedRelation, Score,
    ScoreItem, Size2, SourceRef, Spiral, StandIn, Transform2,
};
use scenograph::CorridorAxes;

fn card_item(scene: &mut Scene, id: &str, x: f32, y: f32) -> InstanceId {
    let source = scene.intern_source(SourceRef::new("bench", id));
    let instance = InstanceId(scene.items.len() as u32);
    scene.items.push(ProjectedItem {
        source,
        space: Scene::WORLD,
        transform: Transform2::translation(x, y),
        footprint: Footprint::Rect {
            size: Size2::new(32.0, 20.0),
        },
        representation: Representation::Card,
        layer: 0,
        visible: true,
        hit: None,
        channels: Vec::new(),
    });
    instance
}

fn add_edge(scene: &mut Scene, from: InstanceId, to: InstanceId) {
    let a = scene.items[from.0 as usize].transform.translate;
    let b = scene.items[to.0 as usize].transform.translate;
    scene.relations.push(RoutedRelation {
        form: Default::default(),
        from,
        to,
        space: Scene::WORLD,
        points: vec![a, b],
        kind: Some("links_to".into()),
        weight: Some(1.0),
        link_key: None,
        marks: sceno::LinkMarks::default(),
        strength: None,
    });
}

fn deterministic_graph_fixture(n: usize) -> Scene {
    let mut score = Score::new(Arrangement::Spiral(Spiral {
        spacing: 62.0,
        ..Spiral::default()
    }));
    for i in 0..n {
        score.items.push(ScoreItem {
            source: SourceRef::new("bench", format!("n-{i}")),
            ordinal: i as u32,
            footprint: Footprint::Rect {
                size: Size2::new(32.0, 20.0),
            },
            representation: Representation::Card,
            placement: sceno::Placement::Ordinal,
            layer: 0,
            visible: true,
            axis: None,
            embedding: None,
            weight: None,
        });
    }
    let mut scene = crate::solve(&score);
    // Bounded-degree browsing topology: local trail parent plus deterministic cross-cluster links.
    for i in 1..n {
        let step_back = (1 + (i.wrapping_mul(5) + 3) % 8).min(i);
        let parent = i - step_back;
        add_edge(&mut scene, InstanceId(parent as u32), InstanceId(i as u32));
        if i >= 12 && i % 4 == 0 {
            let chord_back = (7 + (i.wrapping_mul(11) + 5) % 14).min(i);
            let chord = i - chord_back;
            if chord != parent {
                add_edge(&mut scene, InstanceId(chord as u32), InstanceId(i as u32));
            }
        }
    }
    crate::relax(
        &mut scene,
        &Relaxation {
            steps: 15,
            spring: 0.2,
            rest_length: 58.0,
            ..Relaxation::default()
        },
    );
    separate_fixture_overlaps(&mut scene);
    assert_eq!(
        count_non_linked_overlaps(&scene),
        0,
        "base fixture of size {n} must start free of non-linked overlaps"
    );
    scene
}

fn separate_fixture_overlaps(scene: &mut Scene) {
    let linked = crate::relax::linked_pairs(scene);
    let mut rects: Vec<Rect> = scene
        .items
        .iter()
        .map(|item| {
            crate::relax::inflate_rect(
                placed_bounds(&item.footprint, item.transform)
                    .expect("card items have finite bounds"),
                2.0,
            )
        })
        .collect();
    for _ in 0..200 {
        let mut moved = false;
        for a in 0..rects.len() {
            for b in (a + 1)..rects.len() {
                let (ra, rb) = (rects[a], rects[b]);
                if ra.origin.x + ra.size.w <= rb.origin.x
                    || rb.origin.x + rb.size.w <= ra.origin.x
                    || ra.origin.y + ra.size.h <= rb.origin.y
                    || rb.origin.y + rb.size.h <= ra.origin.y
                    || linked.contains(&(a as u32, b as u32))
                {
                    continue;
                }
                let Some(shift) = crate::relax::separating_shift(ra, rb) else {
                    continue;
                };
                let shift = if shift == Vec2::ZERO {
                    Vec2::new(2.0, 0.0)
                } else {
                    shift
                };
                moved = true;
                let (hx, hy) = (shift.x * 0.55, shift.y * 0.55);
                scene.items[a].transform.translate.x += hx;
                scene.items[a].transform.translate.y += hy;
                rects[a].origin.x += hx;
                rects[a].origin.y += hy;
                scene.items[b].transform.translate.x -= hx;
                scene.items[b].transform.translate.y -= hy;
                rects[b].origin.x -= hx;
                rects[b].origin.y -= hy;
            }
        }
        if !moved {
            break;
        }
    }
    refresh_bounds_and_relations(scene);
}

fn fresh_global_solve_and_relax(scene: &Scene) -> Scene {
    let n = scene.items.len();
    let mut score = Score::new(Arrangement::Spiral(Spiral {
        spacing: 56.0,
        ..Spiral::default()
    }));
    for (i, item) in scene.items.iter().enumerate() {
        score.items.push(ScoreItem {
            source: scene.sources[item.source.0 as usize].clone(),
            ordinal: i as u32,
            footprint: item.footprint.clone(),
            representation: item.representation.clone(),
            placement: sceno::Placement::Ordinal,
            layer: item.layer,
            visible: item.visible,
            axis: None,
            embedding: None,
            weight: None,
        });
    }
    let mut fresh = crate::solve(&score);
    for rel in &scene.relations {
        if (rel.from.0 as usize) < n && (rel.to.0 as usize) < n {
            add_edge(&mut fresh, rel.from, rel.to);
        }
    }
    crate::relax(
        &mut fresh,
        &Relaxation {
            steps: 30,
            ..Relaxation::default()
        },
    );
    fresh
}

fn unpenalized_global_neighbor_baseline(mut scene: Scene, anchor: InstanceId, k: usize) -> f32 {
    let existing = scene.items.len();
    let before: Vec<Vec2> = scene.items.iter().map(|i| i.transform.translate).collect();
    let anchor_pos = scene.items[anchor.0 as usize].transform.translate;
    for j in 0..k {
        let child = card_item(
            &mut scene,
            &format!("added-{j}"),
            anchor_pos.x + 12.0,
            anchor_pos.y + 12.0,
        );
        add_edge(&mut scene, anchor, child);
    }
    crate::relax(&mut scene, &Relaxation::default());
    assert!(
        scene
            .items
            .iter()
            .all(|i| i.transform.translate.x.is_finite() && i.transform.translate.y.is_finite()),
        "all relaxed coordinates must stay finite"
    );
    let moved = (0..existing)
        .filter(|&i| {
            let now = scene.items[i].transform.translate;
            crate::math::hypot(now.x - before[i].x, now.y - before[i].y) > 1.0
        })
        .count();
    moved as f32 / existing as f32
}

#[test]
fn place_neighbors_picks_open_sector_and_clears_pinned_obstacles() {
    let mut scene = Scene::new();
    let anchor = card_item(&mut scene, "hub", 0.0, 0.0);
    // Block +X, +Y, and -Y tightly with pinned obstacles, leaving -X open.
    let east = card_item(&mut scene, "east", 44.0, 0.0);
    let north = card_item(&mut scene, "north", 0.0, 40.0);
    let south = card_item(&mut scene, "south", 0.0, -40.0);
    let n1 = card_item(&mut scene, "new-1", 12.0, 12.0);
    let n2 = card_item(&mut scene, "new-2", 12.0, 12.0);
    add_edge(&mut scene, anchor, n1);
    add_edge(&mut scene, anchor, n2);

    let roles = [
        (anchor, Hold::Pinned),
        (east, Hold::Pinned),
        (north, Hold::Pinned),
        (south, Hold::Pinned),
    ];
    let report = place_neighbors(
        &mut scene,
        anchor,
        &[n1, n2],
        &roles,
        &IncrementalPlacementSettings::default(),
        &Relaxation::default(),
    );

    assert!(
        scene.items[n1.0 as usize].transform.translate.x < -20.0,
        "new neighbor should choose the open -X sector, got {:?}",
        scene.items[n1.0 as usize].transform.translate
    );
    assert_eq!(report.displaced_over_1px, 0);
    assert_eq!(count_non_linked_overlaps(&scene), 0);
}

#[test]
fn unfold_corridor_shifts_lighter_side_and_avoids_pinned_corridor() {
    let mut scene = Scene::new();
    let root = card_item(&mut scene, "root", 0.0, 0.0);
    let m1 = card_item(&mut scene, "m1", 0.0, 0.0);
    let m2 = card_item(&mut scene, "m2", 0.0, 0.0);
    let m3 = card_item(&mut scene, "m3", 0.0, 0.0);
    // Pin an obstacle directly on +X, put 4 heavy items on +Y/-Y, and only 1 seeded item on -X.
    let pin_east = card_item(&mut scene, "pin-east", 52.0, 0.0);
    let light_west = card_item(&mut scene, "west", -56.0, 0.0);
    for k in 0..4 {
        card_item(
            &mut scene,
            &format!("north-{k}"),
            (k as f32 - 1.5) * 40.0,
            56.0,
        );
        card_item(
            &mut scene,
            &format!("south-{k}"),
            (k as f32 - 1.5) * 40.0,
            -56.0,
        );
    }
    scene.folds.push(Fold {
        members: vec![root, m1, m2, m3],
        stand_in: StandIn::Member(root),
        rule: Some(FoldRule::Selection),
        boundary: None,
        label: Some("cluster".into()),
    });

    let settings = IncrementalPlacementSettings {
        corridor_axes: CorridorAxes::Cardinal4,
        ..IncrementalPlacementSettings::default()
    };
    let report = unfold_corridor(
        &mut scene,
        0,
        &[(pin_east, Hold::Pinned)],
        &settings,
        &Relaxation::default(),
    )
    .unwrap();

    assert!(scene.folds.is_empty());
    assert_eq!(
        scene.items[pin_east.0 as usize].transform.translate,
        Vec2::new(52.0, 0.0),
        "pinned obstacle must not move"
    );
    assert!(
        scene.items[light_west.0 as usize].transform.translate.x < -56.0,
        "lighter -X corridor item should shift outward to make room"
    );
    assert!(report.displaced_fraction <= 0.45);
    assert_eq!(count_non_linked_overlaps(&scene), 0);
}

fn check_neighbor_benchmarks(
    base: &Scene,
    size: usize,
    anchor: InstanceId,
    placement: &IncrementalPlacementSettings,
    relax_cfg: &Relaxation,
) {
    for &added_k in &[1usize, 4, 8] {
        let build = || {
            let mut inc_scene = base.clone();
            let anchor_pos = inc_scene.items[anchor.0 as usize].transform.translate;
            let mut added = Vec::with_capacity(added_k);
            for j in 0..added_k {
                let child = card_item(
                    &mut inc_scene,
                    &format!("add-{size}-{j}"),
                    anchor_pos.x,
                    anchor_pos.y,
                );
                add_edge(&mut inc_scene, anchor, child);
                added.push(child);
            }
            let report =
                place_neighbors(&mut inc_scene, anchor, &added, &[], placement, relax_cfg);
            (inc_scene, report)
        };
        let (inc_scene, report) = build();
        if size == 100 && added_k == 4 {
            let (replay_scene, replay_report) = build();
            assert_eq!(report, replay_report);
            assert_eq!(inc_scene.items, replay_scene.items);
        }
        assert_eq!(
            count_non_linked_overlaps(&inc_scene),
            0,
            "size={size}, k={added_k}: non-linked overlaps must be 0"
        );
        assert!(
            report.displaced_fraction <= 0.25,
            "size={size}, k={added_k}: displaced fraction {:.3} exceeded 0.25",
            report.displaced_fraction
        );
        if added_k == 8 {
            let inc_cross = count_edge_crossings(&inc_scene);
            let fresh = fresh_global_solve_and_relax(&inc_scene);
            let fresh_cross = count_edge_crossings(&fresh).max(1);
            let ratio = inc_cross as f32 / fresh_cross as f32;
            assert!(ratio.is_finite() && ratio <= 2.0);
        }
    }
}

fn check_unfold_benchmark(
    base: &Scene,
    size: usize,
    placement: &IncrementalPlacementSettings,
    relax_cfg: &Relaxation,
) {
    let mut folded_scene = base.clone();
    let fold_root = InstanceId((size / 4) as u32);
    let root_pos = folded_scene.items[fold_root.0 as usize].transform.translate;
    let mut members = vec![fold_root];
    for m in 1..8usize {
        let idx = (size / 4) + m * 3;
        folded_scene.items[idx].transform.translate = root_pos;
        members.push(InstanceId(idx as u32));
    }
    folded_scene.folds.push(Fold {
        members,
        stand_in: StandIn::Member(fold_root),
        rule: Some(FoldRule::Selection),
        boundary: None,
        label: Some("bench-fold".into()),
    });

    let mut bare_unfold = folded_scene.clone();
    let pre_effect = bare_unfold.fold_effect();
    let hidden_set: BTreeSet<usize> = bare_unfold.folds[0].hidden().map(|i| i.0 as usize).collect();
    let bare_before: Vec<(usize, Vec2)> = bare_unfold
        .items
        .iter()
        .enumerate()
        .filter(|(i, item)| {
            !hidden_set.contains(i) && pre_effect.is_shown(InstanceId(*i as u32), item.visible)
        })
        .map(|(i, item)| (i, item.transform.translate))
        .collect();
    bare_unfold.folds.clear();
    crate::relax(&mut bare_unfold, &Relaxation::default());
    let bare_displaced = bare_before
        .iter()
        .filter(|&&(i, old)| {
            let now = bare_unfold.items[i].transform.translate;
            crate::math::hypot(now.x - old.x, now.y - old.y) > 1.0
        })
        .count() as f32
        / bare_before.len() as f32;
    assert!(
        bare_displaced > 0.90,
        "size={size}: expected >90% bare unfold displacement, got {:.3}",
        bare_displaced
    );

    let unfold_report = unfold_corridor(&mut folded_scene, 0, &[], placement, relax_cfg).unwrap();
    assert_eq!(
        count_non_linked_overlaps(&folded_scene),
        0,
        "size={size}: unfold must leave 0 non-linked overlaps"
    );
    assert!(
        unfold_report.displaced_fraction <= 0.45,
        "size={size}: unfold displaced fraction {:.3} exceeded 0.45",
        unfold_report.displaced_fraction
    );
    let unfold_cross = count_edge_crossings(&folded_scene);
    let fresh = fresh_global_solve_and_relax(&folded_scene);
    let fresh_cross = count_edge_crossings(&fresh).max(1);
    let ratio = unfold_cross as f32 / fresh_cross as f32;
    assert!(ratio.is_finite() && ratio <= 2.0);
}

#[test]
fn benchmark_100_and_1000_item_neighbor_insertion_and_fold_expansion() {
    let placement = IncrementalPlacementSettings::default();
    let relax_cfg = Relaxation {
        steps: 45,
        ..Relaxation::default()
    };
    for &size in &[100usize, 1_000usize] {
        let base = deterministic_graph_fixture(size);
        let anchor = InstanceId((size / 3) as u32);
        let baseline_frac = unpenalized_global_neighbor_baseline(base.clone(), anchor, 6);
        assert!(
            baseline_frac > 0.90,
            "size={size}: expected >90% baseline displacement, got {:.3}",
            baseline_frac
        );
        check_neighbor_benchmarks(&base, size, anchor, &placement, &relax_cfg);
        check_unfold_benchmark(&base, size, &placement, &relax_cfg);
    }
}

mod projection_tests;

