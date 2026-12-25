use std::collections::HashMap;

use sceno::{Footprint, Representation, Scene, Size2, Transform2};
use scenograph::presentation::{Body, NodeMark, Silhouette};
use scenotime::{SceneDiff, SceneOp, SceneSnapshot};

use super::*;
use crate::test_scenes::{SceneBuilder, Seeded, crowded, snapshot};

const SIZE: Size2 = Size2 { w: 400.0, h: 300.0 };

fn view() -> SceneView {
    let mut view = SceneView::new(ViewId(1), SIZE, ViewSettings::default());
    view.set_camera(Camera::flat(Vec2::new(200.0, 150.0), 1.0));
    view
}

fn input<'a>(
    snap: &'a SceneSnapshot,
    marks: &'a dyn MarkSource,
    changes: SceneChanges<'a>,
) -> ViewInput<'a> {
    ViewInput {
        marks,
        changes,
        ..ViewInput::new(snap.epoch, snap.revision, &snap.tables)
    }
}

fn apply(snap: &mut SceneSnapshot, operations: Vec<SceneOp>) -> ChangeSet {
    let next = Revision(snap.revision.0 + 1);
    let diff = SceneDiff::new(snap.epoch, snap.revision, next, operations);
    snap.apply_diff(&diff).unwrap();
    ChangeSet::of(&diff)
}

#[test]
fn two_occurrences_of_one_source_are_two_things() {
    let mut scene = SceneBuilder::new();
    let wide = Footprint::Rect {
        size: Size2::new(80.0, 20.0),
    };
    let left = scene.item("page", wide, -80.0, 0.0);
    let right = scene.card("page", 80.0, 0.0);
    scene.at(right).hit = Some(Footprint::Circle { radius: 40.0 });
    let mut snap = snapshot(scene.build());
    let mut hexagon = NodeMark::new(Representation::Glyph, []);
    hexagon.body = Body::Silhouette(Silhouette::Hexagon);
    let marks = HashMap::from([(right, hexagon)]);
    let mut view = view();
    let motion = HashMap::from([(right, Vec2::new(80.0, 30.0))]);
    view.present(&ViewInput {
        motion: Some(&motion),
        ..input(&snap, &marks, SceneChanges::All)
    });
    let (a, b) = (view.item(left).unwrap(), view.item(right).unwrap());
    assert_eq!(a.bounds.size, Size2::new(80.0, 20.0));
    assert!(matches!(a.body, Outline::Box { .. }) && matches!(b.body, Outline::Unit { .. }));
    assert_eq!(
        b.centre(),
        Vec2::new(280.0, 180.0),
        "only the right one moved"
    );
    assert_eq!(a.centre(), Vec2::new(120.0, 150.0));
    assert_eq!(
        view.item_at(Vec2::new(280.0, 145.0)),
        Some(right),
        "its own hit shape"
    );

    // Raising the left one above everything keeps both references on their own item.
    let (held_left, held_right) = (view.item_ref(left), view.item_ref(right));
    let changes = apply(
        &mut snap,
        vec![SceneOp::SetItemOrder {
            index: left,
            order: 50,
        }],
    );
    view.present(&input(&snap, &marks, SceneChanges::Some(&changes)));
    assert_eq!(view.resolve(held_left), Some(left));
    assert_eq!(view.items().last().unwrap().instance, left);

    // Removing either leaves its reference empty and the other one alone.
    for (gone, held, kept, other) in [
        (left, held_left, right, held_right),
        (right, held_right, left, held_left),
    ] {
        let mut snap = snap.clone();
        let mut view = view.clone();
        let changes = apply(&mut snap, vec![SceneOp::TombstoneItem { index: gone }]);
        view.present(&input(&snap, &marks, SceneChanges::Some(&changes)));
        assert_eq!(view.resolve(held), None);
        assert_eq!(view.resolve(other), Some(kept));
        assert!(view.item(gone).is_none() && view.item(kept).is_some());
    }
}

