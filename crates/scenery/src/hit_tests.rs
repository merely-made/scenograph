use std::collections::BTreeSet;

use sceno::{Fold, Footprint, Region, Scene, Size2, StandIn};
use scenotime::{Revision, SceneEpoch, SceneTables};

use super::*;
use crate::camera::Camera;
use crate::order::StackRule;
use crate::refs::ViewId;
use crate::test_scenes::{
    EMPTY, Raster, SceneBuilder, Seeded, as_polygon, crowded, snapshot, tables,
};
use crate::view::{ViewInput, ViewSettings};

const SIZE: Size2 = Size2 { w: 200.0, h: 160.0 };

fn present(tables: &SceneTables, camera: Camera, settings: ViewSettings) -> SceneView {
    let mut view = SceneView::new(ViewId(1), SIZE, settings);
    view.set_camera(camera);
    view.present(&ViewInput::new(SceneEpoch(1), Revision(1), tables));
    view
}

/// Paints a scene from its tables alone and compares every settled pixel with the pick.
fn check_against_paint(scene: &Scene, camera: Camera, rule: StackRule) -> usize {
    let tables = tables(scene.clone());
    let settings = ViewSettings {
        stack: rule,
        ..ViewSettings::default()
    };
    let view = present(&tables, camera, settings);
    let (sin, cos) = f64::from(camera.yaw).sin_cos();
    let place = |index: usize| scene.to_world(scene.items[index].space).unwrap();
    let mut order: Vec<usize> = (0..scene.items.len())
        .filter(|&index| scene.items[index].visible)
        .collect();
    order.sort_by_key(|&index| {
        let item = &scene.items[index];
        let at = place(index).apply(item.transform.translate);
        let depth = (f64::from(at.x) * sin + f64::from(at.y) * cos).round() as i64;
        let depth = if rule == StackRule::Depth { depth } else { 0 };
        (item.layer, depth, index)
    });
    let mut raster = Raster::new(SIZE.w as usize, SIZE.h as usize);
    for index in order {
        let item = &scene.items[index];
        let world = place(index).then(&item.transform);
        let (turn_sin, turn_cos) = f64::from(world.rotate).sin_cos();
        let scale = f64::from(world.scale);
        let shape = item.hit.as_ref().unwrap_or(&item.footprint);
        let outline: Vec<(f64, f64)> = as_polygon(shape)
            .into_iter()
            .map(|(x, y)| {
                let wx = (x * turn_cos - y * turn_sin) * scale + f64::from(world.translate.x);
                let wy = (x * turn_sin + y * turn_cos) * scale + f64::from(world.translate.y);
                let zoom = f64::from(camera.zoom);
                (
                    (wx * cos - wy * sin) * zoom + f64::from(camera.offset.x),
                    (wx * sin + wy * cos) * zoom * f64::from(camera.tilt)
                        + f64::from(camera.offset.y),
                )
            })
            .collect();
        raster.fill(&outline, index as u32);
    }
    let mut compared = 0;
    for row in (1..raster.height - 1).step_by(5) {
        for column in (1..raster.width - 1).step_by(5) {
            let Some(id) = raster.settled(column, row) else {
                continue;
            };
            let at = Vec2::new(column as f32 + 0.5, row as f32 + 0.5);
            let expected = (id != EMPTY).then_some(InstanceId(id));
            assert_eq!(view.item_at(at), expected, "{at:?} {camera:?} {rule:?}");
            compared += 1;
        }
    }
    compared
}

#[test]
fn the_pick_is_the_last_item_painted_in_a_thousand_scenes() {
    let mut compared = 0;
    for number in 0..1000 {
        let mut seed = Seeded::new(number);
        let scene = crowded(&mut seed);
        let flat = number % 2 == 0;
        let camera = Camera {
            offset: Vec2::new(100.0, 80.0),
            zoom: seed.range(0.5, 1.6),
            yaw: if flat { 0.0 } else { seed.range(-3.0, 3.0) },
            tilt: if flat { 1.0 } else { seed.range(0.3, 1.0) },
        };
        let rule = if flat {
            StackRule::Authored
        } else {
            StackRule::Depth
        };
        compared += check_against_paint(&scene, camera, rule);
    }
    assert!(compared > 500_000, "{compared} pixels compared");
}

