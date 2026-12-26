use std::collections::HashMap;

use sceno::{Footprint, Size2};
use scenotime::{Revision, SceneEpoch, SceneTables};

use super::*;
use crate::geometry::{Pose, Sizing, Stance, centre_of};
use crate::hit::HitKind;
use crate::order::StackRule;
use crate::refs::ViewId;
use crate::test_scenes::{SceneBuilder, Seeded, tables};
use crate::view::{ViewInput, ViewSettings};

const SIZE: Size2 = Size2 { w: 320.0, h: 240.0 };

fn upright() -> ViewSettings {
    ViewSettings {
        stack: StackRule::Depth,
        pose: Pose {
            stance: Stance::Upright,
            ..Pose::default()
        },
        ..ViewSettings::default()
    }
}

fn looking(yaw: f32, tilt: f32) -> Camera {
    Camera {
        offset: Vec2::new(160.0, 120.0),
        zoom: 1.0,
        yaw,
        tilt,
    }
}

fn shown(tables: &SceneTables, camera: Camera, lift: &HashMap<InstanceId, f32>) -> SceneView {
    let mut view = SceneView::new(ViewId(1), SIZE, upright());
    view.set_camera(camera);
    view.present(&ViewInput {
        lift: Some(lift),
        ..ViewInput::new(SceneEpoch(1), Revision(1), tables)
    });
    view
}

/// A hill in the middle of a plain.
fn hill() -> HeightGrid {
    HeightGrid::from_fn(Vec2::new(-100.0, -100.0), 5.0, (40, 40), |at| {
        (60.0 - (at.x * at.x + at.y * at.y).sqrt()).max(0.0)
    })
}

#[test]
fn a_scene_point_and_its_screen_point_agree() {
    let mut seed = Seeded::new(7);
    for _ in 0..200 {
        let camera = looking(seed.range(-4.0, 4.0), seed.range(0.1, 1.0));
        let projector = SpatialProjector::new(&camera).unwrap();
        let at = [
            seed.range(-90.0, 90.0),
            seed.range(-90.0, 90.0),
            seed.range(-20.0, 60.0),
        ];
        let screen = projector.project(at);
        let back = projector.point_at(screen.at, screen.near);
        for axis in 0..3 {
            assert!((back[axis] - at[axis]).abs() < 0.01, "{at:?} and {back:?}");
        }
        let flat = projector.project([at[0], at[1], 0.0]);
        let foot = camera.to_screen(Vec2::new(at[0], at[1]));
        assert_eq!(flat.at, foot, "the plane is where the flat view has it");
    }
}

/// The picture fills faces and the pick follows a line. They have to name the same thing.
#[test]
fn a_pick_names_what_the_picture_shows() {
    let mut seed = Seeded::new(11);
    let (mut compared, mut cards_seen, mut ground_seen) = (0, 0, 0);
    for round in 0..12 {
        let mut scene = SceneBuilder::new();
        let mut elevation = HashMap::new();
        for index in 0..12 {
            let at = seed.point(80.0);
            let size = Size2::new(seed.range(10.0, 40.0), seed.range(10.0, 30.0));
            let id = scene.item(&format!("s{index}"), Footprint::Rect { size }, at.x, at.y);
            if seed.chance(0.3) {
                elevation.insert(id, seed.range(0.0, 70.0));
            }
        }
        let tables = tables(scene.build());
        let camera = looking(seed.range(-3.0, 3.0), seed.range(0.2, 0.95));
        let view = shown(&tables, camera, &HashMap::new());
        let mut field = HeightField::default();
        let bumps = HeightGrid::from_fn(Vec2::new(-100.0, -100.0), 10.0, (20, 20), |at| {
            30.0 + 25.0 * libm::sinf(at.x * 0.05 + round as f32) * libm::cosf(at.y * 0.06)
        });
        field.set_ground(&bumps);
        let picture = field
            .frame(
                &view.spatial(),
                &view.cards(&elevation, CardFoot::Edge),
                &[],
            )
            .unwrap();
        for y in 1..picture.height - 1 {
            for x in 1..picture.width - 1 {
                let cover = picture.at(x, y);
                let around = [(0, 1), (1, 0), (2, 1), (1, 2)];
                if around
                    .iter()
                    .any(|(dx, dy)| picture.at(x + dx - 1, y + dy - 1) != cover)
                {
                    continue; // An edge runs through the pixel.
                }
                let at = Vec2::new(x as f32 + 0.5, y as f32 + 0.5);
                compared += 1;
                match (cover, field.pick(at)) {
                    (Cover::Sky, None) => {},
                    (Cover::Card(shown), Some(SpatialHit::Card(hit))) if shown == hit => {
                        cards_seen += 1;
                    },
                    (Cover::Ground(column, row), Some(SpatialHit::Ground { at: hit, .. })) => {
                        let within = |at: f32, cell: u32| {
                            let low = -100.0 + cell as f32 * 10.0;
                            at > low - 0.1 && at < low + 10.1
                        };
                        assert!(within(hit[0], column) && within(hit[1], row));
                        ground_seen += 1;
                    },
                    (cover, hit) => panic!("round {round} at {x},{y}: {cover:?} but {hit:?}"),
                }
            }
        }
    }
    assert!(compared > 200_000 && cards_seen > 10_000 && ground_seen > 100_000);
}