#[test]
fn a_reference_dies_with_its_epoch_and_its_view() {
    let mut scene = SceneBuilder::new();
    let a = scene.card("a", 0.0, 0.0);
    let snap = snapshot(scene.build());
    let mut view = view();
    view.present(&input(&snap, &PlainMarks, SceneChanges::All));
    let held = view.item_ref(a);
    let foreign = ItemRef {
        view: ViewId(99),
        ..held
    };
    assert_eq!((view.resolve(held), view.resolve(foreign)), (Some(a), None));
    let later = SceneSnapshot {
        epoch: SceneEpoch(2),
        ..snap
    };
    view.present(&input(&later, &PlainMarks, SceneChanges::Nothing));
    assert_eq!(
        view.resolve(held),
        None,
        "the same id in a new epoch is another item"
    );
    assert!(
        view.item(a).is_some(),
        "a new epoch is built whatever the changes say"
    );
}

/// Compares everything a frame says about itself.
fn same_frame(patched: &SceneView, fresh: &SceneView, context: &str) {
    let items = |view: &SceneView| view.items().cloned().collect::<Vec<_>>();
    assert_eq!(items(patched), items(fresh), "{context}: items");
    let seen = |view: &SceneView| {
        view.items_in_view()
            .map(|item| item.instance)
            .collect::<Vec<_>>()
    };
    assert_eq!(seen(patched), seen(fresh), "{context}: in view");
    assert_eq!(patched.links(), fresh.links(), "{context}: links");
    assert_eq!(patched.folds(), fresh.folds(), "{context}: folds");
    assert_eq!(
        patched.ground_shapes(),
        fresh.ground_shapes(),
        "{context}: ground"
    );
    assert_eq!(patched.report(), fresh.report(), "{context}: report");
}

fn random_edit(snap: &SceneSnapshot, seed: &mut Seeded) -> SceneOp {
    let count = snap.tables.items.len();
    let live: Vec<InstanceId> = (0..count as u32)
        .map(InstanceId)
        .filter(|id| snap.active_item(*id).is_some())
        .collect();
    let index = live[seed.below(live.len())];
    let item = snap.active_item(index).unwrap().clone();
    let linked = snap
        .tables
        .relations
        .iter()
        .flatten()
        .any(|link| link.from == index || link.to == index);
    match seed.below(7) {
        0 => {
            let mut value = item;
            value.transform = Transform2::translation(seed.range(-90.0, 90.0), 10.0);
            SceneOp::AddItem {
                index: InstanceId(count as u32),
                value,
                order: count as i32,
            }
        },
        1 if live.len() > 3 && !linked => SceneOp::TombstoneItem { index },
        2 => SceneOp::SetItemLayer {
            index,
            layer: seed.below(3) as i16,
        },
        3 => SceneOp::SetItemOrder {
            index,
            order: seed.below(40) as i32,
        },
        4 => {
            let mut value = item;
            value.visible = !value.visible;
            SceneOp::UpdateItem { index, value }
        },
        5 => {
            let mut link = SceneBuilder::new();
            link.link(index, live[seed.below(live.len())]);
            SceneOp::AddRelation {
                index: RelationId(snap.tables.relations.len() as u32),
                value: link.scene.relations.remove(0),
            }
        },
        _ => {
            let mut value = item;
            value.transform.translate = seed.point(90.0);
            value.transform.rotate = seed.range(-1.0, 1.0);
            SceneOp::UpdateItem { index, value }
        },
    }
}

#[test]
fn a_patched_view_equals_a_fresh_one_after_random_edits() {
    for number in 0..60 {
        let mut seed = Seeded::new(9_000 + number);
        let mut snap = snapshot(crowded(&mut seed));
        let settings = ViewSettings {
            stack: if number % 2 == 0 {
                StackRule::Authored
            } else {
                StackRule::Depth
            },
            ..ViewSettings::default()
        };
        let mut patched = SceneView::new(ViewId(1), SIZE, settings);
        patched.present(&input(&snap, &PlainMarks, SceneChanges::All));
        for step in 0..25 {
            let edits = (0..1 + seed.below(3)).map(|_| {
                let edit = random_edit(&snap, &mut seed);
                apply(&mut snap, vec![edit])
            });
            let mut changes = ChangeSet::default();
            for edit in edits.collect::<Vec<_>>() {
                changes.items.extend(edit.items);
                changes.links |= edit.links;
                changes.ground |= edit.ground;
                changes.structure |= edit.structure;
            }
            let camera = Camera {
                offset: seed.point(150.0),
                zoom: seed.range(0.4, 2.0),
                yaw: seed.range(-1.0, 1.0),
                tilt: seed.range(0.4, 1.0),
            };
            patched.set_camera(camera);
            patched.present(&input(&snap, &PlainMarks, SceneChanges::Some(&changes)));
            let mut fresh = SceneView::new(ViewId(1), SIZE, settings);
            fresh.set_camera(camera);
            fresh.present(&input(&snap, &PlainMarks, SceneChanges::All));
            same_frame(&patched, &fresh, &format!("scene {number} step {step}"));
        }
    }
}