#[test]
fn an_authored_flat_view_picks_what_the_scene_tables_pick() {
    for number in 0..1000 {
        let mut seed = Seeded::new(50_000 + number);
        let scene = crowded(&mut seed);
        let snap = snapshot(scene);
        let camera = Camera::flat(Vec2::new(100.0, 80.0), seed.range(0.5, 1.6));
        let view = present(&snap.tables, camera, ViewSettings::default());
        for _ in 0..40 {
            let at = Vec2::new(seed.range(0.0, SIZE.w), seed.range(0.0, SIZE.h));
            assert_eq!(
                view.item_at(at),
                snap.tables.pick(camera.to_world(at)),
                "{number} {at:?}"
            );
        }
    }
}

#[test]
fn a_pick_from_an_earlier_frame_fails() {
    let mut scene = SceneBuilder::new();
    let a = scene.card("a", 0.0, 0.0);
    let tables = tables(scene.build());
    let mut view = SceneView::new(ViewId(4), SIZE, ViewSettings::default());
    let input = ViewInput::new(SceneEpoch(1), Revision(1), &tables);
    let first = view.present(&input);
    let at = Vec2::ZERO;
    let hit = view.pick(first, at, &HitKind::USUAL).unwrap();
    assert_eq!(hit.item().map(|item| item.id), Some(a));
    let second = view.present(&input);
    let stale = view.pick(first, at, &HitKind::USUAL).unwrap_err();
    assert_eq!((stale.given, stale.current), (first, second));
    let mut other = SceneView::new(ViewId(5), SIZE, ViewSettings::default());
    let elsewhere = other.present(&input);
    assert!(view.pick(elsewhere, at, &HitKind::USUAL).is_err());
}

fn folded(stand_in: impl Fn(InstanceId) -> StandIn) -> (SceneTables, [InstanceId; 3]) {
    let mut scene = SceneBuilder::new();
    let a = scene.card("a", 0.0, 0.0);
    let b = scene.card("b", 60.0, 0.0);
    let c = scene.card("c", 30.0, 90.0);
    scene.link(a, b);
    scene.link(b, c);
    let stand_in = stand_in(a);
    scene.scene.folds.push(Fold {
        members: vec![a, b],
        stand_in,
        rule: None,
        boundary: None,
        label: None,
    });
    (tables(scene.build()), [a, b, c])
}

#[test]
fn a_summary_takes_the_click_and_the_links_of_its_members() {
    let (tables, [a, b, c]) = folded(|_| StandIn::Summary { label: None });
    let view = present(
        &tables,
        Camera::flat(Vec2::new(50.0, 50.0), 1.0),
        ViewSettings::default(),
    );
    assert!(view.item(a).is_none() && view.item(b).is_none());
    let middle = Vec2::new(80.0, 50.0);
    assert!(matches!(
        view.target_at(middle, &HitKind::USUAL),
        Target::Fold(_)
    ));
    assert_eq!(view.links().len(), 1, "the link inside the fold is gone");
    let link = &view.links()[0];
    let fold = crate::links::LinkEnd::Fold(FoldId(0));
    assert_eq!((link.from, link.to), (fold, crate::links::LinkEnd::Item(c)));
    // The link sets out from the edge of the fold's disc.
    assert_eq!(link.path.points()[0], Vec2::new(80.0, 80.0));
}

#[test]
fn a_standing_member_keeps_its_click_and_wears_the_badge() {
    let (tables, [a, b, _]) = folded(StandIn::Member);
    let view = present(
        &tables,
        Camera::flat(Vec2::new(50.0, 50.0), 1.0),
        ViewSettings::default(),
    );
    let on_body = view.target_at(Vec2::new(45.0, 55.0), &HitKind::USUAL);
    assert_eq!(on_body.item().map(|item| item.id), Some(a));
    let on_badge = view.target_at(Vec2::new(62.0, 38.0), &HitKind::USUAL);
    assert!(matches!(on_badge, Target::Fold(_)), "{on_badge:?}");
    assert_eq!(view.folded_by(b), Some(FoldId(0)));
    assert_eq!(view.folds()[0].hidden, 1);
}

#[test]
fn a_region_answers_where_no_item_does() {
    let mut scene = SceneBuilder::new();
    let a = scene.card("a", 0.0, 0.0);
    scene.scene.regions.push(Region {
        members: vec![a],
        space: Scene::WORLD,
        contour: Some(Footprint::Rect {
            size: Size2::new(100.0, 80.0),
        }),
        label: None,
        confidence: 1.0,
    });
    let tables = tables(scene.build());
    let camera = Camera::flat(Vec2::new(100.0, 80.0), 1.0);
    let view = present(&tables, camera, ViewSettings::default());
    let at = |x, y| view.target_at(Vec2::new(x, y), &HitKind::USUAL);
    assert!(at(100.0, 80.0).item().is_some());
    assert!(matches!(at(130.0, 80.0), Target::Region(_)));
    assert_eq!(at(190.0, 150.0), Target::Ground(Vec2::new(90.0, 70.0)));
    let kinds = [HitKind::Region, HitKind::Item];
    assert!(matches!(
        view.target_at(Vec2::new(100.0, 80.0), &kinds),
        Target::Region(_)
    ));
}