#[test]
fn a_hill_hides_a_card_until_the_camera_turns() {
    let mut scene = SceneBuilder::new();
    let behind = scene.card("behind", 0.0, -60.0);
    let tables = tables(scene.build());
    let half_turn = std::f32::consts::PI;
    let mut field = HeightField::default();
    field.set_ground(&hill());
    let mut answer = |yaw: f32| {
        let view = shown(&tables, looking(yaw, 0.4), &HashMap::new());
        let cards = view.cards(&OnTheGround, CardFoot::Edge);
        let picture = field.frame(&view.spatial(), &cards, &[]).unwrap();
        let projector = SpatialProjector::new(&view.camera()).unwrap();
        let ground = hill().height(cards[0].ground).unwrap();
        let middle = centre_of(cards[0].bounds(&projector, ground).unwrap());
        let seen = picture
            .covers
            .iter()
            .filter(|cover| **cover == Cover::Card(behind))
            .count();
        let target = view.pick_spatial(view.stamp(), middle, &field).unwrap();
        (seen, target, view.item_ref(behind), middle, view)
    };

    let (seen, target, item, _, _) = answer(0.0);
    assert_eq!(seen, 0, "the hill stands in front of it");
    let Some(Target::Ground(at)) = target else {
        panic!("a click on the hidden card lands on {target:?}");
    };
    assert!(at.y > -60.0, "the hillside in front: {at:?}");
    assert_ne!(target, Some(Target::Item(item)));

    let (seen, target, item, middle, view) = answer(half_turn);
    assert_eq!(seen, 400, "every pixel of a card 20 by 20");
    assert_eq!(target, Some(Target::Item(item)));

    let mut stale = view.stamp();
    stale.frame.0 += 1;
    assert!(view.pick_spatial(stale, middle, &field).is_err());
}

#[test]
fn a_partly_covered_card_answers_only_where_it_shows() {
    let mut scene = SceneBuilder::new();
    let size = Size2::new(30.0, 60.0);
    let tall = scene.item("tall", Footprint::Rect { size }, 0.0, -80.0);
    let tables = tables(scene.build());
    let view = shown(&tables, looking(0.0, 0.5), &HashMap::new());
    let mut field = HeightField::default();
    field.set_ground(&hill());
    let cards = view.cards(&OnTheGround, CardFoot::Edge);
    let picture = field.frame(&view.spatial(), &cards, &[]).unwrap();
    let projector = SpatialProjector::new(&view.camera()).unwrap();
    let bounds = cards[0].bounds(&projector, 0.0).unwrap();
    let (mut open, mut covered) = (0, 0);
    for y in 0..bounds.size.h as u32 {
        let (x, y) = (bounds.origin.x + 15.0, bounds.origin.y + y as f32 + 0.5);
        let hit = field.pick(Vec2::new(x, y));
        if picture.at(x as u32, y as u32) == Cover::Card(tall) {
            assert_eq!(hit, Some(SpatialHit::Card(tall)));
            open += 1;
        } else {
            assert!(matches!(hit, Some(SpatialHit::Ground { .. })), "{hit:?}");
            covered += 1;
        }
    }
    assert!(open > 5 && covered > 5, "{open} open, {covered} covered");
}