#[test]
fn an_item_that_cannot_be_placed_is_counted_and_comes_back() {
    let mut scene = SceneBuilder::new();
    let a = scene.card("a", 0.0, 0.0);
    let b = scene.card("b", 40.0, 0.0);
    scene.link(a, b);
    scene.at(b).transform.scale = 0.0;
    let mut snap = snapshot(scene.build());
    let mut view = view();
    view.present(&input(&snap, &PlainMarks, SceneChanges::All));
    assert_eq!((view.report().unplaced, view.report().shown), (1, 1));
    assert!(view.item(b).is_none() && view.links().is_empty());
    let mut value = snap.active_item(b).unwrap().clone();
    value.transform.scale = 1.0;
    let changes = apply(&mut snap, vec![SceneOp::UpdateItem { index: b, value }]);
    view.present(&input(&snap, &PlainMarks, SceneChanges::Some(&changes)));
    assert_eq!((view.report().unplaced, view.links().len()), (0, 1));
}

#[test]
fn a_broken_camera_shows_nothing_and_recovers() {
    let mut scene = SceneBuilder::new();
    let a = scene.card("a", 0.0, 0.0);
    let snap = snapshot(scene.build());
    let mut view = view();
    let good = view.camera();
    view.set_camera(Camera::flat(Vec2::ZERO, f32::NAN));
    view.present(&input(&snap, &PlainMarks, SceneChanges::All));
    assert_eq!((view.items().len(), view.item(a).is_none()), (0, true));
    view.set_camera(good);
    view.present(&input(&snap, &PlainMarks, SceneChanges::Nothing));
    assert!(view.item(a).is_some());
}

#[test]
fn nested_items_land_where_their_space_puts_them() {
    let mut scene = SceneBuilder::new();
    let outer = scene.scene.push_space(
        Scene::WORLD,
        Transform2 {
            translate: Vec2::new(50.0, 0.0),
            scale: 2.0,
            rotate: std::f32::consts::FRAC_PI_2,
        },
        None,
    );
    let a = scene.card("a", 10.0, 0.0);
    scene.at(a).space = outer;
    let snap = snapshot(scene.build());
    let mut view = view();
    view.present(&input(&snap, &PlainMarks, SceneChanges::All));
    let item = view.item(a).unwrap();
    let near = |a: f32, b: f32| (a - b).abs() < 1e-3;
    assert!(
        near(item.ground.x, 50.0) && near(item.ground.y, 20.0),
        "{:?}",
        item.ground
    );
    assert!(near(item.bounds.size.w, 40.0));
}

#[test]
fn a_fit_frames_the_scene_or_a_chosen_part() {
    let mut scene = SceneBuilder::new();
    let a = scene.card("a", -500.0, 0.0);
    scene.card("b", 500.0, 0.0);
    scene.card("c", 9000.0, 0.0);
    let snap = snapshot(scene.build());
    let mut view = view();
    view.present(&input(&snap, &PlainMarks, SceneChanges::All));
    let settings = FitSettings::swatch(10.0);
    let whole = view.fitted(&settings, None).unwrap();
    assert!((whole.zoom - 380.0 / 9520.0).abs() < 1e-5);
    let one = view.fitted(&settings, Some(&|id| id == a)).unwrap();
    assert!((one.zoom - 280.0 / 20.0).abs() < 1e-3);
    assert!(view.fitted(&settings, Some(&|_| false)).is_none());
}