#[test]
fn a_marquee_gathers_touched_items_and_links() {
    let mut scene = SceneBuilder::new();
    let a = scene.card("a", 0.0, 0.0);
    let b = scene.card("b", 100.0, 0.0);
    scene.link(a, b);
    let tables = tables(scene.build());
    let view = present(&tables, Camera::default(), ViewSettings::default());
    let rect = |x, w| Rect::new(Vec2::new(x, -2.0), Size2::new(w, 4.0));
    let touching = |x, w| view.items_within(rect(x, w), Within::Touching);
    assert_eq!(touching(5.0, 30.0), [a]);
    assert_eq!(touching(5.0, 90.0), [a, b]);
    assert!(touching(40.0, 10.0).is_empty());
    for item in [a, b] {
        let bounds = view.item(item).unwrap().bounds;
        let part = |share: f32| {
            let size = sceno::Size2::new(bounds.size.w * share, bounds.size.h * share);
            Rect::new(bounds.origin, size)
        };
        for (share, middle, whole) in [(0.4, false, false), (0.6, true, false), (1.0, true, true)] {
            let taken = |rule| view.items_within(part(share), rule).contains(&item);
            assert_eq!(
                (taken(Within::Middle), taken(Within::Whole)),
                (middle, whole)
            );
        }
    }
    assert_eq!(view.links_within(rect(40.0, 10.0)), [RelationId(0)]);
}

fn scattered(seed: &mut Seeded, count: usize) -> SceneTables {
    let mut scene = SceneBuilder::new();
    for index in 0..count {
        let at = seed.point(600.0);
        scene.card(&format!("{index}"), at.x, at.y);
    }
    tables(scene.build())
}

#[test]
fn arrows_go_to_the_nearest_item_ahead() {
    let mut scene = SceneBuilder::new();
    let middle = scene.card("middle", 0.0, 0.0);
    let right = scene.card("right", 50.0, 5.0);
    let far = scene.card("far", 90.0, 0.0);
    let up = scene.card("up", 10.0, -60.0);
    let tables = tables(scene.build());
    let view = present(&tables, Camera::default(), ViewSettings::default());
    let step = |from, direction| {
        view.item_toward(Some(view.item_ref(from)), direction)
            .map(|to| to.id)
    };
    assert_eq!(step(middle, Direction::Right), Some(right));
    assert_eq!(step(right, Direction::Right), Some(far));
    assert_eq!(step(middle, Direction::Up), Some(up));
    assert_eq!(step(up, Direction::Down), Some(middle));
    assert_eq!(step(far, Direction::Right), None);
}

#[test]
fn every_stop_is_reached_in_reading_order() {
    let mut seed = Seeded::new(9);
    let tables = scattered(&mut seed, 60);
    let view = present(&tables, Camera::default(), ViewSettings::default());
    let stops = view.semantics();
    assert_eq!(stops.len(), 60);
    let mut seen = BTreeSet::new();
    let mut at = None;
    for _ in 0..60 {
        at = view.next_stop(at, false);
        seen.insert(at.unwrap().access_key().unwrap());
    }
    assert_eq!(seen.len(), 60);
    assert_eq!(
        view.next_stop(at, false),
        Some(stops[0].target),
        "it goes round"
    );
    assert_eq!(view.next_stop(Some(stops[0].target), true), at);
}

#[test]
fn accessibility_keys_and_bounds_are_the_painted_ones() {
    let (tables, [_, _, c]) = folded(|_| StandIn::Summary { label: None });
    let view = present(&tables, Camera::default(), ViewSettings::default());
    let stops = view.semantics();
    let keys: BTreeSet<u64> = stops.iter().map(|stop| stop.key).collect();
    assert_eq!(keys.len(), stops.len());
    let item = stops
        .iter()
        .find(|stop| stop.target.item().is_some())
        .unwrap();
    assert_eq!(item.bounds, view.item(c).unwrap().bounds);
    let fold = Target::Fold(view.reference(FoldId(2))).access_key();
    let twin = Target::Item(view.reference(InstanceId(2))).access_key();
    assert_ne!(fold, twin, "fold 2 and item 2 are different stops");
}