/// Elevation comes from the scene and lift from the viewer. Neither changes the other, the
/// position, or what the renderer calls the card's foot.
#[test]
fn lift_and_elevation_stay_apart() {
    let mut scene = SceneBuilder::new();
    let both = scene.card("both", 10.0, 20.0);
    let neither = scene.card("neither", -60.0, 20.0);
    let tables = tables(scene.build());
    let lift = HashMap::from([(both, 12.0)]);
    let elevation = HashMap::from([(both, 30.0)]);
    let camera = looking(0.6, 0.5);
    let view = shown(&tables, camera, &lift);
    let cards = view.cards(&elevation, CardFoot::Middle);
    let card = |id| cards.iter().find(|card| card.instance == id).unwrap();
    let (raised, plain) = (card(both), card(neither));
    assert_eq!((raised.lift, raised.elevation), (12.0, Some(30.0)));
    assert_eq!((plain.lift, plain.elevation), (0.0, None));
    assert_eq!(raised.ground, Vec2::new(10.0, 20.0));
    assert_eq!(
        raised.foot(0.0),
        [10.0, 20.0, 30.0],
        "lift is no part of it"
    );
    assert_eq!(
        plain.foot(7.0),
        [-60.0, 20.0, 7.0],
        "it stands on the ground"
    );

    let item = view.item(both).unwrap();
    assert_eq!(item.lift, 12.0);
    let foot = camera.to_screen(raised.ground);
    assert_eq!(
        item.centre(),
        Vec2::new(foot.x, foot.y - 12.0),
        "flat: lift only"
    );
    let projector = SpatialProjector::new(&camera).unwrap();
    let placed = raised.placed(&projector, 0.0).translate;
    let up = 30.0 * (1.0_f32 - 0.25).sqrt() + 12.0;
    assert!((placed.y - (foot.y - up)).abs() < 0.01 && placed.x == foot.x);
}

#[test]
fn a_line_is_hidden_by_the_hill_it_passes_behind() {
    let tables = tables(SceneBuilder::new().build());
    let view = shown(&tables, looking(0.0, 0.4), &HashMap::new());
    let mut field = HeightField::default();
    field.set_ground(&hill());
    let line = |y: f32| Line {
        relation: RelationId(3),
        from: [-90.0, y, 2.0],
        to: [90.0, y, 2.0],
        width: 2.0,
    };
    let mut seen = |y| {
        let picture = field.frame(&view.spatial(), &[], &[line(y)]).unwrap();
        let line = Cover::Line(RelationId(3));
        picture
            .covers
            .iter()
            .filter(|cover| **cover == line)
            .count()
    };
    let (front, behind) = (seen(80.0), seen(-65.0));
    assert_eq!(front, 360);
    assert!(behind > 50 && behind < 250, "{behind} of 360 pixels show");
}

/// The tilted view without terrain: a raised card is clicked where it is painted.
#[test]
fn a_raised_card_in_a_tilted_view_is_clicked_where_it_shows() {
    let mut scene = SceneBuilder::new();
    let raised = scene.card("raised", 0.0, 0.0);
    let front = scene.card("front", 0.0, 40.0);
    let tables = tables(scene.build());
    let lift = HashMap::from([(raised, 25.0)]);
    let view = shown(&tables, looking(0.0, 0.5), &lift);
    let pick = |x: f32, y: f32| view.target_at(Vec2::new(x, y), &HitKind::USUAL);
    let foot = Vec2::new(160.0, 120.0);
    let item = |id| Target::Item(view.item_ref(id));
    assert_eq!(pick(foot.x, foot.y - 25.0), item(raised));
    assert!(pick(foot.x, foot.y).is_ground(), "nothing is painted there");
    assert_eq!(pick(foot.x, foot.y + 20.0), item(front));

    let near = HashMap::from([(raised, 8.0), (front, 22.0)]);
    let view = shown(&tables, looking(0.0, 0.5), &near);
    let at = Vec2::new(foot.x, foot.y - 3.0);
    let (a, b) = (view.item(raised).unwrap(), view.item(front).unwrap());
    assert!(a.hits(at, 0.0) && b.hits(at, 0.0), "both cover the point");
    let target = view.target_at(at, &HitKind::USUAL);
    assert_eq!(target, Target::Item(view.item_ref(front)), "the nearer one");
    assert_eq!(a.sizing, Sizing::World);
}
